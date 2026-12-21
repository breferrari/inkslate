use inkslate_core::{DeviceId, NewApproval, Orientation};
use inkslate_render::{Layout, Output};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::{Dock, EntryRequest, ImageRequest, PlaylistRequest};

/// The fields every rendering tool takes besides its content.
const TARGET_KEYS: [&str; 2] = ["device_id", "orientation"];
const OUTPUT_KEYS: [&str; 2] = ["mode", "dither"];

/// The tool definitions, in the order `tools/list` returns them.
pub(super) fn list() -> Value {
    let device_id =
        json!({ "type": "string", "description": "A registered reader. Defaults to the primary." });
    let approval_id = json!({ "type": "string", "description": "The id dock_ask returned." });
    let orientation =
        json!({ "type": "string", "enum": ["portrait", "landscape-cw", "landscape-ccw"] });
    let mode = json!({ "type": "string", "enum": ["gray4", "mono1"], "default": "gray4", "description": "mono1 is ink and paper only, for text-heavy layouts." });
    let dither = json!({ "type": "string", "enum": ["ordered", "floyd_steinberg"], "default": "ordered", "description": "How image areas are dithered." });
    let presentation = json!({ "type": "string", "enum": ["gallery", "framed", "captioned"], "default": "gallery" });
    let media_type =
        json!({ "type": "string", "enum": ["image/png", "image/jpeg", "image/bmp", "image/webp"] });

    json!([
        {
            "name": "dock_set_layout",
            "title": "Set a layout",
            "description": "Render a layout for a reader. It appears after the reader's next sleep \
                and replaces the reader's playlist, if any. \
                Payloads: command {up_next?: {title, detail}, feeds: [{name, detail, badge}] (max 3)}; \
                focus {session, target, progress?, sessions?: {done, total}, next?, \
                starts?, ends? (each HH:MM, 24-hour)}; \
                agent_feed {items: [{sender, timestamp, summary}] (max 3)}; \
                media {title, artist?, album?, source?, artwork_path? | artwork_base64?}.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": device_id,
                    "layout": { "type": "string", "enum": ["command", "focus", "agent_feed", "media"] },
                    "orientation": orientation,
                    "mode": mode,
                    "dither": dither,
                    "payload": { "type": "object" }
                },
                "required": ["layout", "payload"]
            }
        },
        {
            "name": "dock_set_image",
            "title": "Set an image",
            "description": "Show an image on a reader after its next sleep. It replaces the \
                reader's playlist, if any. Give exactly one of \
                file_path (inside the host media directory) or image_base64 with media_type. \
                At most 10 MB.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": device_id,
                    "file_path": { "type": "string", "description": "Path inside the host media directory" },
                    "image_base64": { "type": "string", "description": "Inline image bytes" },
                    "media_type": media_type,
                    "orientation": orientation,
                    "mode": mode,
                    "dither": dither,
                    "fit": { "type": "string", "enum": ["contain", "cover"], "default": "cover" },
                    "presentation": presentation,
                    "title": { "type": "string" },
                    "caption": { "type": "string" },
                    "show_stamp": { "type": "boolean", "default": false }
                }
            }
        },
        {
            "name": "dock_playlist",
            "title": "Manage a playlist",
            "description": "Get, replace, or advance a reader's playlist. set needs interval_seconds \
                (at least 60) and 1 to 32 entries. Each entry is a layout entry {layout, payload} or \
                an image entry {layout: \"image\", file_path | image_base64 + media_type, ...}.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": device_id,
                    "action": { "type": "string", "enum": ["get", "set", "advance"] },
                    "interval_seconds": { "type": "integer", "minimum": 60 },
                    "entries": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "layout": { "type": "string", "enum": ["command", "focus", "agent_feed", "media", "image"] },
                                "payload": { "type": "object" },
                                "file_path": { "type": "string" },
                                "image_base64": { "type": "string" },
                                "media_type": media_type,
                                "fit": { "type": "string", "enum": ["contain", "cover"] },
                                "presentation": { "type": "string", "enum": ["gallery", "framed", "captioned"] },
                                "title": { "type": "string" },
                                "caption": { "type": "string" },
                                "show_stamp": { "type": "boolean" }
                            },
                            "required": ["layout"]
                        }
                    }
                },
                "required": ["action"]
            }
        },
        {
            "name": "dock_status",
            "title": "Reader status",
            "description": "What a reader will show after its next sleep, its playlist position, \
                when it last pulled a frame, and whether an approval is waiting on it.",
            "inputSchema": {
                "type": "object",
                "properties": { "device_id": device_id }
            }
        },
        {
            "name": "dock_list_devices",
            "title": "List readers",
            "description": "The registered readers. Read-only.",
            "inputSchema": { "type": "object", "additionalProperties": false }
        },
        {
            "name": "dock_ask",
            "title": "Ask for an approval",
            "description": "Ask the reader's owner to approve or reject something. The request \
                takes the reader's screen until it is answered, withdrawn, or past its time limit. \
                The reader is not told one is waiting: the owner sees it when they next look, so \
                read the outcome with dock_answer and the id this returns, and be ready for expired. One approval can be \
                pending per reader. The reader's actions must be turned on by its operator.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": device_id,
                    "asker": { "type": "string", "description": "Who asks. At most 24 characters." },
                    "question": { "type": "string", "description": "What is asked. At most 80 characters." },
                    "context": { "type": "string", "description": "One line of context. At most 96 characters." },
                    "facts": {
                        "type": "array",
                        "maxItems": 3,
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": { "type": "string", "description": "At most 16 characters." },
                                "value": { "type": "string", "description": "At most 32 characters." }
                            },
                            "required": ["name", "value"]
                        }
                    },
                    "changes": {
                        "type": "array",
                        "maxItems": 3,
                        "items": { "type": "string", "description": "One line of change. At most 48 characters." }
                    },
                    "limit_seconds": { "type": "integer", "minimum": 1, "maximum": 86400, "default": 900 }
                },
                "required": ["asker", "question"]
            }
        },
        {
            "name": "dock_answer",
            "title": "Read an approval's outcome",
            "description": "Where the approval you asked for stands: pending, approved, \
                rejected, withdrawn, or expired, and since when. A reader keeps only the last \
                approval asked on it, so an earlier id is refused. Read-only.",
            "inputSchema": {
                "type": "object",
                "properties": { "device_id": device_id, "id": approval_id },
                "required": ["id"]
            }
        },
        {
            "name": "dock_withdraw",
            "title": "Withdraw an approval",
            "description": "Take back the approval you asked for, while it is pending. The reader \
                shows what it showed before.",
            "inputSchema": {
                "type": "object",
                "properties": { "device_id": device_id, "id": approval_id },
                "required": ["id"]
            }
        }
    ])
}

/// Runs a tool. `None` when no tool has that name; otherwise the tool's
/// result, or the message to hand back as a tool error.
pub(super) fn call(dock: &Dock, name: &str, arguments: Value) -> Option<Result<Value, String>> {
    let run = match name {
        "dock_set_layout" => set_layout,
        "dock_set_image" => set_image,
        "dock_playlist" => playlist,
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
            let mounted = dock
                .status(self.device_id.as_ref())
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
