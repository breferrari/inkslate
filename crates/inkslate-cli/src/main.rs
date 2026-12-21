//! Operator CLI for inkslate.

mod cli;
mod device;
mod error;
mod host;

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Command};
use error::Result;
use host::Host;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli, &mut std::io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli, out: &mut impl Write) -> Result<()> {
    let host = Host::from_env()?;
    match cli.command {
        Command::Device(command) => device::run(command, &host, out),
    }
}
