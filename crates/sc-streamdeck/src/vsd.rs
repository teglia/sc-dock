//! The VSD Craft adapter: lets the Stream Deck core run on a VSDinside deck.
//!
//! VSD Craft speaks Elgato's protocol with differences this module hides from the core:
//!
//! * A knob's controller is `Knob`, and rows count from the bottom, with the knobs on row 0.
//! * Every device reports type 0, so a deck is known by its name.
//! * `setFeedback` draws nothing; a knob's touch segment is painted with `setImage`.
//! * `switchToProfile` does nothing, so pages are kept here. The scene holds one `slot` action per
//!   key and knob, and each slot plays whatever the current page puts there. A page change reaches
//!   the core as the old keys disappearing and the new ones appearing.
//! * A deck that is unplugged and comes back gets no new `willAppear`, so its slots are kept and
//!   shown to the core again.
//!
//! The adapter runs only where the plugin folder has `slots.json`, which `cargo xtask vsd` writes.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use futures_util::{SinkExt, Stream, StreamExt};
use parking_lot::Mutex;
use sd_protocol::{DeckSink, DeckStream, Outbound, PluginArgs};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::mpsc::{unbounded_channel, Receiver, UnboundedReceiver};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::{Error as WsError, Message};

pub const SLOTS_FILE: &str = "slots.json";
pub const SLOT_ACTION: &str = concat!(plugin_uuid!(), ".slot");

/// Separates a slot's own context from the page it plays, in the contexts the core sees.
const PAGE_MARK: char = '~';
/// What devices without a layout report instead of VSD Craft's 0, which is Elgato's MK.2.
const UNKNOWN_DEVICE: u32 = u32::MAX;
const BLANK: &str = "data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxNDQiIGhlaWdodD0iMTQ0Ij48cmVjdCB3aWR0aD0iMTQ0IiBoZWlnaHQ9IjE0NCIvPjwvc3ZnPg==";

/// `slots.json`: a layout per device name.
pub type Layouts = BTreeMap<String, Layout>;

#[derive(Debug, Clone, Deserialize)]
pub struct Layout {
    /// The device type the core matches its profile on.
    pub device_type: u32,
    /// The key rows, not counting the knobs.
    pub rows: u32,
    pub pages: Vec<Page>,
}

/// What a page puts on each key (`"column,row"` from the top left) and knob (by column).
#[derive(Debug, Clone, Deserialize)]
pub struct Page {
    pub keys: HashMap<String, Placement>,
    pub dials: HashMap<String, Placement>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Placement {
    pub action: String,
    pub settings: Value,
}

#[derive(Debug)]
struct Slot {
    device: String,
    knob: bool,
    column: u32,
    row: u32,
    /// The manifest state whose image shows when the core clears its own.
    state: u64,
}

/// Frames one message turned into, by who they are for.
#[derive(Debug, Default, PartialEq)]
pub struct Frames {
    pub core: Vec<Value>,
    pub app: Vec<Value>,
}

#[derive(Debug)]
pub struct Dock {
    dir: PathBuf,
    layouts: Layouts,
    names: HashMap<String, String>,
    pages: HashMap<String, usize>,
    slots: BTreeMap<String, Slot>,
    /// Decks that were detached and have not come back.
    away: HashSet<String>,
}

impl Dock {
    /// `None` where the folder has no `slots.json`: an Elgato install.
    pub fn load(dir: &Path) -> anyhow::Result<Option<Self>> {
        let file = dir.join(SLOTS_FILE);
        if !file.is_file() {
            return Ok(None);
        }
        let layouts = serde_json::from_str(&std::fs::read_to_string(file)?)?;
        Ok(Some(Self::new(dir.to_owned(), layouts)))
    }

    #[must_use]
    pub fn new(dir: PathBuf, layouts: Layouts) -> Self {
        Self {
            dir,
            layouts,
            names: HashMap::new(),
            pages: HashMap::new(),
            slots: BTreeMap::new(),
            away: HashSet::new(),
        }
    }

    /// Learns the attached devices from `-info` and gives each the type the core expects.
    pub fn adopt(&mut self, args: &mut PluginArgs) {
        let Ok(mut info) = serde_json::from_str::<Value>(&args.info) else {
            return;
        };
        for device in info["devices"].as_array_mut().into_iter().flatten() {
            let id = text(&device["id"]).to_owned();
            self.name_device(&id, device);
        }
        args.info = info.to_string();
    }

    fn name_device(&mut self, id: &str, info: &mut Value) {
        let name = text(&info["name"]).to_owned();
        info["type"] = json!(self
            .layouts
            .get(&name)
            .map_or(UNKNOWN_DEVICE, |layout| layout.device_type));
        self.names.insert(id.to_owned(), name);
    }

