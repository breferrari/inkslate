use std::io::Write;

use inkslate_core::{Action, ActionCommand, ActionName, ActionRegistry, KeyState, Taps};
use inkslate_server::{ActionView, Dock};

use crate::Result;
use crate::cli::{ActionCommands, AddActionArgs};
use crate::host::Host;

pub(crate) fn run(command: ActionCommands, host: &Host, out: &mut impl Write) -> Result<()> {
    match command {
        ActionCommands::Add(args) => add(args, host, out),
        ActionCommands::List => list(host, out),
        ActionCommands::Remove { name } => remove(&name, host, out),
        ActionCommands::State { name, state } => set_state(&name, state, host, out),
    }
}

fn add(args: AddActionArgs, host: &Host, out: &mut impl Write) -> Result<()> {
    let command = match args.command {
        words if words.is_empty() => None,
        words => Some(ActionCommand::new(words)?),
    };
    let action = Action {
        name: args.name,
        label: args.label,
        taps: if args.one_tap { Taps::One } else { Taps::Two },
        command,
    };
    let _lock = host.data.lock_actions()?;
    let file = host.data.actions_file();
    let mut actions = ActionRegistry::load(&file)?;
    actions.add(action.clone())?;
    Dock::open(host.data.clone())?.forget_action(&action.name)?;
    actions.save(&file)?;

    let runs = if action.command.is_some() {
        "runs its command"
    } else {
        "is only recorded, for it has no command"
    };
    let taps = match action.taps {
        Taps::One => "one tap",
        Taps::Two => "two taps",
    };
    writeln!(
        out,
        "Added {} ({}, {taps}). A press {runs}.",
        action.name, action.label
    )?;
    writeln!(
        out,
        "Put it on a reader with: inkslate macropad set {}",
        action.name
    )?;
    Ok(())
}

fn list(host: &Host, out: &mut impl Write) -> Result<()> {
    let actions = Dock::open(host.data.clone())?.actions()?;
    if actions.is_empty() {
        writeln!(out, "No actions. Add one with: inkslate action add")?;
    }
    for action in &actions {
        show(action, out)?;
    }
    Ok(())
}

/// One line for an action. It says whether there is a command and not what it
/// is, which can hold a password.
pub(crate) fn show(action: &ActionView, out: &mut impl Write) -> Result<()> {
    let state = action.state.as_ref().map_or("-", KeyState::as_str);
    let command = if action.has_command {
        "command"
    } else {
        "no command"
    };
    let pressed = action.last_press.as_deref().unwrap_or("never");
    writeln!(
        out,
        "{:<name$}  {:<label$}  taps {}  {state:<state_width$}  {command:<10}  last press {pressed}",
        action.name.as_str(),
        action.label.as_str(),
        action.taps.count(),
        name = ActionName::MAX_CHARS,
        label = inkslate_core::ActionLabel::MAX_CHARS,
        state_width = KeyState::MAX_CHARS,
    )?;
    Ok(())
}

fn remove(name: &ActionName, host: &Host, out: &mut impl Write) -> Result<()> {
    let dock = Dock::open(host.data.clone())?;
    // Held to the end, so that an action added again under this name does
    // not lose its key and its state.
    let _lock = host.data.lock_actions()?;
    let file = host.data.actions_file();
    let mut actions = ActionRegistry::load(&file)?;
    actions.remove(name)?;
    // Saved while the states are held, so that no press starts its command
    // in between.
    host.data.change_action_states(|states| {
        states.remove(name)?;
        actions.save(&file)
    })?;
    dock.forget_action(name)?;
    writeln!(out, "Removed {name}, and its key from every macropad.")?;
    Ok(())
}

fn set_state(
    name: &ActionName,
    state: Option<KeyState>,
    host: &Host,
    out: &mut impl Write,
) -> Result<()> {
    Dock::open(host.data.clone())?.set_action_state(name, state.clone())?;
    match state {
        Some(state) => writeln!(out, "{name} now says {state}.")?,
        None => writeln!(out, "{name} now says nothing.")?,
    }
    Ok(())
}
