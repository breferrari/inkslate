use std::io::{ErrorKind, PipeReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use inkslate_core::{ActionCommand, ActionName, DataDir, DeviceId, Ended, KeyState, RunId};

use crate::{Result, log};

/// The most bytes of a command's output the host looks at.
const HEAD_BYTES: usize = 256;

/// What the host writes behind the output of a command that has ended. No
/// state holds it.
const END_MARK: u8 = 0;

const FIRST_LOOK: Duration = Duration::from_millis(5);
const LAST_LOOK: Duration = Duration::from_millis(50);

/// How long a press waits for its command, and how long a command may run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunLimits {
    /// The answer to a press goes out after this, ended or not.
    pub answer: Duration,
    /// The host ends a command that has run for this long.
    pub run: Duration,
}

impl Default for RunLimits {
    fn default() -> Self {
        Self {
            answer: Duration::from_secs(5),
            run: Duration::from_secs(10 * 60),
        }
    }
}

/// How a command ended.
#[derive(Debug, PartialEq, Eq)]
enum Ending {
    Well(Option<KeyState>),
    Failed,
    Stopped,
    NotStarted(ErrorKind),
}

/// A run already recorded, and what it needs to record its end.
pub(super) struct Run {
    pub(super) data: DataDir,
    pub(super) device: DeviceId,
    pub(super) action: ActionName,
    pub(super) id: RunId,
    pub(super) command: ActionCommand,
    pub(super) limit: Duration,
}

impl Run {
    /// Runs the command on a thread of its own. The receiver hears when its
    /// end is recorded.
    pub(super) fn start(self) -> Receiver<()> {
        let (done, ended) = mpsc::channel();
        let run = Arc::new(self);
        let worker = Arc::clone(&run);
        let started = thread::Builder::new().spawn(move || {
            worker.finish(execute(&worker.command, worker.limit));
            let _ = done.send(());
        });
        if let Err(e) = started {
            run.finish(Ending::NotStarted(e.kind()));
        }
        ended
    }

    fn finish(&self, ending: Ending) {
        match &ending {
            Ending::Well(_) => self.log("done"),
            Ending::Failed => self.log("failed"),
            Ending::Stopped => self.log("stopped at its time limit"),
            Ending::NotStarted(kind) => self.log(format_args!("could not start: {kind}")),
        }
        let ended = match ending {
            Ending::Well(state) => Ended::Well(state),
            _ => Ended::Badly,
        };
        let recorded: Result<()> = self.data.change_action_states(|states| {
            states.finish(&self.action, &self.id, ended);
            Ok(())
        });
        if let Err(e) = recorded {
            log::error(e);
        }
    }

    fn log(&self, how: impl std::fmt::Display) {
        log_press(&self.device, &self.action, how);
    }
}

/// Writes how a press ended. It takes no command and no output, so that none
/// reaches the log.
pub(super) fn log_press(device: &DeviceId, action: &ActionName, how: impl std::fmt::Display) {
    log::line(format_args!("press  {device} {action}: {how}"));
}

/// Runs a command to its end, or to `limit`.
fn execute(command: &ActionCommand, limit: Duration) -> Ending {
    match attempt(command, limit) {
        Ok(ending) => ending,
        Err(e) => Ending::NotStarted(e.kind()),
    }
}

fn attempt(command: &ActionCommand, limit: Duration) -> std::io::Result<Ending> {
    let (output, input) = std::io::pipe()?;
    let mut mark = input.try_clone()?;
    let ended = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&ended);
    let reader = thread::Builder::new().spawn(move || head(output, &seen))?;

    let started = Command::new(command.program())
        .args(command.arguments())
        .stdin(Stdio::null())
        .stdout(input)
        .stderr(Stdio::null())
        .spawn();
    let success = started.map(|child| wait(child, limit));

    // A program the command left behind can hold the pipe open, so its end
    // would never come. The mark wakes the reader in its place. The reader
    // may have closed the pipe by now, which is as good.
    ended.store(true, Ordering::SeqCst);
    let _ = mark.write_all(&[END_MARK]);
    let said = reader.join().unwrap_or_default();

    Ok(match success? {
        Some(true) => Ending::Well(state_in(&said)),
        Some(false) => Ending::Failed,
        None => Ending::Stopped,
    })
}

/// Waits for a program and says whether it ended without an error. `None`
/// when it was ended here, at `limit`.
fn wait(mut child: Child, limit: Duration) -> Option<bool> {
    let started = Instant::now();
    let mut pause = FIRST_LOOK;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status.success()),
            Ok(None) if started.elapsed() < limit => {
                thread::sleep(pause.min(limit.saturating_sub(started.elapsed())));
                pause = (pause * 2).min(LAST_LOOK);
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Some(false);
            }
        }
    }
}

