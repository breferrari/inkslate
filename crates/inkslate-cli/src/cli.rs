use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use inkslate_core::{DeviceId, GrayLevels, Orientation};

/// Smart-dock display host for CrossPoint Reader devices.
#[derive(Debug, Parser)]
#[command(name = "inkslate", version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Register and manage readers.
    #[command(subcommand)]
    Device(DeviceCommand),
    /// Render a layout for a reader and store it for the next pull.
    SetLayout(SetLayoutArgs),
    /// Run the frame pull listener on localhost.
    Serve(ServeArgs),
}

#[derive(Debug, Args)]
pub(crate) struct SetLayoutArgs {
    /// The layout to show.
    #[arg(value_enum)]
    pub(crate) layout: LayoutArg,
    /// A JSON file with the layout's payload, or - for standard input.
    #[arg(long, value_name = "FILE")]
    pub(crate) payload: PathBuf,
    /// The reader to render for. Defaults to the primary.
    #[arg(long, value_name = "ID")]
    pub(crate) device: Option<DeviceId>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum LayoutArg {
    Command,
    Focus,
    #[value(name = "agent_feed")]
    AgentFeed,
    Media,
}

impl LayoutArg {
    /// The layout's name in a payload document.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Focus => "focus",
            Self::AgentFeed => "agent_feed",
            Self::Media => "media",
        }
    }
}

#[derive(Debug, Args)]
pub(crate) struct ServeArgs {
    /// The localhost port to listen on.
    #[arg(long, default_value_t = 8788)]
    pub(crate) port: u16,
    /// Requests allowed per client address per minute.
    #[arg(long, value_name = "N", default_value_t = 60)]
    pub(crate) rate_limit: u32,
}

#[derive(Debug, Subcommand)]
pub(crate) enum DeviceCommand {
    /// Register a reader and print its pull token.
    Add(AddArgs),
    /// List registered readers. Pull tokens are not shown.
    List,
    /// Make a reader the default for commands that name none.
    SetPrimary {
        /// The reader to make primary.
        id: DeviceId,
    },
    /// Remove a reader and its stored frame.
    Remove {
        /// The reader to remove.
        id: DeviceId,
        /// Make this reader primary first. Needed to remove the primary
        /// while other readers remain.
        #[arg(long, value_name = "ID")]
        new_primary: Option<DeviceId>,
    },
    /// Replace a reader's pull token and print the new one.
    RotateToken {
        /// The reader whose token to replace.
        id: DeviceId,
    },
}

#[derive(Debug, Args)]
pub(crate) struct AddArgs {
    /// A name for the reader: lowercase letters, digits and hyphens.
    pub(crate) id: DeviceId,
    /// The hardware model, such as xteink-x4-pro.
    #[arg(long, value_name = "PROFILE")]
    pub(crate) profile: String,
    /// The panel controller this unit reports. Defaults to the profile's.
    #[arg(long, value_name = "CONTROLLER")]
    pub(crate) panel: Option<String>,
    /// How the reader sits in its dock.
    #[arg(long, value_enum, default_value_t = OrientationArg::Portrait)]
    pub(crate) orientation: OrientationArg,
    /// Measured grays for this unit, black to white, such as 0,43,125,255.
    #[arg(long, value_name = "LEVELS", value_parser = parse_gray_levels)]
    pub(crate) gray_levels: Option<GrayLevels>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum OrientationArg {
    Portrait,
    LandscapeCw,
    LandscapeCcw,
}

impl From<OrientationArg> for Orientation {
    fn from(arg: OrientationArg) -> Self {
        match arg {
            OrientationArg::Portrait => Self::Portrait,
            OrientationArg::LandscapeCw => Self::LandscapeCw,
            OrientationArg::LandscapeCcw => Self::LandscapeCcw,
        }
    }
}

fn parse_gray_levels(text: &str) -> Result<GrayLevels, String> {
    let levels: Vec<u8> = text
        .split(',')
        .map(|part| part.trim().parse())
        .collect::<Result<_, _>>()
        .map_err(|_| "each level must be a number from 0 to 255".to_owned())?;
    levels
        .try_into()
        .map_err(|_| "expected four levels, such as 0,43,125,255".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gray_levels_parse() {
        assert_eq!(parse_gray_levels("0,43,125,255"), Ok([0, 43, 125, 255]));
        assert_eq!(parse_gray_levels("0, 43, 125, 255"), Ok([0, 43, 125, 255]));
    }

    #[test]
    fn gray_levels_malformed() {
        for text in ["", "0,43,125", "0,43,125,255,9", "0,43,125,256", "a,b,c,d"] {
            assert!(parse_gray_levels(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn command_tree() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