    fn layout(&self, device: &str) -> Option<&Layout> {
        self.layouts.get(self.names.get(device)?)
    }

    fn page(&self, device: &str) -> usize {
        self.pages.get(device).copied().unwrap_or(0)
    }

    fn placement(&self, slot: &Slot, page: usize) -> Option<&Placement> {
        let page = self.layout(&slot.device)?.pages.get(page)?;
        if slot.knob {
            page.dials.get(&slot.column.to_string())
        } else {
            page.keys.get(&format!("{},{}", slot.column, slot.row))
        }
    }

    /// A message from VSD Craft.
    pub fn from_app(&mut self, mut event: Value) -> Frames {
        let device = text(&event["device"]).to_owned();
        match text(&event["event"]) {
            "deviceDidConnect" => {
                self.name_device(&device, &mut event["deviceInfo"]);
                let mut frames = core(event);
                if self.away.remove(&device) {
                    for context in self.contexts(&device) {
                        let Frames { core, app } = self.appear(&context);
                        frames.core.extend(core);
                        frames.app.extend(app);
                    }
                }
                return frames;
            }
            "deviceDidDisconnect" => {
                let mut frames = Frames::default();
                for context in self.contexts(&device) {
                    frames.core.extend(self.disappear(&context).core);
                }
                frames.core.push(event);
                self.away.insert(device);
                return frames;
            }
            _ => {}
        }
        self.elgato_payload(&device, &mut event["payload"]);
        if text(&event["action"]).eq_ignore_ascii_case(SLOT_ACTION) {
            self.slot_event(event)
        } else {
            core(event)
        }
    }

    fn elgato_payload(&self, device: &str, payload: &mut Value) {
        let knob = payload["controller"] == "Knob";
        if knob {
            payload["controller"] = json!("Encoder");
        }
        let (Some(row), Some(layout)) =
            (payload["coordinates"]["row"].as_u64(), self.layout(device))
        else {
            return;
        };
        if !knob && row > 0 {
            payload["coordinates"]["row"] = json!(u64::from(layout.rows).saturating_sub(row));
        }
    }

    fn slot_event(&mut self, mut event: Value) -> Frames {
        let context = text(&event["context"]).to_owned();
        match text(&event["event"]) {
            "willAppear" => {
                let payload = &event["payload"];
                let at = |axis: &str| {
                    let value = payload["coordinates"][axis].as_u64().unwrap_or(0);
                    u32::try_from(value).unwrap_or(0)
                };
                let slot = Slot {
                    device: text(&event["device"]).to_owned(),
                    knob: payload["controller"] == "Encoder",
                    column: at("column"),
                    row: at("row"),
                    state: 0,
                };
                // clone: the registry keeps the context
                self.slots.insert(context.clone(), slot);
                self.appear(&context)
            }
            "willDisappear" => {
                let gone = self.disappear(&context);
                self.slots.remove(&context);
                gone
            }
            "keyDown" | "keyUp" | "dialDown" | "dialUp" | "dialRotate" | "touchTap" => {
                let Some(slot) = self.slots.get(&context) else {
                    return Frames::default();
                };
                let page = self.page(&slot.device);
                let Some(placement) = self.placement(slot, page) else {
                    return Frames::default();
                };
                event["action"] = json!(placement.action);
                event["context"] = json!(played(&context, page));
                // clone: the layout keeps the settings
                event["payload"]["settings"] = placement.settings.clone();
                core(event)
            }
            // A slot has no settings or title of its own; its inspector shows the shared settings.
            "propertyInspectorDidAppear" | "propertyInspectorDidDisappear" | "sendToPlugin" => {
                core(event)
            }
            _ => Frames::default(),
        }
    }

    fn appear(&self, context: &str) -> Frames {
        self.presence("willAppear", context).map_or_else(
            || Frames {
                core: Vec::new(),
                app: vec![json!({
                    "event": "setImage",
                    "context": context,
                    "payload": { "image": BLANK },
                })],
            },
            core,
        )
    }

    fn disappear(&self, context: &str) -> Frames {
        self.presence("willDisappear", context)
            .map_or_else(Frames::default, core)
    }

    /// `willAppear` or `willDisappear` for what the current page puts in a slot.
    fn presence(&self, event: &str, context: &str) -> Option<Value> {
        let slot = self.slots.get(context)?;
        let page = self.page(&slot.device);
        let placement = self.placement(slot, page)?;
        Some(json!({
            "event": event,
            "action": placement.action,
            "context": played(context, page),
            "device": slot.device,
            "payload": {
                "controller": if slot.knob { "Encoder" } else { "Keypad" },
                "coordinates": { "column": slot.column, "row": slot.row },
                "isInMultiAction": false,
                "settings": placement.settings,
                "state": 0,
            },
        }))
    }