/// Reads a command's output until it has ended, and keeps its first line or
/// the start of it. The rest is dropped as it comes, so the command never
/// waits for room in the pipe.
fn head(mut output: PipeReader, ended: &AtomicBool) -> Vec<u8> {
    let mut kept = Vec::with_capacity(HEAD_BYTES);
    let mut chunk = [0; 4096];
    let mut whole = false;
    loop {
        let read = match output.read(&mut chunk) {
            Ok(0) => return kept,
            Ok(read) => read,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return kept,
        };
        if !whole {
            let room = HEAD_BYTES - kept.len();
            kept.extend(chunk[..read].iter().take(room));
            whole = kept.len() == HEAD_BYTES
                || kept.iter().any(|&byte| byte == b'\n' || byte == END_MARK);
        }
        if whole && ended.load(Ordering::SeqCst) {
            return kept;
        }
    }
}

/// The state the first line of an output names, if it names one.
fn state_in(output: &[u8]) -> Option<KeyState> {
    let line = output
        .split(|&byte| byte == b'\n' || byte == END_MARK)
        .next()?;
    let line = std::str::from_utf8(line).ok()?;
    KeyState::new(line.strip_suffix('\r').unwrap_or(line)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(20);

    /// A command for the shell of the platform the test runs on.
    /// In `cmd`, `echo on` prints nothing, and `echo(on` prints the word.
    fn shell(unix: &str, windows: &str) -> ActionCommand {
        let words = if cfg!(windows) {
            ["cmd", "/C", windows]
        } else {
            ["sh", "-c", unix]
        };
        ActionCommand::new(words.map(str::to_owned).into()).unwrap()
    }

    fn well(state: &str) -> Ending {
        Ending::Well(Some(KeyState::new(state).unwrap()))
    }

    #[test]
    fn output_names_the_state() {
        for (output, state) in [
            (&b"on\n"[..], Some("ON")),
            (b"pass\r\nmore\n", Some("PASS")),
            (b"42\0", Some("42")),
            (b"\0", None),
            (b"\non\n", None),
            (b"two words\n", None),
            (b" on\n", None),
            (b"123456789\n", None),
            (b"\xff\n", None),
        ] {
            let read = state_in(output);
            assert_eq!(read.as_ref().map(KeyState::as_str), state, "{output:?}");
        }
    }

    #[test]
    fn endings_told_apart() {
        assert_eq!(execute(&shell("echo on", "echo(on"), LONG), well("ON"));
        let silent = shell("exit 0", "exit 0");
        assert_eq!(execute(&silent, LONG), Ending::Well(None));
        let failed = shell("echo on; exit 3", "echo(on& exit 3");
        assert_eq!(execute(&failed, LONG), Ending::Failed);
        let missing = ActionCommand::new(vec!["inkslate-no-such-program".into()]).unwrap();
        assert_eq!(
            execute(&missing, LONG),
            Ending::NotStarted(ErrorKind::NotFound)
        );
    }

    #[test]
    fn arguments_pass_unread() {
        // A shell would expand these, and split the first one.
        let words = if cfg!(windows) {
            vec!["cmd", "/C", "echo", "PASS"]
        } else {
            vec!["printf", "%.4s", "PASS $(exit 1); `exit 1` *"]
        };
        let command = ActionCommand::new(words.into_iter().map(str::to_owned).collect());
        assert_eq!(execute(&command.unwrap(), LONG), well("PASS"));
    }

    #[test]
    fn long_output_dropped() {
        let line = "x".repeat(100);
        let command = shell(
            &format!("echo on; i=0; while [ $i -lt 5000 ]; do echo {line}; i=$((i+1)); done"),
            &format!("echo(on& for /L %i in (1,1,5000) do @echo {line}"),
        );
        assert_eq!(execute(&command, LONG), well("ON"));
    }

    #[test]
    fn endless_output_stopped() {
        let command = shell(
            "while :; do echo on; done",
            "for /L %i in (0,0,1) do @echo(on",
        );
        let limit = Duration::from_millis(300);
        let started = Instant::now();
        assert_eq!(execute(&command, limit), Ending::Stopped);
        assert!(started.elapsed() >= limit && started.elapsed() < LONG);
    }

    #[test]
    fn child_left_behind() {
        // `execute` joins its reader, so its return shows that none is left.
        let command = shell(
            "sleep 15 & echo on",
            "start /b ping -n 15 127.0.0.1 & echo(on",
        );
        let started = Instant::now();
        let ending = execute(&command, LONG);
        assert!(started.elapsed() < Duration::from_secs(10));
        // On Windows the child's own first line can come first.
        assert!(ending == well("ON") || cfg!(windows), "{ending:?}");
    }
}
