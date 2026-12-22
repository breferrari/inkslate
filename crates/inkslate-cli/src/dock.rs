use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

use inkslate_core::{ApprovalState, DataDir, DeviceId, FrameMeta, NewApproval, PullOutcome};
use inkslate_render::Layout;
use inkslate_server::{
    Deck, DeckRequest, Dock, ImageRequest, ImageSource, Macropad, MacropadChange, McpConfig,
    Outcome, Playlist, PlaylistRequest, PullConfig, ServeConfig, serve as run_listeners,
};

use crate::cli::{
    ApprovalCommand, DeckCommand, MacropadCommand, PlaylistCommand, ServeArgs, SetImageArgs,
    SetLayoutArgs,
};
use crate::{Error, Result, action};

const STDIN: &str = "-";
const SHORT_HASH: usize = 12;

pub(crate) fn set_layout(args: &SetLayoutArgs, out: &mut impl Write) -> Result<()> {
    let layout = read_layout(args.layout.name(), &args.payload)?;
    let dock = open()?;
    let meta = dock.set_layout(args.device.as_ref(), layout, (&args.output).into())?;
    report(&meta, out)
}

pub(crate) fn set_image(args: &SetImageArgs, out: &mut impl Write) -> Result<()> {
    let bytes = fs::read(&args.file).map_err(|e| Error::Payload {
        path: args.file.display().to_string(),
        reason: e.to_string(),
    })?;
    let request = ImageRequest {
        source: ImageSource::Inline(bytes),
        fit: args.fit.into(),
        presentation: args.presentation.into(),
        title: args.title.clone(),
        caption: args.caption.clone(),
        show_stamp: args.stamp,
        output: (&args.output).into(),
    };
    let meta = open()?.set_image(args.device.as_ref(), &request)?;
    report(&meta, out)
}

pub(crate) fn set_chart(device: Option<&DeviceId>, out: &mut impl Write) -> Result<()> {
    let meta = open()?.set_chart(device)?;
    report(&meta, out)
}

pub(crate) fn playlist(command: &PlaylistCommand, out: &mut impl Write) -> Result<()> {
    let dock = open()?;
    match command {
        PlaylistCommand::Set { file, device } => {
            let request: PlaylistRequest = read_json(file)?;
            show_playlist(&dock.set_playlist(device.as_ref(), &request)?, out)
        }
        PlaylistCommand::Show { device } => match dock.playlist(device.as_ref())? {
            Some(playlist) => show_playlist(&playlist, out),
            None => Ok(writeln!(out, "No playlist is set.")?),
        },
        PlaylistCommand::Advance { device } => {
            show_playlist(&dock.advance_playlist(device.as_ref())?, out)
        }
        PlaylistCommand::Clear { device } => {
            let message = if dock.clear_playlist(device.as_ref())? {
                "Playlist removed. The reader keeps its current frame."
            } else {
                "No playlist is set."
            };
            Ok(writeln!(out, "{message}")?)
        }
    }
}

fn show_playlist(playlist: &Playlist, out: &mut impl Write) -> Result<()> {
    writeln!(
        out,
        "Playlist for {}: {} entries, {} seconds each.",
        playlist.device_id,
        playlist.entries.len(),
        playlist.interval_seconds,
    )?;
    for (index, name) in playlist.entries.iter().enumerate() {
        let mark = if index == playlist.index { ">" } else { " " };
        writeln!(out, "{mark} {}. {name}", index + 1)?;
    }
    writeln!(
        out,
        "Next change: {}, while inkslate serve is running.",
        playlist.next_at
    )?;
    Ok(())
}

pub(crate) fn deck(command: &DeckCommand, out: &mut impl Write) -> Result<()> {
    let dock = open()?;
    match command {
        DeckCommand::Set { file, device } => {
            let request: DeckRequest = read_json(file)?;
            show_deck(&dock.set_deck(device.as_ref(), request)?, out)
        }
        DeckCommand::Show { device } => match dock.deck(device.as_ref())? {
            Some(deck) => show_deck(&deck, out),
            None => Ok(writeln!(out, "No deck is set.")?),
        },
        DeckCommand::Clear { device } => {
            let message = if dock.clear_deck(device.as_ref())? {
                "Deck removed."
            } else {
                "No deck is set."
            };
            Ok(writeln!(out, "{message}")?)
        }
    }
}

