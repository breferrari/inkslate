use inkslate_core::{DeviceId, Orientation};
use inkslate_render::Layout;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::{Dock, EntryRequest, ImageRequest, PlaylistRequest};

const GRAY4: &str = "gray4";

/// The fields every rendering tool takes besides its content.
const TARGET_KEYS: [&str; 3] = ["device_id", "orientation", "mode"];

/// The tool definitions, in the order `tools/list` returns them.
pub(super) fn list() -> Value {
    let device_id =
        json!({ "type": "string", "description": "A registered reader. Defaults to the primary." });
    let orientation =
        json!({ "type": "string", "enum": ["portrait", "landscape-cw", "landscape-ccw"] });
    let mode = json!({ "type": "string", "enum": ["gray4", "mono1"], "default": "gray4" });
    let presentation = json!({ "type": "string", "enum": ["gallery", "framed", "captioned"], "default": "gallery" });
    let media_type =
        json!({ "type": "string", "enum": ["image/png", "image/jpeg", "image/bmp", "image/webp"] });

    json!([
        {
            "name": "dock_set_layout",
            "title": "Set a layout",
            "description": "Render a layout for a reader. It appears after the reader's next sleep. \
                Payloads: command {up_next?: {title, detail}, feeds: [{name, detail, badge}] (max 3)}; \
                focus {session, target, progress?, sessions?: {done, total}, next?}; \
                agent_feed {items: [{sender, timestamp, summary}] (max 3)}; \
                media {title, artist?, album?, source?, artwork_path? | artwork_base64?}.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": device_id,
                    "layout": { "type": "string", "enum": ["command", "focus", "agent_feed", "media"] },
                    "orientation": orientation,
                    "mode": mode,
                    "payload": { "type": "object" }
                },
                "required": ["layout", "payload"]
            }
        },
        {
            "name": "dock_set_image",
            "title": "Set an image",
            "description": "Show an image on a reader after its next sleep. Give exactly one of \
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
                and when it last pulled a frame.",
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
    mode: Option<String>,
}

impl Target {
    /// Splits the target fields out of a tool's arguments.
    fn take(arguments: &mut Value) -> Result<Self, String> {
        let mut own = Map::new();
        if let Some(fields) = arguments.as_object_mut() {
            for key in TARGET_KEYS {
                if let Some(value) = fields.remove(key) {
                    own.insert(key.to_owned(), value);
                }
            }
        }
        parse(Value::Object(own))
    }

    /// Refuses frame options the host cannot honour for this reader.
    fn check(&self, dock: &Dock) -> Result<(), String> {
        if self.mode.as_deref().is_some_and(|mode| mode != GRAY4) {
            return Err(format!("only mode {GRAY4} is supported"));
        }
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
    let target = Target::take(&mut arguments)?;
    let layout: Layout = parse(arguments)?;
    target.check(dock)?;
    let frame = dock
        .set_layout(target.device_id.as_ref(), layout)
        .map_err(text)?;
    serialized(&frame)
}

fn set_image(dock: &Dock, mut arguments: Value) -> Result<Value, String> {
    let target = Target::take(&mut arguments)?;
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
    serialized(&dock.status(args.device_id.as_ref()).map_err(text)?)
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

fn parse<T: DeserializeOwned>(arguments: Value) -> Result<T, String> {
    serde_json::from_value(arguments).map_err(|e| format!("invalid arguments: {e}"))
}

fn serialized(value: &impl serde::Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(text)
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}
