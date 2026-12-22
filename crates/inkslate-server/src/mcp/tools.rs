use std::collections::BTreeMap;

use inkslate_core::{ActionName, DeviceId, KeyState, NewApproval, Orientation};
use inkslate_render::{Layout, Output};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::{
    DeckPage, DeckRequest, Dock, EntryRequest, ImageRequest, MacropadChange, PlaylistRequest,
};

/// The fields every rendering tool takes besides its content.
const TARGET_KEYS: [&str; 2] = ["device_id", "orientation"];
const OUTPUT_KEYS: [&str; 2] = ["mode", "dither"];

/// Runs a tool. `None` when no tool has that name; otherwise the tool's
/// result, or the message to hand back as a tool error.
pub(super) fn call(dock: &Dock, name: &str, arguments: Value) -> Option<Result<Value, String>> {
    let run = match name {
        "dock_set_layout" => set_layout,
        "dock_set_image" => set_image,
        "dock_playlist" => playlist,
        "dock_deck" => deck,
        "dock_macropad" => macropad,
        "dock_status" => status,
        "dock_list_devices" => list_devices,
        "dock_ask" => ask,
        "dock_answer" => answer,
        "dock_withdraw" => withdraw,
        _ => return None,
    };
    Some(run(dock, arguments))
}

/// The reader and frame options a rendering tool was called with.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    device_id: Option<DeviceId>,
    orientation: Option<Orientation>,
}

impl Target {
    /// Refuses an orientation the reader is not registered with.
    fn check(&self, dock: &Dock) -> Result<(), String> {
        if let Some(asked) = self.orientation {
            let devices = dock.devices().map_err(text)?;
            let mounted = devices
                .resolve(self.device_id.as_ref())
                .map_err(text)?
                .orientation;
            if asked != mounted {
                return Err(format!(
                    "the reader is registered as {mounted}; orientation is changed on the host, not per call"
                ));
            }
        }
        Ok(())
    }
}

fn set_layout(dock: &Dock, mut arguments: Value) -> Result<Value, String> {
    let target: Target = take(&mut arguments, &TARGET_KEYS)?;
    let output: Output = take(&mut arguments, &OUTPUT_KEYS)?;
    let layout: Layout = parse(arguments)?;
    target.check(dock)?;
    let frame = dock
        .set_layout(target.device_id.as_ref(), layout, output)
        .map_err(text)?;
    serialized(&frame)
}

