//! `cargo xtask vsd`: the plugin, scene and installer for VSD Craft, in `dist/vsd/`.
//!
//! VSD Craft takes the Elgato bundle with a smaller manifest. Its scene holds only `slot` actions;
//! `slots.json` says what each page puts in them, and `crates/sc-streamdeck/src/vsd.rs` plays it.

use std::path::Path;

use anyhow::{Context as _, Result};
use serde_json::{json, Map, Value};

use crate::catalog::Catalog;
use crate::decks::{self, Deck};
use crate::manifest::{self, PLUGIN_NAME, PLUGIN_UUID};
use crate::{package, presets, profiles};

const DECK: &str = "n4-pro";
/// What VSD Craft calls the N4 Pro, as a device name and as a scene's `DeviceUUID`.
const DEVICE: &str = "VSDN4Pro";
const SLOT: &str = "slot";
/// Parts of the bundle VSD Craft has no use for.
const ELGATO_ONLY: [&str; 3] = ["profiles", "layouts", "manifest.json"];

pub fn run(skip_build: bool) -> Result<()> {
    let root = crate::root();
    let bundle = crate::plugin_dir();
    package::stage(skip_build)?;

    let out = root.join("dist").join("vsd");
    if out.is_dir() {
        std::fs::remove_dir_all(&out).with_context(|| format!("clearing {}", out.display()))?;
    }
    let plugin = out.join(format!("{PLUGIN_UUID}.sdPlugin"));
    copy(&bundle, &plugin, &ELGATO_ONLY)?;
    for notice in ["LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.txt"] {
        std::fs::copy(root.join(notice), plugin.join(notice))
            .with_context(|| format!("copying {notice}"))?;
    }

    let deck = deck(&root)?;
    let elgato = std::fs::read_to_string(bundle.join("manifest.json"))?;
    write(
        &plugin.join("manifest.json"),
        &manifest(&serde_json::from_str(&elgato)?)?,
    )?;
    write(&plugin.join("slots.json"), &slots(&root, &deck)?)?;

    let scene = out.join(format!("{}.sdProfile", id(&["scene"])));
    let page = id(&["scene", "page"]);
    write(&scene.join("manifest.json"), &scene_manifest(&deck, &page))?;
    write(
        &scene
            .join("profiles")
            .join(format!("{page}.sdProfile"))
            .join("manifest.json"),
        &scene_page(&deck),
    )?;
    for file in [
        "vsd/setup.ps1",
        "vsd/Install.cmd",
        "vsd/Uninstall.cmd",
        "README.md",
        "LICENSE",
        "NOTICE",
    ] {
        let file = root.join(file);
        let name = file.file_name().context("a file name")?;
        std::fs::copy(&file, out.join(name))
            .with_context(|| format!("copying {}", file.display()))?;
    }
    println!("wrote {}", out.display());
    Ok(())
}

pub fn deck(root: &Path) -> Result<Deck> {
    decks::load(root)?
        .into_iter()
        .find(|deck| deck.device.id == DECK)
        .with_context(|| format!("profiles.toml has no `{DECK}`"))
}

/// The Elgato manifest in VSD Craft's terms, with the slot action added.
pub fn manifest(elgato: &Value) -> Result<Value> {
    let mut manifest = elgato.clone();
    let root = manifest.as_object_mut().context("a manifest object")?;
    root.insert("SDKVersion".to_owned(), json!(1));
    root.insert("Software".to_owned(), json!({ "MinimumVersion": "2.9" }));
    root.remove("Profiles");
    for key in ["Icon", "CategoryIcon"] {
        with_extension(&mut root[key]);
    }
    let code = root["CodePathWin"].clone();
    root.insert("CodePath".to_owned(), code);

    let actions = root["Actions"].as_array_mut().context("an Actions list")?;
    for action in actions.iter_mut() {
        let action = action.as_object_mut().context("an action object")?;
        for key in [
            "Encoder",
            "Description",
            "SettingsSchema",
            "DisableAutomaticStates",
        ] {
            action.remove(key);
        }
        with_extension(&mut action["Icon"]);
        for state in action["States"].as_array_mut().into_iter().flatten() {
            with_extension(&mut state["Image"]);
        }
        let knob = action["Controllers"][0] == "Encoder";
        action["Controllers"] = json!([if knob { "Knob" } else { "Keypad" }]);
    }
    actions.insert(
        0,
        json!({
            "UUID": manifest::action_uuid(SLOT),
            "Name": "Auto Page Slot",
            "Tooltip": "Shows what the current page puts on this key or knob. The SC Dock scene is made of these.",
            "Icon": "imgs/actions/page-nav.png",
            "Controllers": ["Keypad", "Knob"],
            "SupportedInMultiActions": false,
            "States": [{ "Image": "imgs/key/page-nav-0.png", "ShowTitle": false }],
        }),
    );
    Ok(manifest)
}

