//! Operator CLI for inkslate.

use clap::Parser;

/// Smart-dock display host for CrossPoint Reader devices.
#[derive(Parser)]
#[command(name = "inkslate", version, about)]
struct Cli {}

fn main() {
    Cli::parse();
}
