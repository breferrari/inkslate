//! Operator CLI. Device and layout commands land with tasks T032 and T032a.

use clap::Parser;

/// Smart-dock display host for CrossPoint Reader devices.
#[derive(Parser)]
#[command(name = "inkslate", version, about)]
struct Cli {}

fn main() {
    Cli::parse();
}