fn with_extension(path: &mut Value) {
    if let Some(bare) = path.as_str() {
        *path = json!(format!("{bare}.png"));
    }
}

/// `slots.json`: the deck's pages, by device name.
pub fn slots(root: &Path, deck: &Deck) -> Result<Value> {
    let catalog = Catalog::load(root)?;
    let presets = presets::load(root, &catalog)?;
    let pages = profiles::surfaces(deck, &catalog, &presets)?;
    let mut devices = Map::new();
    devices.insert(
        DEVICE.to_owned(),
        json!({
            "device_type": deck.device.device_type,
            "rows": deck.device.rows,
            "pages": pages,
        }),
    );
    Ok(Value::Object(devices))
}

fn scene_manifest(deck: &Deck, page: &str) -> Value {
    json!({
        "Actions": {},
        "DeviceModel": deck.device.model,
        // The installer fills in the attached deck's serial number.
        "DeviceSerialNumber": "",
        "DeviceUUID": DEVICE,
        "Name": PLUGIN_NAME,
        "Pages": {
            "Current": format!("{page}.sdProfile"),
            "Pages": [format!("{page}.sdProfile")],
        },
        "Version": "1.0",
    })
}

/// A slot on every key and knob. VSD Craft counts rows from the bottom, with the knobs on row 0.
pub fn scene_page(deck: &Deck) -> Value {
    let device = &deck.device;
    let knobs = (0..device.encoders).map(|column| (column, 0, "Knob"));
    let keys = (1..=device.rows)
        .flat_map(|row| (0..device.columns).map(move |column| (column, row, "Keypad")));
    let mut actions = Map::new();
    for (column, row, controller) in knobs.chain(keys) {
        let at = format!("{column},{row}");
        let action = json!({
            "ActionID": id(&["scene", "slot", &at]),
            "Controller": controller,
            "Name": "Auto Page Slot",
            "Settings": {},
            "State": 0,
            "States": [{ "Image": "" }],
            "UUID": manifest::action_uuid(SLOT),
        });
        actions.insert(at, action);
    }
    json!({
        "Actions": actions,
        "DeviceModel": device.model,
        "DeviceSerialNumber": "",
        "DeviceUUID": DEVICE,
        "Name": "",
        "Version": "1.0",
    })
}

fn id(parts: &[&str]) -> String {
    profiles::derived_uuid(parts).to_uppercase()
}

fn write(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating {}", parent.display()))?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(value)?)
        .with_context(|| format!("writing {}", path.display()))
}

fn copy(from: &Path, to: &Path, skip: &[&str]) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    for entry in std::fs::read_dir(from).with_context(|| format!("reading {}", from.display()))? {
        let entry = entry?;
        let name = entry.file_name();
        if skip.iter().any(|skipped| name == *skipped) {
            continue;
        }
        let target = to.join(&name);
        if entry.path().is_dir() {
            copy(&entry.path(), &target, &[])?;
        } else {
            std::fs::copy(entry.path(), &target)
                .with_context(|| format!("copying {}", entry.path().display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_fills_all_ten_keys_and_four_knobs() {
        let root = crate::root();
        let deck = deck(&root).expect("the deck");
        let layouts: sc_streamdeck::vsd::Layouts =
            serde_json::from_value(slots(&root, &deck).expect("slots"))
                .expect("the plugin's shape");
        let layout = &layouts[DEVICE];
        assert_eq!(layout.pages.len(), deck.pages.len());
        for (page, source) in layout.pages.iter().zip(&deck.pages) {
            assert_eq!(page.keys.len(), 10, "{}", source.name);
            assert_eq!(page.dials.len(), 4, "{}", source.name);
        }
    }

    #[test]
    fn the_scene_is_slots_the_manifest_declares() {
        let root = crate::root();
        let page = scene_page(&deck(&root).expect("the deck"));
        let actions = page["Actions"].as_object().expect("actions");
        assert_eq!(actions.len(), 14);
        assert_eq!(actions["3,0"]["Controller"], "Knob");
        assert_eq!(actions["4,2"]["Controller"], "Keypad");
        assert!(actions
            .values()
            .all(|action| action["UUID"] == sc_streamdeck::vsd::SLOT_ACTION));
    }

    #[test]
    fn the_manifest_drops_what_vsd_craft_does_not_know() {
        let catalog = Catalog::load(&crate::root()).expect("the input files parse");
        let elgato = serde_json::from_str(&manifest::build(&catalog, &[])).expect("JSON");
        let manifest = manifest(&elgato).expect("converts");
        let text = manifest.to_string();
        for word in ["Encoder\"", "SettingsSchema", "Profiles"] {
            assert!(!text.contains(word), "{word}");
        }
        assert_eq!(manifest["Icon"], "imgs/plugin.png");
        assert_eq!(
            manifest["Actions"][0]["UUID"],
            sc_streamdeck::vsd::SLOT_ACTION
        );
    }
}