fn show_deck(deck: &Deck, out: &mut impl Write) -> Result<()> {
    writeln!(
        out,
        "Deck for {}: {}, set {}.",
        deck.device_id,
        pages_after(deck.pages.len()),
        deck.set_at
    )?;
    for (place, page) in (2..).zip(&deck.pages) {
        let layout = page.content.name();
        match &page.name {
            Some(name) => writeln!(out, "  {place}. {} ({layout})", name.as_str())?,
            None => writeln!(out, "  {place}. {layout}")?,
        }
    }
    Ok(())
}

fn pages_after(count: usize) -> String {
    let noun = if count == 1 { "page" } else { "pages" };
    format!("{count} {noun} after its screen")
}

pub(crate) fn macropad(command: MacropadCommand, out: &mut impl Write) -> Result<()> {
    let dock = open()?;
    match command {
        MacropadCommand::Set { names, device } => {
            let change = MacropadChange {
                keys: Some(names),
                ..MacropadChange::default()
            };
            show_macropad(&dock.change_macropad(device.as_ref(), &change)?, out)
        }
        MacropadCommand::Show { device } => show_macropad(&dock.macropad(device.as_ref())?, out),
        MacropadCommand::Clear { device } => {
            let message = if dock.clear_macropad(device.as_ref())? {
                "Macropad removed."
            } else {
                "No macropad is set."
            };
            Ok(writeln!(out, "{message}")?)
        }
    }
}

fn show_macropad(macropad: &Macropad, out: &mut impl Write) -> Result<()> {
    if macropad.keys.is_empty() {
        return Ok(writeln!(out, "No macropad is set.")?);
    }
    writeln!(out, "Macropad for {}:", macropad.device_id)?;
    for name in &macropad.keys {
        if let Some(key) = macropad.actions.iter().find(|one| &one.name == name) {
            action::show(key, out)?;
        }
    }
    Ok(())
}

pub(crate) fn approval(command: ApprovalCommand, out: &mut impl Write) -> Result<()> {
    let dock = open()?;
    match command {
        ApprovalCommand::Ask(args) => {
            let new = NewApproval {
                asker: args.asker,
                question: args.question,
                context: args.context,
                facts: args.fact,
                changes: args.change,
                limit_secs: args.limit_seconds,
            };
            show_outcome(&dock.ask(args.device.as_ref(), new)?, out)
        }
        ApprovalCommand::Status { device, id } => {
            match dock.approval(device.as_ref(), id.as_deref())? {
                Some(outcome) => show_outcome(&outcome, out),
                None => Ok(writeln!(out, "No approval has been asked.")?),
            }
        }
        ApprovalCommand::Withdraw { device, id } => {
            show_outcome(&dock.withdraw(device.as_ref(), id.as_deref())?, out)
        }
    }
}

fn show_outcome(outcome: &Outcome, out: &mut impl Write) -> Result<()> {
    writeln!(
        out,
        "Approval {} on {}: {}",
        outcome.id, outcome.device_id, outcome.question
    )?;
    match (&outcome.state, &outcome.expires_at) {
        (ApprovalState::Pending, Some(expires_at)) => {
            writeln!(out, "Pending since {}, until {expires_at}", outcome.at)?;
        }
        (state, _) => {
            let mut name = state.name().to_owned();
            if let Some(first) = name.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            writeln!(out, "{name} at {}", outcome.at)?;
        }
    }
    Ok(())
}

