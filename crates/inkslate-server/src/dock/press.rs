use inkslate_core::{Action, ActionName, DataLock, RunId};

use super::run::{Run, log_press};
use super::{Dock, Screen, Slot};
use crate::sign::{self, TAG_DIGITS};
use crate::{Error, Result, log};

/// The first line of a press: the format's name and version.
const PRESS_VERSION: &str = "press 1";

/// What the action route answers a press.
#[derive(Debug)]
pub(crate) enum Pressed {
    /// An unknown reader, a wrong token, or a reader with actions off.
    Denied,
    /// A body that cannot be read, a wrong signature, or an action the page
    /// does not have.
    Refused,
    /// A press for a page that is no longer the reader's, with the page as
    /// it now is.
    Stale(Option<String>),
    /// The press was taken. The page as it now is, when there is one.
    Accepted(Option<String>),
}

/// What a press led to by the time the slot is let go.
enum Taken {
    /// The answer.
    Answered(Pressed),
    /// The press of a key is recorded. Its command, if it has one, is not
    /// started yet.
    Key(Option<Run>),
}

/// What the actions' states say of a press of a key.
enum Turn {
    Recorded,
    Started(RunId),
    Running,
    /// The action was removed or changed since its page was read.
    Gone,
}

/// A press as the reader sent it.
pub(super) struct Press<'a> {
    page: &'a str,
    pub(super) action: &'a str,
    pub(super) count: u64,
    signed: &'a [u8],
    mac: &'a str,
}

impl<'a> Press<'a> {
    /// Reads the five lines of a press. `None` for anything else.
    fn read(body: &'a [u8]) -> Option<Self> {
        let text = std::str::from_utf8(body).ok()?;
        let mac_at = text.len().checked_sub("mac \n".len() + TAG_DIGITS)?;
        let (signed, last) = text.split_at_checked(mac_at)?;
        let mac = last.strip_prefix("mac ")?.strip_suffix('\n')?;
        let mut lines = signed.strip_suffix('\n')?.split('\n');
        if lines.next()? != PRESS_VERSION {
            return None;
        }
        let page = lines.next()?.strip_prefix("page ")?;
        let action = lines.next()?.strip_prefix("action ")?;
        let count = lines.next()?.strip_prefix("count ")?;
        let plain = count.bytes().all(|digit| digit.is_ascii_digit());
        if lines.next().is_some() || !plain {
            return None;
        }
        Some(Self {
            page,
            action,
            count: count.parse().ok()?,
            signed: signed.as_bytes(),
            mac,
        })
    }
}

