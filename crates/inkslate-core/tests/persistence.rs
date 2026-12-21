//! The devices file, through the public API only.

use std::fs;

use inkslate_core::{
    DataDir, DeviceId, DeviceRegistry, Error, NewDevice, Orientation, ProfileRegistry,
};
use serde_json::Value;

fn id(text: &str) -> DeviceId {
    DeviceId::new(text).unwrap()
}

fn two_devices(profiles: &ProfileRegistry) -> DeviceRegistry {
    let mut registry = DeviceRegistry::default();
    let mut desk = NewDevice::new(id("desk"), "xteink-x4-pro");
    desk.panel_variant = Some("uc8279".into());
    desk.gray_levels = Some([0, 50, 130, 255]);
    registry.add(desk, profiles).unwrap();

    let mut shelf = NewDevice::new(id("shelf"), "eego-a4");
    shelf.orientation = Orientation::LandscapeCw;
    registry.add(shelf, profiles).unwrap();
    registry
}

fn saved_json(edit: impl Fn(&mut Value)) -> (tempfile::TempDir, DataDir) {
    let temp = tempfile::tempdir().unwrap();
    let data = DataDir::at(temp.path());
    let path = data.devices_file();
    two_devices(&ProfileRegistry::builtin().unwrap())
        .save(&path)
        .unwrap();

    let mut json: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut json);
    fs::write(&path, json.to_string()).unwrap();
    (temp, data)
}

fn load_edited(edit: impl Fn(&mut Value)) -> Result<DeviceRegistry, Error> {
    let (_temp, data) = saved_json(edit);
    DeviceRegistry::load(&data.devices_file(), &ProfileRegistry::builtin().unwrap())
}

#[test]
fn missing_file_is_empty() {
    let temp = tempfile::tempdir().unwrap();
    let path = DataDir::at(temp.path()).devices_file();
    let registry = DeviceRegistry::load(&path, &ProfileRegistry::builtin().unwrap());
    assert!(registry.unwrap().is_empty());
}

#[test]
fn save_then_load() {
    let temp = tempfile::tempdir().unwrap();
    let path = DataDir::at(temp.path()).devices_file();
    let profiles = ProfileRegistry::builtin().unwrap();
    let saved = two_devices(&profiles);
    saved.save(&path).unwrap();

    let loaded = DeviceRegistry::load(&path, &profiles).unwrap();
    assert_eq!(loaded.len(), 2);
    for (before, after) in saved.iter().zip(loaded.iter()) {
        assert_eq!(before.id, after.id);
        assert_eq!(before.profile_id, after.profile_id);
        assert_eq!(before.panel_variant, after.panel_variant);
        assert_eq!(before.gray_levels, after.gray_levels);
        assert_eq!(before.orientation, after.orientation);
        assert_eq!(before.is_primary, after.is_primary);
        assert!(before.pull_token.matches(after.pull_token.expose()));
    }
}

#[test]
fn documented_field_names() {
    let (_temp, data) = saved_json(|_| {});
    let text = fs::read_to_string(data.devices_file()).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();

    assert_eq!(json["version"], 1);
    let desk = &json["devices"][0];
    assert_eq!(desk["device_id"], "desk");
    assert_eq!(desk["profile_id"], "xteink-x4-pro");
    assert_eq!(desk["panel_variant"], "uc8279");
    assert_eq!(desk["orientation"], "portrait");
    assert_eq!(desk["is_primary"], true);
    assert_eq!(desk["gray_levels"], serde_json::json!([0, 50, 130, 255]));

    let shelf = &json["devices"][1];
    assert_eq!(shelf["orientation"], "landscape-cw");
    assert!(shelf.get("gray_levels").is_none());
}

#[test]
fn two_primaries_rejected() {
    let result = load_edited(|json| json["devices"][1]["is_primary"] = true.into());
    assert!(matches!(result, Err(Error::InvalidDevice { .. })));
}

#[test]
fn no_primary_rejected() {
    let result = load_edited(|json| json["devices"][0]["is_primary"] = false.into());
    assert!(matches!(result, Err(Error::InvalidDevice { .. })));
}

#[test]
fn shared_token_rejected() {
    let result = load_edited(|json| {
        json["devices"][1]["pull_token"] = json["devices"][0]["pull_token"].clone();
    });
    assert!(matches!(result, Err(Error::InvalidDevice { .. })));
}

#[test]
fn duplicate_id_rejected() {
    let result = load_edited(|json| json["devices"][1]["device_id"] = "desk".into());
    assert!(matches!(result, Err(Error::DuplicateDevice(_))));
}

#[test]
fn unknown_profile_rejected() {
    let result = load_edited(|json| json["devices"][1]["profile_id"] = "kindle".into());
    assert!(matches!(result, Err(Error::UnknownProfile(_))));
}

#[test]
fn weak_token_rejected() {
    let result = load_edited(|json| json["devices"][0]["pull_token"] = "replace-me".into());
    assert!(matches!(result, Err(Error::Parse { .. })));
}

#[test]
fn unsafe_id_rejected() {
    let result = load_edited(|json| json["devices"][0]["device_id"] = "../escape".into());
    assert!(matches!(result, Err(Error::Parse { .. })));
}

#[test]
fn newer_version_rejected() {
    let result = load_edited(|json| json["version"] = 2.into());
    assert!(matches!(result, Err(Error::UnsupportedVersion(2))));
}
