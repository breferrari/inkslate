//! Operator CLI for inkslate.

mod action;
mod cli;
mod device;
mod dock;
mod error;
mod host;

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Command};
use error::{Error, Result};
use host::Host;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli, &mut std::io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli, out: &mut impl Write) -> Result<()> {
    match cli.command {
        Command::Device(command) => device::run(command, &Host::from_env()?, out),
        Command::SetLayout(args) => dock::set_layout(&args, out),
        Command::SetImage(args) => dock::set_image(&args, out),
        Command::SetChart { device } => dock::set_chart(device.as_ref(), out),
        Command::Playlist(command) => dock::playlist(&command, out),
        Command::Deck(command) => dock::deck(&command, out),
        Command::Action(command) => action::run(command, &Host::from_env()?, out),
        Command::Macropad(command) => dock::macropad(command, out),
        Command::Approval(command) => dock::approval(command, out),
        Command::Status { device } => dock::status(device.as_ref(), out),
        Command::Serve(args) => dock::serve(&args, out),
    }
}
