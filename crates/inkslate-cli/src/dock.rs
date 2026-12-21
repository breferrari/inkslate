use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

use inkslate_core::DataDir;
use inkslate_render::Layout;
use inkslate_server::{Dock, PullConfig, serve_frames};

use crate::cli::{ServeArgs, SetLayoutArgs};
use crate::{Error, Result};

const STDIN: &str = "-";
const SHORT_HASH: usize = 12;

pub(crate) fn set_layout(args: &SetLayoutArgs, out: &mut impl Write) -> Result<()> {
    let layout = read_layout(args.layout.name(), &args.payload)?;
    let dock = open()?;
    let meta = dock.set_layout(args.device.as_ref(), layout)?;
    writeln!(
        out,
        "Rendered {} for {}: {}x{}, hash {}.",
        meta.layout,
        meta.device_id,
        meta.width,
        meta.height,
        &meta.hash[..SHORT_HASH.min(meta.hash.len())],
    )?;
    writeln!(out, "The reader shows it after its next sleep.")?;
    Ok(())
}

pub(crate) fn serve(args: &ServeArgs, out: &mut impl Write) -> Result<()> {
    let dock = Arc::new(open()?);
    let config = PullConfig {
        port: args.port,
        requests_per_minute: args.rate_limit,
    };
    writeln!(
        out,
        "Serving frames on http://127.0.0.1:{}. Press Ctrl+C to stop.",
        config.port
    )?;
    out.flush()?;
    Ok(serve_frames(dock, config)?)
}

fn open() -> Result<Dock> {
    Ok(Dock::open(DataDir::from_env()?)?)
}

fn read_layout(name: &str, payload: &Path) -> Result<Layout> {
    let invalid = |reason: String| Error::Payload {
        path: payload.display().to_string(),
        reason,
    };
    let text = if payload.as_os_str() == STDIN {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).map(|_| text)
    } else {
        fs::read_to_string(payload)
    }
    .map_err(|e| invalid(e.to_string()))?;

    let payload: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| invalid(e.to_string()))?;
    serde_json::from_value(serde_json::json!({ "layout": name, "payload": payload }))
        .map_err(|e| invalid(e.to_string()))
}