impl Dock {
    /// Takes a press from the reader named `device_id`, if `token` is its
    /// pull token and the press is signed with its action secret.
    ///
    /// A key's command starts after the slot is let go, and the answer waits
    /// for it a while.
    pub(crate) fn press(&self, device_id: &str, token: &str, body: &[u8]) -> Result<Pressed> {
        match self.take_press(device_id, token, body)? {
            Taken::Answered(answer) => return Ok(answer),
            Taken::Key(None) => {}
            Taken::Key(Some(run)) => {
                let _ = run.start().recv_timeout(self.limits.answer);
            }
        }
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(Pressed::Denied);
        };
        let screen = self.settled_screen(device)?;
        Ok(Pressed::Accepted(screen.map(|Screen { text, time }| {
            sign::served(device, &text, &time)
        })))
    }

    /// Checks a press and records it, with the slot held.
    fn take_press(&self, device_id: &str, token: &str, body: &[u8]) -> Result<Taken> {
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(Taken::Answered(Pressed::Denied));
        };
        let lock = self.data.lock_slot(&device.id)?;
        // The token and the secret may have been replaced during the wait.
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(Taken::Answered(Pressed::Denied));
        };
        let slot = Slot {
            device: device.clone(),
            _lock: lock,
        };
        let Some(secret) = &device.action_secret else {
            return Ok(Taken::Answered(Pressed::Denied));
        };
        let Some(press) = Press::read(body) else {
            return Ok(Taken::Answered(Pressed::Refused));
        };
        if !sign::verifies(secret, press.signed, press.mac) {
            return Ok(Taken::Answered(Pressed::Refused));
        }
        let now = self.now();
        let fresh = self.settle_count(&slot)?.checked_add(1) == Some(press.count);
        if let Some(held) = self.pending(&device.id, now)? {
            if fresh && held.approval.id() == press.page {
                return self.decide(&slot, held, &press, now).map(Taken::Answered);
            }
        } else if let Some(pad) = self.pressable(device)?
            && fresh
            && pad.takes(press.page, now)
        {
            let key = |action: &Action| action.name.as_str() == press.action;
            return match pad.actions.into_iter().find(key) {
                Some(action) => self.take_key(&slot, action, press.count, now),
                None => Ok(Taken::Answered(Pressed::Refused)),
            };
        }
        Ok(Taken::Answered(Pressed::Stale(self.screen_now(device)?)))
    }

    /// Records the press of a key. The counter is stored before the run is,
    /// and the run before anything starts, so a failure in between starts
    /// nothing. A press during a run uses its counter up too: it must not
    /// start one when it is sent again later.
    fn take_key(&self, slot: &Slot, action: Action, count: u64, now: u64) -> Result<Taken> {
        let device = &slot.device;
        let turn = self.data.change_action_states(|states| -> Result<Turn> {
            // Read again here, where a removal saves its change too, so that
            // none falls between this look and the start.
            if self.registry()?.find(&action.name) != Some(&action) {
                return Ok(Turn::Gone);
            }
            self.keep_count(slot, count)?;
            if states.is_running(&action.name) {
                return Ok(Turn::Running);
            }
            if action.command.is_none() {
                states.press(&action.name, now);
                return Ok(Turn::Recorded);
            }
            Ok(Turn::Started(states.start(&action.name, now)?))
        })?;
        let Action { name, command, .. } = action;
        Ok(match (turn, command) {
            (Turn::Started(id), Some(command)) => Taken::Key(Some(Run {
                data: self.data.clone(),
                device: device.id.clone(),
                action: name,
                id,
                command,
                limit: self.limits.run,
            })),
            (Turn::Gone, _) => Taken::Answered(Pressed::Stale(self.screen_now(device)?)),
            (Turn::Running, _) => {
                log_press(&device.id, &name, "refused, it is running");
                Taken::Answered(Pressed::Stale(self.screen_now(device)?))
            }
            _ => {
                log_press(&device.id, &name, "recorded, it has no command");
                Taken::Key(None)
            }
        })
    }

    /// Takes the data directory for a host, until the lock is dropped. Every
    /// command that was running when the last host stopped is marked as one
    /// whose end is not known, and none is started again.
    ///
    /// # Errors
    ///
    /// [`Error::HostRunning`] when another host has it, whose commands still
    /// run, and [`Error::Core`] when the lock file cannot be used.
    pub fn take_host(&self) -> Result<DataLock> {
        let Some(lock) = self.data.lock_host()? else {
            return Err(Error::HostRunning(self.data.root().to_path_buf()));
        };
        match self.abandon_runs() {
            Ok(names) => {
                for name in names {
                    log::line(format_args!(
                        "press  {name}: the last host stopped during it"
                    ));
                }
            }
            // Their keys then take no press, and the readers are still served.
            Err(e) => log::error(e),
        }
        Ok(lock)
    }

    fn abandon_runs(&self) -> Result<Vec<ActionName>> {
        if let Some(damage) = self.data.mend_action_states()? {
            log::error(damage);
        }
        self.data
            .change_action_states(|states| Ok(states.abandon()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAC: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn body(lines: &str) -> String {
        format!("{lines}mac {MAC}\n")
    }

    #[test]
    fn press_read() {
        let text = body("press 1\npage 9f2c41d07a3be518\naction approve\ncount 42\n");
        let press = Press::read(text.as_bytes()).unwrap();
        assert_eq!(press.page, "9f2c41d07a3be518");
        assert_eq!(press.action, "approve");
        assert_eq!(press.count, 42);
        assert_eq!(press.mac, MAC);
        assert_eq!(
            press.signed,
            b"press 1\npage 9f2c41d07a3be518\naction approve\ncount 42\n"
        );
    }

    #[test]
    fn other_bodies_refused() {
        for lines in [
            "press 2\npage a\naction approve\ncount 1\n",
            "page a\naction approve\ncount 1\n",
            "press 1\npage a\naction approve\n",
            "press 1\npage a\naction approve\ncount +1\n",
            "press 1\npage a\naction approve\ncount 1\nextra 1\n",
            "press 1\naction approve\npage a\ncount 1\n",
            "press 1\r\npage a\r\naction approve\r\ncount 1\r\n",
        ] {
            assert!(Press::read(body(lines).as_bytes()).is_none(), "{lines:?}");
        }
        let whole = body("press 1\npage a\naction approve\ncount 1\n");
        assert!(Press::read(whole.trim_end().as_bytes()).is_none());
        assert!(Press::read(&whole.as_bytes()[..whole.len() - 3]).is_none());
        assert!(Press::read(b"").is_none());
        assert!(Press::read(&[0xff; 80]).is_none());
    }
}
