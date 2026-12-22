use super::{Dock, Slot};
use crate::sign::{self, TAG_DIGITS};
use crate::{Result, clock};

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
    pub(crate) fn press(&self, device_id: &str, token: &str, body: &[u8]) -> Result<Pressed> {
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(Pressed::Denied);
        };
        let lock = self.data.lock_slot(&device.id)?;
        // The token and the secret may have been replaced during the wait.
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(Pressed::Denied);
        };
        let slot = Slot {
            device: device.clone(),
            _lock: lock,
        };
        let Some(secret) = &device.action_secret else {
            return Ok(Pressed::Denied);
        };
        let Some(press) = Press::read(body) else {
            return Ok(Pressed::Refused);
        };
        if !sign::verifies(secret, press.signed, press.mac) {
            return Ok(Pressed::Refused);
        }
        let now = clock::unix_now();
        let fresh = press.count > self.settle_count(&slot)?;
        match self.pending(&device.id, now)? {
            Some(held) if fresh && held.approval.id() == press.page => {
                self.decide(&slot, held, &press, now)
            }
            _ => Ok(Pressed::Stale(self.screen_now(device)?)),
        }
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