pub(crate) fn status(device: Option<&DeviceId>, out: &mut impl Write) -> Result<()> {
    let status = open()?.status(device)?;
    let role = if status.is_primary { ", primary" } else { "" };
    writeln!(
        out,
        "{} ({}, panel {}, {}{role})",
        status.device_id, status.profile_id, status.panel_variant, status.orientation,
    )?;
    let waiting = status.approval_pending();
    if waiting {
        writeln!(out, "Next sleep shows: the waiting approval. Under it:")?;
    }
    match &status.frame {
        Some(frame) => {
            writeln!(
                out,
                "Next sleep shows: {}, {}x{}, hash {}",
                frame.layout,
                frame.width,
                frame.height,
                short(&frame.hash),
            )?;
            writeln!(out, "Rendered: {}", frame.rendered_at)?;
        }
        None if !status.problems.is_empty() => {
            writeln!(out, "Next sleep shows: not known, for the damage below.")?;
        }
        None => writeln!(out, "Next sleep shows: the placeholder. No content is set.")?,
    }
    match &status.last_pull {
        Some(pull) => {
            let what = match pull.outcome {
                PullOutcome::Frame => "frame",
                PullOutcome::Placeholder => "placeholder",
                PullOutcome::Screen => "screen",
            };
            writeln!(out, "Last pull: {}, {what} {}", pull.at, short(&pull.hash))?;
            let current = status.frame.as_ref().map(|frame| frame.hash.as_str());
            if !waiting && current.is_some_and(|hash| hash != pull.hash) {
                writeln!(out, "The reader has not pulled the current frame yet.")?;
            }
        }
        None => writeln!(out, "Last pull: never")?,
    }
    if let Some(pull) = &status.last_screen_pull {
        writeln!(out, "Last screen: {}, {}", pull.at, short(&pull.hash))?;
    }
    for problem in &status.problems {
        writeln!(out, "Damaged: {problem}")?;
    }
    if let Some(approval) = &status.approval {
        show_outcome(approval, out)?;
    }
    if let Some(count) = status.deck_pages {
        writeln!(out, "Deck: {}", pages_after(count))?;
    }
    if let Some(playlist) = &status.playlist {
        writeln!(
            out,
            "Playlist: entry {} of {}, next change {}",
            playlist.index + 1,
            playlist.entries.len(),
            playlist.next_at,
        )?;
    }
    Ok(())
}

fn short(hash: &str) -> &str {
    &hash[..SHORT_HASH.min(hash.len())]
}

fn report(meta: &FrameMeta, out: &mut impl Write) -> Result<()> {
    writeln!(
        out,
        "Rendered {} for {}: {}x{}, hash {}.",
        meta.layout,
        meta.device_id,
        meta.width,
        meta.height,
        short(&meta.hash),
    )?;
    writeln!(out, "The reader shows it after its next sleep.")?;
    Ok(())
}

pub(crate) fn serve(args: &ServeArgs, out: &mut impl Write) -> Result<()> {
    let dock = Arc::new(open()?);
    let config = ServeConfig {
        pull: PullConfig {
            port: args.port,
            requests_per_minute: args.rate_limit,
        },
        mcp: args.mcp_port.map(|port| McpConfig {
            port,
            allowed_origins: args.allow_origin.clone(),
            ..McpConfig::default()
        }),
    };
    writeln!(
        out,
        "Serving frames on http://127.0.0.1:{}.",
        config.pull.port
    )?;
    if let Some(mcp) = &config.mcp {
        writeln!(out, "Serving MCP on http://127.0.0.1:{}/mcp.", mcp.port)?;
    }
    writeln!(out, "Press Ctrl+C to stop.")?;
    out.flush()?;
    Ok(run_listeners(dock, config)?)
}

fn open() -> Result<Dock> {
    Ok(Dock::open(DataDir::from_env()?)?)
}

fn read_layout(name: &str, file: &Path) -> Result<Layout> {
    let payload: serde_json::Value = read_json(file)?;
    serde_json::from_value(serde_json::json!({ "layout": name, "payload": payload })).map_err(|e| {
        Error::Payload {
            path: file.display().to_string(),
            reason: e.to_string(),
        }
    })
}

fn read_json<T: serde::de::DeserializeOwned>(file: &Path) -> Result<T> {
    let invalid = |reason: String| Error::Payload {
        path: file.display().to_string(),
        reason,
    };
    let text = if file.as_os_str() == STDIN {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).map(|_| text)
    } else {
        fs::read_to_string(file)
    }
    .map_err(|e| invalid(e.to_string()))?;
    serde_json::from_str(&text).map_err(|e| invalid(e.to_string()))
}
