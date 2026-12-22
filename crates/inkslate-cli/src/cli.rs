use std::fmt;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use inkslate_core::{ActionLabel, ActionName, DeviceId, GrayLevels, KeyState, Orientation};
use inkslate_render::{Dither, Fit, Mode, Output, Presentation};
use inkslate_server::PullConfig;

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
    /// Show an image on a reader after its next pull.
    SetImage(SetImageArgs),
    /// Show the gray calibration chart on a reader after its next pull.
    SetChart {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Rotate a reader through several layouts and images.
    #[command(subcommand)]
    Playlist(PlaylistCommand),
    /// Give a reader pages that follow its own screen in the dock app.
    #[command(subcommand)]
    Deck(DeckCommand),
    /// Manage what keys on a reader can do on this host.
    #[command(subcommand)]
    Action(ActionCommands),
    /// Show actions as keys on a reader, in place of its layout in the dock app.
    #[command(subcommand)]
    Macropad(MacropadCommand),
    /// Ask the owner for a decision on a reader, and read the answer.
    #[command(subcommand)]
    Approval(ApprovalCommand),
    /// Show what a reader will display next and when it last pulled.
    Status {
        /// The reader to report on. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Run the frame pull listener, the playlist scheduler, and optionally MCP.
    Serve(ServeArgs),
}

#[derive(Debug, Subcommand)]
pub(crate) enum ApprovalCommand {
    /// Ask for an approval. It takes the reader's screen until it is answered.
    Ask(AskArgs),
    /// Show where the last approval asked on a reader stands.
    Status {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
        /// Fail unless the last approval is this one, as `ask` printed it.
        #[arg(long, value_name = "APPROVAL")]
        id: Option<String>,
    },
    /// Take back a reader's pending approval.
    Withdraw {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
        /// Fail unless the pending approval is this one, as `ask` printed it.
        #[arg(long, value_name = "APPROVAL")]
        id: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub(crate) enum ActionCommands {
    /// Add an action. To change one, remove it and add it again.
    ///
    /// A press runs the program with exactly these arguments, as the user who
    /// runs inkslate serve and in its folder. No shell reads them unless you
    /// name one. The program gets no input and its errors are not kept. The
    /// first line it prints becomes the key's state when it is 1 to 8 letters
    /// or digits, such as ON.
    ///
    /// A program that runs for 10 minutes is stopped. Programs it started
    /// itself are not, and what they print after it ends goes nowhere.
    Add(AddActionArgs),
    /// List the actions. Their commands are not shown.
    List,
    /// Remove an action, and its key from every reader.
    Remove {
        /// The action to remove.
        name: ActionName,
    },
    /// Set what an action's key says, until its next press.
    State {
        /// The action.
        name: ActionName,
        /// 1 to 8 letters or digits, such as ON, which makes the key solid.
        /// Leave it out for a key that says nothing.
        state: Option<KeyState>,
    },
}

#[derive(Args)]
pub(crate) struct AddActionArgs {
    /// A name of up to 24 lowercase letters, digits, and hyphens.
    pub(crate) name: ActionName,
    /// What the key is called, in at most 16 characters.
    #[arg(long)]
    pub(crate) label: ActionLabel,
    /// Send the press on the first tap. Without this a key takes two.
    #[arg(long)]
    pub(crate) one_tap: bool,
    /// The program to run and its arguments. A press is only recorded when
    /// there is none.
    #[arg(last = true, value_name = "PROGRAM")]
    pub(crate) command: Vec<String>,
}

impl fmt::Debug for AddActionArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AddActionArgs")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Subcommand)]
pub(crate) enum MacropadCommand {
    /// Replace a reader's keys. Its sleep frame stays.
    Set {
        /// One to six actions, in the order of their keys.
        #[arg(required = true, value_name = "NAME")]
        names: Vec<ActionName>,
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Show a reader's keys.
    Show {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Remove a reader's keys. Its app shows the layout again.
    Clear {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
}

#[derive(Debug, Args)]
pub(crate) struct AskArgs {
    /// Who asks, in at most 24 characters.
    #[arg(long, value_name = "NAME")]
    pub(crate) asker: String,
    /// What is asked, in at most 80 characters.
    #[arg(long, value_name = "TEXT")]
    pub(crate) question: String,
    /// One line of context, in at most 96 characters.
    #[arg(long, value_name = "TEXT", default_value = "")]
    pub(crate) context: String,
    /// A fact as NAME=VALUE. Up to three.
    #[arg(long, value_name = "NAME=VALUE", value_parser = parse_fact)]
    pub(crate) fact: Vec<(String, String)>,
    /// A line of change. Up to three.
    #[arg(long, value_name = "LINE", allow_hyphen_values = true)]
    pub(crate) change: Vec<String>,
    /// How long the owner has to answer, up to 86400. Defaults to 900.
    #[arg(long, value_name = "SECONDS")]
    pub(crate) limit_seconds: Option<u64>,
    /// The reader. Defaults to the primary.
    #[arg(long, value_name = "ID")]
    pub(crate) device: Option<DeviceId>,
}

fn parse_fact(text: &str) -> Result<(String, String), String> {
    text.split_once('=')
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .ok_or_else(|| "a fact is written NAME=VALUE".to_owned())
}

#[derive(Debug, Subcommand)]
pub(crate) enum PlaylistCommand {
    /// Replace a reader's playlist and show its first entry.
    Set {
        /// A JSON file with the interval and the entries, or - for standard input.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Show a reader's playlist and where it stands.
    Show {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Move to the next entry now.
    Advance {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Remove a reader's playlist. The frame it last showed stays.
    Clear {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
}

#[derive(Debug, Subcommand)]
pub(crate) enum DeckCommand {
    /// Replace a reader's deck. Its own screen and sleep frame stay.
    Set {
        /// A JSON file with the pages, or - for standard input.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Show a reader's deck.
    Show {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
    /// Remove a reader's deck.
    Clear {
        /// The reader. Defaults to the primary.
        #[arg(long, value_name = "ID")]
        device: Option<DeviceId>,
    },
}

#[derive(Debug, Args)]
pub(crate) struct SetImageArgs {
    /// A PNG, JPEG, BMP, or WebP file, at most 10 MB.
    #[arg(value_name = "FILE")]
    pub(crate) file: PathBuf,
    /// How the image fills the screen.
    #[arg(long, value_enum, default_value_t = FitArg::Cover)]
    pub(crate) fit: FitArg,
    /// How the frame is dressed.
    #[arg(long, value_enum, default_value_t = PresentationArg::Gallery)]
    pub(crate) presentation: PresentationArg,
    /// A short name, shown when captioned.
    #[arg(long)]
    pub(crate) title: Option<String>,
    /// A one-line credit, shown when captioned.
    #[arg(long)]
    pub(crate) caption: Option<String>,
    /// Draw the date and time the image was set.
    #[arg(long)]
    pub(crate) stamp: bool,
    #[command(flatten)]
    pub(crate) output: OutputArgs,
    /// The reader to render for. Defaults to the primary.
    #[arg(long, value_name = "ID")]
    pub(crate) device: Option<DeviceId>,
}

#[derive(Debug, Args)]
pub(crate) struct OutputArgs {
    /// The gray depth of the frame.
    #[arg(long, value_enum, default_value_t = ModeArg::Gray4)]
    pub(crate) mode: ModeArg,
    /// How image areas are dithered.
    #[arg(long, value_enum, default_value_t = DitherArg::Ordered)]
    pub(crate) dither: DitherArg,
}

impl From<&OutputArgs> for Output {
    fn from(args: &OutputArgs) -> Self {
        Self {
            mode: match args.mode {
                ModeArg::Gray4 => Mode::Gray4,
                ModeArg::Mono1 => Mode::Mono1,
            },
            dither: match args.dither {
                DitherArg::Ordered => Dither::Ordered,
                DitherArg::FloydSteinberg => Dither::FloydSteinberg,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum ModeArg {
    /// Four gray levels.
    Gray4,
    /// Ink and paper only, for text-heavy layouts.
    Mono1,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum DitherArg {
    /// A fixed pattern, stable from frame to frame.
    Ordered,
    /// Error diffusion, smoother on photographs.
    FloydSteinberg,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum FitArg {
    /// Fill the screen and crop what overflows.
    Cover,
    /// Show the whole image with paper around it.
    Contain,
}

impl From<FitArg> for Fit {
    fn from(arg: FitArg) -> Self {
        match arg {
            FitArg::Cover => Self::Cover,
            FitArg::Contain => Self::Contain,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum PresentationArg {
    /// The image alone, edge to edge.
    Gallery,
    /// A paper margin and an ink border.
    Framed,
    /// A strip below with the title and caption.
    Captioned,
}

impl From<PresentationArg> for Presentation {
    fn from(arg: PresentationArg) -> Self {
        match arg {
            PresentationArg::Gallery => Self::Gallery,
            PresentationArg::Framed => Self::Framed,
            PresentationArg::Captioned => Self::Captioned,
        }
    }
}

#[derive(Debug, Args)]
pub(crate) struct SetLayoutArgs {
    /// The layout to show.
    #[arg(value_enum)]
    pub(crate) layout: LayoutArg,
    /// A JSON file with the layout's payload, or - for standard input. In media's,
    /// `keys` names one to three actions to show as keys in the dock app.
    #[arg(long, value_name = "FILE")]
    pub(crate) payload: PathBuf,
    #[command(flatten)]
    pub(crate) output: OutputArgs,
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
    #[arg(long, default_value_t = PullConfig::default().port)]
    pub(crate) port: u16,
    /// Requests allowed per client address per minute.
    #[arg(long, value_name = "N", default_value_t = PullConfig::default().requests_per_minute)]
    pub(crate) rate_limit: u32,
    /// Also run the MCP endpoint on this localhost port. Off when not given.
    /// Publish it to the tailnet with tailscale serve, never with Funnel.
    #[arg(long, value_name = "PORT")]
    pub(crate) mcp_port: Option<u16>,
    /// A browser origin allowed to call MCP, such as the tailnet HTTPS address.
    #[arg(long, value_name = "ORIGIN", requires = "mcp_port")]
    pub(crate) allow_origin: Vec<String>,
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
    /// Set the grays measured on a reader's panel, used to dither images.
    SetGrayLevels {
        /// The reader that was measured.
        id: DeviceId,
        /// Black to white, such as 0,100,220,255.
        #[arg(value_name = "LEVELS", value_parser = parse_gray_levels, required_unless_present = "clear")]
        levels: Option<GrayLevels>,
        /// Go back to the reference table for the reader's panel.
        #[arg(long, conflicts_with = "levels")]
        clear: bool,
    },
    /// Replace a reader's pull token and print the new one.
    RotateToken {
        /// The reader whose token to replace.
        id: DeviceId,
    },
    /// Turn a reader's buttons on or off, and manage the secret they sign with.
    #[command(subcommand)]
    Actions(ActionsCommand),
}

#[derive(Debug, Subcommand)]
pub(crate) enum ActionsCommand {
    /// Turn actions on for a reader and print its secret.
    Enable {
        /// The reader whose buttons to turn on.
        id: DeviceId,
    },
    /// Replace a reader's action secret and print the new one.
    Rotate {
        /// The reader whose secret to replace.
        id: DeviceId,
    },
    /// Turn actions off for a reader. Its buttons stop working at once.
    Disable {
        /// The reader whose buttons to turn off.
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
