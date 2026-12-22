use inkslate_core::{ActionName, Approval, DEFAULT_LIMIT_SECS, KeyState, MAX_LIMIT_SECS};
use inkslate_render::{MAX_FEEDS, MAX_ITEMS, MAX_MEDIA_KEYS};
use serde_json::{Value, json};

use crate::dock::MEDIA_TYPES;
use crate::{
    MAX_DECK_PAGES, MAX_ENTRIES, MAX_IMAGE_BYTES, MAX_KEYS, MIN_INTERVAL_SECONDS, PageName,
};

const FITS: [&str; 2] = ["contain", "cover"];
const PRESENTATIONS: [&str; 3] = ["gallery", "framed", "captioned"];

/// The tool definitions, in the order `tools/list` returns them.
pub(super) fn list() -> Value {
    let device_id =
        json!({ "type": "string", "description": "A registered reader. Defaults to the primary." });
    let approval_id = json!({ "type": "string", "description": "The id dock_ask returned." });
    let orientation =
        json!({ "type": "string", "enum": ["portrait", "landscape-cw", "landscape-ccw"] });
    let mode = json!({ "type": "string", "enum": ["gray4", "mono1"], "default": "gray4", "description": "mono1 is ink and paper only, for text-heavy layouts." });
    let dither = json!({ "type": "string", "enum": ["ordered", "floyd_steinberg"], "default": "ordered", "description": "How image areas are dithered." });
    let presentation = json!({ "type": "string", "enum": PRESENTATIONS, "default": "gallery" });
    let media_type = json!({ "type": "string", "enum": MEDIA_TYPES });

    json!([
        {
            "name": "dock_set_layout",
            "title": "Set a layout",
            "description": format!("Render a layout for a reader. It appears after the reader's next sleep \
                and replaces the reader's playlist, if any. \
                Payloads: command {{up_next?: {{title, detail}}, feeds: [{{name, detail, badge}}] (max {MAX_FEEDS})}}; \
                focus {{session, target, progress?, sessions?: {{done, total}}, next?, \
                starts?, ends? (each HH:MM, 24-hour)}}; \
                agent_feed {{items: [{{sender, timestamp, summary}}] (max {MAX_ITEMS})}}; \
                media {{title, artist?, album?, source?, artwork_path? | artwork_base64?, is_playing?, \
                keys?: [names of 1 to {MAX_MEDIA_KEYS} actions the operator added, as buttons in the reader's app; \
                dock_macropad lists the names]}}."),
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
            "description": format!("Show an image on a reader after its next sleep. It replaces the \
                reader's playlist, if any. Give exactly one of \
                file_path (inside the host media directory) or image_base64 with media_type. \
                At most {} MB.", MAX_IMAGE_BYTES / (1024 * 1024)),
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
                    "fit": { "type": "string", "enum": FITS, "default": "cover" },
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
            "description": format!("Get, replace, or advance a reader's playlist. set needs interval_seconds \
                (at least {MIN_INTERVAL_SECONDS}) and 1 to {MAX_ENTRIES} entries. Each entry is a layout entry {{layout, payload}} or \
                an image entry {{layout: \"image\", file_path | image_base64 + media_type, ...}}."),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": device_id,
                    "action": { "type": "string", "enum": ["get", "set", "advance"] },
                    "interval_seconds": { "type": "integer", "minimum": MIN_INTERVAL_SECONDS },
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
                                "fit": { "type": "string", "enum": FITS },
                                "presentation": { "type": "string", "enum": PRESENTATIONS },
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
            "name": "dock_deck",
            "title": "Manage a deck",
            "description": format!("Read, replace, or clear the pages that follow a reader's own \
                screen in its dock app, where the owner flips through them with no network. Give \
                1 to {MAX_DECK_PAGES} pages to replace the whole deck, an empty list to clear it, \
                and no pages to read it. Each page is {{name?, layout, payload}}, with a payload as \
                in dock_set_layout. The reader's screen and sleep frame stay as they are, and it \
                takes the pages the next time it asks the host."),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": device_id,
                    "pages": {
                        "type": "array",
                        "maxItems": MAX_DECK_PAGES,
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": { "type": "string", "description": at_most("Drawn in capitals. The layout's name when not given.", PageName::MAX_CHARS) },
                                "layout": { "type": "string", "enum": ["command", "focus", "agent_feed", "media"] },
                                "payload": { "type": "object" }
                            },
                            "required": ["layout", "payload"]
                        }
                    }
                }
            }
        },
        {
            "name": "dock_macropad",
            "title": "Manage a macropad",
            "description": format!("Read, replace, or clear the keys on a reader, and set what \
                actions say. A key is one of the actions the operator added on the host. This \
                tool cannot add or change an action, and says only whether a press of it runs \
                something. Give 1 to {MAX_KEYS} keys to replace them all, an empty list to clear \
                them, and no keys to leave them. Keys take the place of the layout in the \
                reader's app the next time it asks the host. Its sleep frame stays. Setting a \
                layout, an image, or a playlist removes them. The answer has the reader's keys, \
                and every action with its label, taps, state, and last press."),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": device_id,
                    "keys": {
                        "type": "array",
                        "maxItems": MAX_KEYS,
                        "uniqueItems": true,
                        "items": { "type": "string", "description": at_most("The name of an action.", ActionName::MAX_CHARS) }
                    },
                    "states": {
                        "type": "object",
                        "description": "States by the names of their actions, for every reader. An \
                            empty string is none. A key that says ON is solid. RUNNING, FAILED, and \
                            UNKNOWN are set by the host only, and no state can be set while its \
                            action runs.",
                        "additionalProperties": { "type": "string", "description": at_most("Letters or digits.", KeyState::MAX_CHARS) }
                    }
                }
            }
        },
        {
            "name": "dock_status",
            "title": "Reader status",
            "description": "What a reader will show after its next sleep, its playlist position, \
                when it last pulled a frame, how many pages its deck has, and whether an approval is waiting on it.",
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
                    "asker": { "type": "string", "description": at_most("Who asks.", Approval::MAX_ASKER) },
                    "question": { "type": "string", "description": at_most("What is asked.", Approval::MAX_QUESTION) },
                    "context": { "type": "string", "description": at_most("One line of context.", Approval::MAX_CONTEXT) },
                    "facts": {
                        "type": "array",
                        "maxItems": Approval::MAX_ROWS,
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": { "type": "string", "description": at_most("", Approval::MAX_FACT_NAME) },
                                "value": { "type": "string", "description": at_most("", Approval::MAX_FACT_VALUE) }
                            },
                            "required": ["name", "value"]
                        }
                    },
                    "changes": {
                        "type": "array",
                        "maxItems": Approval::MAX_ROWS,
                        "items": { "type": "string", "description": at_most("One line of change.", Approval::MAX_CHANGE) }
                    },
                    "limit_seconds": { "type": "integer", "minimum": 1, "maximum": MAX_LIMIT_SECS, "default": DEFAULT_LIMIT_SECS }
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

/// A field's description, ending in its limit.
fn at_most(what: &str, characters: usize) -> String {
    format!("{what} At most {characters} characters.")
        .trim_start()
        .to_owned()
}
