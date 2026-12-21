use std::io::Write;

use inkslate_core::{ActionSecret, Device, DeviceId, GrayLevels, NewDevice, PullToken};

use crate::Result;
use crate::cli::{ActionsCommand, AddArgs, DeviceCommand};
use crate::host::Host;

const TOKEN_HINT: &str =
    "Put this token in /plugins/inkslate/config.json on the reader. It is not shown again.";
const SECRET_HINT: &str =
    "Add it as the third line of /plugins/inkslate-dock/dock on the reader. It is not shown again.";

pub(crate) fn run(command: DeviceCommand, host: &Host, out: &mut impl Write) -> Result<()> {
    match command {
        DeviceCommand::Add(args) => add(args, host, out),
        DeviceCommand::List => list(host, out),
        DeviceCommand::SetPrimary { id } => set_primary(&id, host, out),
        DeviceCommand::Remove { id, new_primary } => remove(&id, new_primary.as_ref(), host, out),
        DeviceCommand::SetGrayLevels { id, levels, .. } => set_gray_levels(&id, levels, host, out),
        DeviceCommand::RotateToken { id } => rotate_token(&id, host, out),
        DeviceCommand::Actions(command) => actions(command, host, out),
    }
}

fn add(args: AddArgs, host: &Host, out: &mut impl Write) -> Result<()> {
    let mut devices = host.devices()?;
    let new = NewDevice {
        id: args.id,
        profile_id: args.profile,
        panel_variant: args.panel,
        orientation: args.orientation.into(),
        gray_levels: args.gray_levels,
    };
    let device = devices.add(new, &host.profiles)?.clone();
    host.save(&devices)?;

    let role = if device.is_primary {
        " It is the primary device."
    } else {
        ""
    };
    writeln!(
        out,
        "Registered {} ({}, panel {}, {}).{role}",
        device.id, device.profile_id, device.panel_variant, device.orientation,
    )?;
    print_token(&device.pull_token, out)
}

fn list(host: &Host, out: &mut impl Write) -> Result<()> {
    let devices = host.devices()?;
    if devices.is_empty() {
        writeln!(
            out,
            "No devices registered. Add one with: inkslate device add"
        )?;
        return Ok(());
    }
    let rows: Vec<[String; 6]> = devices.iter().map(row).collect();
    let header = [
        "ID",
        "PROFILE",
        "PANEL",
        "ORIENTATION",
        "PRIMARY",
        "ACTIONS",
    ]
    .map(str::to_owned);
    let widths: [usize; 6] = std::array::from_fn(|column| {
        rows.iter()
            .chain([&header])
            .map(|row| row[column].len())
            .max()
            .unwrap_or(0)
    });
    for row in [&header].into_iter().chain(&rows) {
        let line = row
            .iter()
            .zip(widths)
            .map(|(cell, width)| format!("{cell:<width$}"))
            .collect::<Vec<_>>()
            .join("  ");
        writeln!(out, "{}", line.trim_end())?;
    }
    Ok(())
}

fn row(device: &Device) -> [String; 6] {
    [
        device.id.to_string(),
        device.profile_id.clone(),
        device.panel_variant.clone(),
        device.orientation.to_string(),
        if device.is_primary { "yes" } else { "" }.to_owned(),
        if device.action_secret.is_some() {
            "on"
        } else {
            ""
        }
        .to_owned(),
    ]
}

fn set_primary(id: &DeviceId, host: &Host, out: &mut impl Write) -> Result<()> {
    let mut devices = host.devices()?;
    devices.set_primary(id)?;
    host.save(&devices)?;
    writeln!(out, "{id} is now the primary device.")?;
    Ok(())
}

fn remove(
    id: &DeviceId,
    new_primary: Option<&DeviceId>,
    host: &Host,
    out: &mut impl Write,
) -> Result<()> {
    let mut devices = host.devices()?;
    if let Some(new_primary) = new_primary {
        devices.set_primary(new_primary)?;
    }
    devices.remove(id)?;
    host.save(&devices)?;
    host.data.remove_frame_slot(id)?;

    writeln!(out, "Removed {id}.")?;
    if let Some(new_primary) = new_primary {
        writeln!(out, "{new_primary} is now the primary device.")?;
    }
    Ok(())
}

fn set_gray_levels(
    id: &DeviceId,
    levels: Option<GrayLevels>,
    host: &Host,
    out: &mut impl Write,
) -> Result<()> {
    let mut devices = host.devices()?;
    devices.set_gray_levels(id, levels)?;
    host.save(&devices)?;
    let [black, dark, light, white] = devices.get(id)?.dither_levels();
    let origin = if levels.is_some() {
        "measured"
    } else {
        "reference table"
    };
    writeln!(
        out,
        "{id} now dithers images for grays {black}/{dark}/{light}/{white} ({origin})."
    )?;
    writeln!(out, "Render again to apply it to the stored frame.")?;
    Ok(())
}

fn rotate_token(id: &DeviceId, host: &Host, out: &mut impl Write) -> Result<()> {
    let mut devices = host.devices()?;
    let token = devices.rotate_token(id)?.clone();
    host.save(&devices)?;
    writeln!(
        out,
        "Replaced the pull token for {id}. The old one no longer works."
    )?;
    print_token(&token, out)
}

fn actions(command: ActionsCommand, host: &Host, out: &mut impl Write) -> Result<()> {
    let mut devices = host.devices()?;
    match command {
        ActionsCommand::Enable { id } => {
            let secret = devices.enable_actions(&id)?.clone();
            host.save(&devices)?;
            writeln!(out, "Actions are on for {id}.")?;
            print_secret(&secret, out)
        }
        ActionsCommand::Rotate { id } => {
            let secret = devices.rotate_action_secret(&id)?.clone();
            host.save(&devices)?;
            writeln!(
                out,
                "Replaced the action secret for {id}. Its buttons stay off until the reader has the new one."
            )?;
            print_secret(&secret, out)
        }
        ActionsCommand::Disable { id } => {
            devices.disable_actions(&id)?;
            host.save(&devices)?;
            writeln!(out, "Actions are off for {id}.")?;
            Ok(())
        }
    }
}

fn print_secret(secret: &ActionSecret, out: &mut impl Write) -> Result<()> {
    writeln!(out, "Action secret: {}", secret.expose())?;
    writeln!(out, "{SECRET_HINT}")?;
    Ok(())
}

fn print_token(token: &PullToken, out: &mut impl Write) -> Result<()> {
    writeln!(out, "Pull token: {}", token.expose())?;
    writeln!(out, "{TOKEN_HINT}")?;
    Ok(())
}