fn set_image(dock: &Dock, mut arguments: Value) -> Result<Value, String> {
    let target: Target = take(&mut arguments, &TARGET_KEYS)?;
    let request: ImageRequest = parse(arguments)?;
    target.check(dock)?;
    let frame = dock
        .set_image(target.device_id.as_ref(), &request)
        .map_err(text)?;
    serialized(&frame)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaylistArgs {
    device_id: Option<DeviceId>,
    action: Action,
    interval_seconds: Option<u64>,
    entries: Option<Vec<EntryRequest>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Get,
    Set,
    Advance,
}

fn playlist(dock: &Dock, arguments: Value) -> Result<Value, String> {
    let args: PlaylistArgs = parse(arguments)?;
    let device = args.device_id.as_ref();
    let playlist = match args.action {
        Action::Get => match dock.playlist(device).map_err(text)? {
            Some(playlist) => playlist,
            None => {
                let status = dock.status(device).map_err(text)?;
                return Ok(json!({
                    "device_id": status.device_id,
                    "index": 0,
                    "interval_seconds": 0,
                    "entries": [],
                    "frame": status.frame,
                }));
            }
        },
        Action::Set => {
            let (Some(interval_seconds), Some(entries)) = (args.interval_seconds, args.entries)
            else {
                return Err("set needs interval_seconds and entries".into());
            };
            let request = PlaylistRequest {
                interval_seconds,
                entries,
            };
            dock.set_playlist(device, &request).map_err(text)?
        }
        Action::Advance => dock.advance_playlist(device).map_err(text)?,
    };
    serialized(&playlist)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeckArgs {
    device_id: Option<DeviceId>,
    pages: Option<Vec<DeckPage>>,
}

fn deck(dock: &Dock, arguments: Value) -> Result<Value, String> {
    let args: DeckArgs = parse(arguments)?;
    let device = args.device_id.as_ref();
    let deck = match args.pages {
        None => dock.deck(device).map_err(text)?,
        Some(pages) if pages.is_empty() => {
            dock.clear_deck(device).map_err(text)?;
            None
        }
        Some(pages) => {
            let request = DeckRequest { pages };
            Some(dock.set_deck(device, request).map_err(text)?)
        }
    };
    match deck {
        Some(deck) => serialized(&deck),
        None => {
            let devices = dock.devices().map_err(text)?;
            let id = &devices.resolve(device).map_err(text)?.id;
            Ok(json!({ "device_id": id, "pages": [] }))
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MacropadArgs {
    device_id: Option<DeviceId>,
    keys: Option<Vec<ActionName>>,
    #[serde(default)]
    states: BTreeMap<ActionName, String>,
}

fn macropad(dock: &Dock, arguments: Value) -> Result<Value, String> {
    let args: MacropadArgs = parse(arguments)?;
    let state = |said: String| match said.as_str() {
        "" => Ok(None),
        said => KeyState::new(said).map(Some),
    };
    let change = MacropadChange {
        keys: args.keys,
        states: args
            .states
            .into_iter()
            .map(|(name, said)| Ok((name, state(said)?)))
            .collect::<Result<_, inkslate_core::Error>>()
            .map_err(text)?,
    };
    let device = args.device_id.as_ref();
    let macropad = if change == MacropadChange::default() {
        dock.macropad(device)
    } else {
        dock.change_macropad(device, &change)
    };
    serialized(&macropad.map_err(text)?)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatusArgs {
    device_id: Option<DeviceId>,
}

fn status(dock: &Dock, arguments: Value) -> Result<Value, String> {
    let args: StatusArgs = parse(arguments)?;
    let status = dock.status(args.device_id.as_ref()).map_err(text)?;
    let mut shown = serialized(&status)?;
    // An outcome is read by its id, with dock_answer: here the caller could
    // take another agent's for its own.
    if let Some(fields) = shown.as_object_mut() {
        fields.remove("approval");
        fields.insert("approval_pending".into(), status.approval_pending().into());
    }
    Ok(shown)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoArgs {}

fn list_devices(dock: &Dock, arguments: Value) -> Result<Value, String> {
    let NoArgs {} = parse(arguments)?;
    let devices = dock.devices().map_err(text)?;
    let listed: Vec<Value> = devices
        .iter()
        .map(|device| {
            json!({
                "device_id": device.id,
                "profile_id": device.profile_id,
                "panel_variant": device.panel_variant,
                "orientation": device.orientation,
                "is_primary": device.is_primary,
            })
        })
        .collect();
    Ok(json!({ "devices": listed }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AskArgs {
    device_id: Option<DeviceId>,
    asker: String,
    question: String,
    #[serde(default)]
    context: String,
    #[serde(default)]
    facts: Vec<Fact>,
    #[serde(default)]
    changes: Vec<String>,
    limit_seconds: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fact {
    name: String,
    value: String,
}

fn ask(dock: &Dock, arguments: Value) -> Result<Value, String> {
    let args: AskArgs = parse(arguments)?;
    let new = NewApproval {
        asker: args.asker,
        question: args.question,
        context: args.context,
        facts: args
            .facts
            .into_iter()
            .map(|fact| (fact.name, fact.value))
            .collect(),
        changes: args.changes,
        limit_secs: args.limit_seconds,
    };
    serialized(&dock.ask(args.device_id.as_ref(), new).map_err(text)?)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApprovalArgs {
    device_id: Option<DeviceId>,
    id: String,
}

fn answer(dock: &Dock, arguments: Value) -> Result<Value, String> {
    let args: ApprovalArgs = parse(arguments)?;
    match dock
        .approval(args.device_id.as_ref(), Some(&args.id))
        .map_err(text)?
    {
        Some(outcome) => serialized(&outcome),
        None => Err("no approval has been asked on this reader".into()),
    }
}

fn withdraw(dock: &Dock, arguments: Value) -> Result<Value, String> {
    let args: ApprovalArgs = parse(arguments)?;
    let outcome = dock
        .withdraw(args.device_id.as_ref(), Some(&args.id))
        .map_err(text)?;
    serialized(&outcome)
}

/// Splits the named fields out of a tool's arguments and parses them.
fn take<T: DeserializeOwned>(arguments: &mut Value, keys: &[&str]) -> Result<T, String> {
    let mut own = Map::new();
    if let Some(fields) = arguments.as_object_mut() {
        for &key in keys {
            if let Some(value) = fields.remove(key) {
                own.insert(key.to_owned(), value);
            }
        }
    }
    parse(Value::Object(own))
}

fn parse<T: DeserializeOwned>(arguments: Value) -> Result<T, String> {
    serde_json::from_value(arguments).map_err(|e| format!("invalid arguments: {e}"))
}

fn serialized(value: &impl serde::Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(text)
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}