    fn contexts(&self, device: &str) -> Vec<String> {
        self.slots
            .iter()
            .filter(|(_, slot)| slot.device == device)
            .map(|(context, _)| context.clone()) // clone: the callers change the slots
            .collect()
    }

    fn turn_to(&mut self, device: &str, page: usize) -> Frames {
        let known = self
            .layout(device)
            .is_some_and(|layout| page < layout.pages.len());
        if !known || page == self.page(device) {
            return Frames::default();
        }
        let contexts = self.contexts(device);
        let mut frames = Frames::default();
        for context in &contexts {
            frames.core.extend(self.disappear(context).core);
        }
        self.pages.insert(device.to_owned(), page);
        for context in &contexts {
            if let Some(slot) = self.slots.get_mut(context) {
                slot.state = 0;
            }
            let Frames { core, app } = self.appear(context);
            frames.core.extend(core);
            frames.app.extend(app);
        }
        frames
    }

    /// A command from the core.
    pub fn from_core(&mut self, command: &Outbound) -> Frames {
        match command {
            Outbound::SwitchToProfile {
                device, payload, ..
            } => {
                let page = payload.page.and_then(|page| usize::try_from(page).ok());
                return self.turn_to(device, page.unwrap_or(0));
            }
            Outbound::SetFeedbackLayout { .. } | Outbound::LogMessage { .. } => {
                return Frames::default();
            }
            _ => {}
        }
        let Ok(mut frame) = serde_json::to_value(command) else {
            return Frames::default();
        };
        if let Outbound::SetFeedback { payload, .. } = command {
            let Some(image) = payload.as_object().and_then(|items| items.values().next()) else {
                return Frames::default();
            };
            frame["event"] = json!("setImage");
            frame["payload"] = json!({ "image": image });
        }

        let full = text(&frame["context"]).to_owned();
        if let Some((context, page)) = full.rsplit_once(PAGE_MARK) {
            let Some(action) = self.playing(context, page) else {
                // A late frame for a page that is no longer showing.
                return Frames::default();
            };
            frame["context"] = json!(context);
            let shown = self.slots.get_mut(context);
            let cleared = frame["event"] == "setImage" && frame["payload"]["image"].is_null();
            if let (Some(slot), Some(state)) = (shown, frame["payload"]["state"].as_u64()) {
                slot.state = state;
            }
            if cleared || frame["event"] == "setState" {
                let state = self.slots.get(context).map_or(0, |slot| slot.state);
                let id = action.rsplit('.').next().unwrap_or_default();
                frame["event"] = json!("setImage");
                frame["payload"] = json!({ "image": format!("imgs/key/{id}-{state}.png") });
            }
        }
        if frame["event"] == "setImage" {
            self.embed(&mut frame["payload"]["image"]);
        }
        Frames {
            core: Vec::new(),
            app: vec![frame],
        }
    }

    /// The action a slot plays, if `page` is the page it shows.
    fn playing(&self, context: &str, page: &str) -> Option<String> {
        let slot = self.slots.get(context)?;
        let current = self.page(&slot.device);
        (page == current.to_string())
            .then(|| self.placement(slot, current))
            .flatten()
            .map(|placement| placement.action.clone()) // clone: the layout keeps it
    }

