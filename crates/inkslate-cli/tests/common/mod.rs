//! What the CLI tests share.

use std::process::{Command, Output};

use tempfile::TempDir;

/// A data directory of its own, and the real binary to run against it.
pub struct Sandbox {
    pub data: TempDir,
}

impl Sandbox {
    pub fn new() -> Self {
        Self {
            data: tempfile::tempdir().unwrap(),
        }
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_inkslate"));
        command
            .args(args)
            .env("INKSLATE_DATA_DIR", self.data.path());
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// Registers a reader and gives its pull token.
    pub fn add(&self, id: &str, profile: &str) -> String {
        let output = self.run(&["device", "add", id, "--profile", profile]);
        assert!(output.status.success());
        token_in(&String::from_utf8(output.stdout).unwrap())
    }
}

/// The pull token a command printed.
pub fn token_in(stdout: &str) -> String {
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("Pull token: "))
        .expect("a pull token line")
        .to_owned()
}