    /// Replaces an image path with its contents.
    fn embed(&self, image: &mut Value) {
        let path = text(image);
        if path.is_empty() || path.starts_with("data:") {
            return;
        }
        if let Ok(bytes) = std::fs::read(self.dir.join(path)) {
            *image = json!(format!("data:image/png;base64,{}", STANDARD.encode(bytes)));
        }
    }
}

fn core(event: Value) -> Frames {
    Frames {
        core: vec![event],
        app: Vec::new(),
    }
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn played(context: &str, page: usize) -> String {
    format!("{context}{PAGE_MARK}{page}")
}

/// Runs the adapter between the socket and the core: the writer task, and the events the core reads.
pub fn bridge(
    dock: Dock,
    mut sink: DeckSink,
    mut socket: DeckStream,
    mut events: UnboundedReceiver<Outbound>,
    mut render: Receiver<Outbound>,
) -> (
    JoinHandle<()>,
    impl Stream<Item = Result<Message, WsError>> + Unpin,
) {
    let dock = Arc::new(Mutex::new(dock));
    let (to_core, core_rx) = unbounded_channel();
    let (to_app, mut app_rx) = unbounded_channel::<Value>();

    let reader_dock = Arc::clone(&dock);
    let reader_core = to_core.clone(); // clone: the writer also reaches the core
    tokio::spawn(async move {
        while let Some(message) = socket.next().await {
            let parsed = match &message {
                Ok(Message::Text(text)) => serde_json::from_str(text).ok(),
                _ => None,
            };
            let Some(event) = parsed else {
                let over = !matches!(&message, Ok(Message::Ping(_) | Message::Pong(_)));
                let _ = reader_core.send(message);
                if over {
                    break;
                }
                continue;
            };
            // Forwarded under the lock, so a page change cannot overtake the press that caused it.
            let mut dock = reader_dock.lock();
            let frames = dock.from_app(event);
            for frame in frames.core {
                let _ = reader_core.send(Ok(Message::text(frame.to_string())));
            }
            for frame in frames.app {
                let _ = to_app.send(frame);
            }
        }
        let _ = reader_core.send(Ok(Message::Close(None)));
    });

    let writer = tokio::spawn(async move {
        loop {
            let command = tokio::select! {
                biased;
                Some(frame) = app_rx.recv() => {
                    if sink.send(Message::text(frame.to_string())).await.is_err() {
                        return;
                    }
                    continue;
                }
                command = events.recv() => command,
                command = render.recv() => command,
            };
            let Some(command) = command else {
                break;
            };
            let app = {
                let mut dock = dock.lock();
                let frames = dock.from_core(&command);
                for frame in frames.core {
                    let _ = to_core.send(Ok(Message::text(frame.to_string())));
                }
                frames.app
            };
            for frame in app {
                if sink.send(Message::text(frame.to_string())).await.is_err() {
                    return;
                }
            }
        }
        let _ = sink.close().await;
    });

    let incoming = futures_util::stream::unfold(core_rx, |mut rx| async move {
        rx.recv().await.map(|message| (message, rx))
    });
    (writer, Box::pin(incoming))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sd_protocol::outbound::{ImageSource, SwitchToProfilePayload};

    const DEVICE: &str = "n4";

    fn dock() -> Dock {
        let layouts = serde_json::from_value(json!({
            "VSDN4Pro": {
                "device_type": 1004,
                "rows": 2,
                "pages": [
                    {
                        "keys": { "0,0": { "action": "x.gauge", "settings": { "field_id": "hull" } } },
                        "dials": { "3": { "action": "x.encoder-ship", "settings": {} } }
                    },
                    { "keys": { "0,1": { "action": "x.trigger", "settings": {} } }, "dials": {} }
                ]
            }
        }))
        .expect("a layout");
        let mut dock = Dock::new(PathBuf::from("."), layouts);
        let info = json!({ "name": "VSDN4Pro", "type": 0, "size": { "columns": 5, "rows": 3 } });
        let frames = dock
            .from_app(json!({ "event": "deviceDidConnect", "device": DEVICE, "deviceInfo": info }));
        assert_eq!(frames.core[0]["deviceInfo"]["type"], 1004);
        dock
    }

    fn slot(event: &str, context: &str, controller: &str, column: u32, row: u32) -> Value {
        json!({
            "event": event, "action": SLOT_ACTION, "context": context, "device": DEVICE,
            "payload": {
                "controller": controller, "settings": {},
                "coordinates": { "column": column, "row": row },
            }
        })
    }

    fn switch(page: u32) -> Outbound {
        Outbound::SwitchToProfile {
            context: "plugin".to_owned(),
            device: DEVICE.to_owned(),
            payload: SwitchToProfilePayload {
                profile: "profiles/any".to_owned(),
                page: Some(page),
            },
        }
    }

    #[test]
    fn a_slot_appears_as_what_the_page_puts_on_its_key() {
        let mut dock = dock();
        // VSD Craft's row 2 is the top key row.
        let frames = dock.from_app(slot("willAppear", "k", "Keypad", 0, 2));
        assert_eq!(frames.core[0]["action"], "x.gauge");
        assert_eq!(frames.core[0]["context"], "k~0");
        assert_eq!(frames.core[0]["payload"]["settings"]["field_id"], "hull");
        assert_eq!(frames.core[0]["payload"]["coordinates"]["row"], 0);
    }

    #[test]
    fn a_knob_is_an_encoder_and_its_turns_reach_the_dial_on_the_page() {
        let mut dock = dock();
        let shown = dock.from_app(slot("willAppear", "d", "Knob", 3, 0));
        assert_eq!(shown.core[0]["payload"]["controller"], "Encoder");
        let mut turn = slot("dialRotate", "d", "Knob", 3, 0);
        turn["payload"]["ticks"] = json!(-2);
        let frames = dock.from_app(turn);
        assert_eq!(frames.core[0]["action"], "x.encoder-ship");
        assert_eq!(frames.core[0]["payload"]["ticks"], -2);
    }

    #[test]
    fn an_empty_slot_is_painted_blank_and_its_presses_go_nowhere() {
        let mut dock = dock();
        let frames = dock.from_app(slot("willAppear", "e", "Keypad", 4, 1));
        assert!(frames.core.is_empty());
        assert_eq!(frames.app[0]["payload"]["image"], BLANK);
        let press = dock.from_app(slot("keyDown", "e", "Keypad", 4, 1));
        assert_eq!(press, Frames::default());
    }

    #[test]
    fn a_page_switch_swaps_every_slot_and_drops_late_frames_for_the_old_page() {
        let mut dock = dock();
        dock.from_app(slot("willAppear", "a", "Keypad", 0, 2));
        dock.from_app(slot("willAppear", "b", "Keypad", 0, 1));
        let frames = dock.from_core(&switch(1));
        let seen: Vec<(&str, &str)> = frames
            .core
            .iter()
            .map(|event| (text(&event["event"]), text(&event["context"])))
            .collect();
        assert_eq!(seen, [("willDisappear", "a~0"), ("willAppear", "b~1")]);
        assert_eq!(frames.app.len(), 1, "the slot the new page leaves empty");

        let late = Outbound::set_image("a~0", ImageSource::png_base64("AA=="));
        assert_eq!(dock.from_core(&late), Frames::default());
        let current = Outbound::set_image("b~1", ImageSource::png_base64("AA=="));
        assert_eq!(dock.from_core(&current).app[0]["context"], "b");
        assert_eq!(
            dock.from_core(&switch(1)),
            Frames::default(),
            "already there"
        );
        assert_eq!(
            dock.from_core(&switch(9)),
            Frames::default(),
            "no such page"
        );
    }

    #[test]
    fn a_deck_that_comes_back_shows_its_page_again() {
        let connect = || {
            let info = json!({ "name": "VSDN4Pro", "type": 0 });
            json!({ "event": "deviceDidConnect", "device": DEVICE, "deviceInfo": info })
        };
        let seen = |frames: &Frames| -> Vec<(String, String)> {
            let pair = |event: &Value| {
                let field = |name: &str| text(&event[name]).to_owned();
                (field("event"), field("context"))
            };
            frames.core.iter().map(pair).collect()
        };
        let event = |name: &str, context: &str| (name.to_owned(), context.to_owned());

        let mut dock = dock();
        dock.from_app(slot("willAppear", "b", "Keypad", 0, 1));
        dock.from_core(&switch(1));
        assert_eq!(
            seen(&dock.from_app(connect())),
            [event("deviceDidConnect", "")],
            "VSD Craft also announces a deck that never left"
        );

        let gone = dock.from_app(json!({ "event": "deviceDidDisconnect", "device": DEVICE }));
        assert_eq!(
            seen(&gone),
            [
                event("willDisappear", "b~1"),
                event("deviceDidDisconnect", "")
            ]
        );
        assert_eq!(
            seen(&dock.from_app(connect())),
            [event("deviceDidConnect", ""), event("willAppear", "b~1")]
        );
    }

    #[test]
    fn feedback_becomes_an_image() {
        let mut dock = dock();
        dock.from_app(slot("willAppear", "d", "Knob", 3, 0));
        let command = Outbound::set_feedback("d~0", json!({ "instrument": "data:image/png,x" }));
        let frames = dock.from_core(&command);
        assert_eq!(
            frames.app[0],
            json!({ "event": "setImage", "context": "d", "payload": { "image": "data:image/png,x" } })
        );
        let layout = Outbound::set_feedback_layout("d~0", "layouts/instruments.json");
        assert_eq!(dock.from_core(&layout), Frames::default());
    }

    #[test]
    fn a_device_without_a_layout_never_passes_for_an_elgato_deck() {
        let mut dock = dock();
        let mut args = PluginArgs {
            port: 1,
            plugin_uuid: String::new(),
            register_event: String::new(),
            info: json!({ "devices": [{ "id": "m", "name": "VSDM18", "type": 0 }] }).to_string(),
        };
        dock.adopt(&mut args);
        let info: Value = serde_json::from_str(&args.info).expect("JSON");
        assert_eq!(info["devices"][0]["type"], UNKNOWN_DEVICE);
    }
}
