//! The docks connected now: which known dock each connection is, and what each one shows. A
//! dock seen for the first time becomes a known dock with a profile of its own.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use log::{info, warn};
use uuid::Uuid;

use super::gestures::Gestures;
use super::plugins::ControlPress;
use super::runtime::Engine;
use super::screen::Screen;
use super::snapshot::EngineEvent;
use crate::config::{Config, DeviceSettings, KnownDevice, derived_id, dock_id, starter_profile};
use crate::driver::{
    ConnectionId, ControlInputKind, D200X_MODEL, DeviceInfo, DeviceModel, Dock, DockEvent, Event,
    UsbProblem, identity_model,
};
use crate::plugins::PluginDock;

/// What new docks start with.
const DEFAULT_SETTINGS: DeviceSettings = DeviceSettings {
    brightness: 70,
    sleep_minutes: 0,
};

/// A connected dock, from the moment it said who it is until it goes.
pub(super) struct Session {
    pub connection: ConnectionId,
    pub model: &'static DeviceModel,
    pub dock: Dock,
    pub info: DeviceInfo,
    /// Whether it shows the keys, the screensaver or nothing.
    pub screen: Screen,
    /// Presses being told apart, which only make sense on the dock they happen on.
    pub gestures: Gestures,
    /// Each down owns its matching up, even across page changes. Dropping a session releases all.
    pub held: BTreeMap<u8, ControlPress>,
}

#[derive(Default)]
pub(super) struct Docks {
    /// Found, but not yet told who they are, and whether they exist only in the app.
    attached: BTreeMap<ConnectionId, (&'static DeviceModel, Dock, bool)>,
    /// By known dock.
    pub sessions: BTreeMap<Uuid, Session>,
    /// A dock went away since the app started.
    lost: bool,
    usb_notices: BTreeMap<UsbProblem, Instant>,
}

impl Docks {
    pub fn get(&self, device: Uuid) -> Option<&Session> {
        self.sessions.get(&device)
    }

    pub fn get_mut(&mut self, device: Uuid) -> Option<&mut Session> {
        self.sessions.get_mut(&device)
    }

    pub fn ids(&self) -> Vec<Uuid> {
        self.sessions.keys().copied().collect()
    }

    fn of_connection(&self, connection: ConnectionId) -> Option<Uuid> {
        self.sessions
            .iter()
            .find(|(_, s)| s.connection == connection)
            .map(|(id, _)| *id)
    }
}

impl Engine {
    pub(super) fn on_dock(&mut self, event: DockEvent) {
        let DockEvent { connection, event } = event;
        match event {
            Event::Attached {
                model,
                dock,
                simulated,
            } => {
                self.docks
                    .attached
                    .insert(connection, (model, dock, simulated));
            }
            Event::Connected(info) => self.connected(connection, info),
            Event::UsbProblem(problem) => self.report_usb_problem(problem),
            Event::ModelIdentified(model) => self.identify_model(connection, model),
            Event::Key { index, pressed } => {
                let Some(device) = self.docks.of_connection(connection) else {
                    return;
                };
                self.activity.touch();
                if self.paused {
                    return;
                }
                if !self.showing_keys(device) {
                    if pressed {
                        self.press_while_away(device);
                    }
                    return;
                }
                self.emit(EngineEvent::Key {
                    device,
                    index,
                    pressed,
                });
                self.on_key(device, index, pressed);
            }
            Event::ControlInput { index, kind } => {
                let Some(device) = self.docks.of_connection(connection) else {
                    return;
                };
                self.activity.touch();
                let Some(session) = self.docks.get_mut(device) else {
                    return;
                };
                if kind == ControlInputKind::Release {
                    session.held.remove(&index);
                    return;
                }
                let Some(control) = session.model.base_control(index) else {
                    return;
                };
                if self.paused || !session.screen.showing_keys() {
                    return;
                }
                let press = if kind == ControlInputKind::Press {
                    let std::collections::btree_map::Entry::Vacant(entry) =
                        session.held.entry(index)
                    else {
                        return;
                    };
                    Some(entry.insert(ControlPress::default()).clone())
                } else {
                    if control != crate::driver::ControlKind::Encoder {
                        return;
                    }
                    None
                };
                let page = self.current_page_id(device);
                let actions = self
                    .key(device, index)
                    .and_then(|key| control_actions(key, kind))
                    .unwrap_or_default();
                self.run_input_actions(
                    actions,
                    super::commands::KeySlot { page, index },
                    Some(kind),
                    press,
                );
            }
            Event::Disconnected => {
                self.docks.attached.remove(&connection);
                if let Some(device) = self.docks.of_connection(connection) {
                    let session = self.docks.sessions.remove(&device);
                    self.docks.lost = true;
                    if let Some(session) = session {
                        info!("{} gone, waiting for it to come back", session.model.name);
                    }
                    self.focus_connected();
                    self.changed = true;
                    self.tell_plugins_of_docks();
                }
            }
        }
    }

    fn connected(&mut self, connection: ConnectionId, info: DeviceInfo) {
        let Some((model, dock, simulated)) = self.docks.attached.remove(&connection) else {
            return;
        };
        let (device, model) = self.known_device(model, &info, simulated);
        info!(
            "{} ready: {} with firmware {}",
            model.name, info.model, info.firmware
        );
        let mut gestures = Gestures::default();
        gestures.set_timing(super::display::timing(&self.config.preferences));
        self.docks.sessions.insert(
            device,
            Session {
                connection,
                model,
                dock,
                info,
                screen: Screen::default(),
                gestures,
                held: BTreeMap::new(),
            },
        );
        self.focus_connected();
        let settings = self.settings_of(device);
        if let Some(session) = self.docks.get(device) {
            session
                .dock
                .set_brightness(if self.paused { 0 } else { settings.brightness });
            session.dock.set_sleep_minutes(settings.sleep_minutes);
        }
        self.store_screensaver(device);
        self.show_current_page(device);
        self.changed = true;
        self.tell_plugins_of_docks();
    }

    fn report_usb_problem(&mut self, problem: UsbProblem) {
        if self
            .docks
            .usb_notices
            .get(&problem)
            .is_some_and(|at| at.elapsed() < Duration::from_secs(45))
        {
            return;
        }
        self.docks.usb_notices.insert(problem, Instant::now());
        let (key, message) = match problem {
            UsbProblem::Discovery => ("discovery", tr!("usb.discovery")),
            UsbProblem::Open => ("open", tr!("usb.open")),
            UsbProblem::Permission => ("permission", tr!("usb.permission")),
            UsbProblem::Communication => ("communication", tr!("usb.communication")),
        };
        self.emit(EngineEvent::DockNotice {
            key: key.into(),
            message: message.into(),
        });
    }

    fn focus_connected(&mut self) {
        if self.docks.get(self.focus).is_none()
            && let Some(&device) = self.docks.sessions.keys().next()
        {
            self.focus = device;
        }
    }

    fn identify_model(&mut self, connection: ConnectionId, model: &'static DeviceModel) {
        if let Some((attached, _, _)) = self.docks.attached.get_mut(&connection) {
            *attached = model;
            return;
        }
        let Some(device) = self.docks.of_connection(connection) else {
            return;
        };
        let Some(session) = self.docks.get_mut(device) else {
            return;
        };
        if session.model.id == model.id
            || identity_model(session.model.id) != identity_model(model.id)
        {
            return;
        }
        session.model = model;
        if let Some(known) = self.config.device_mut(device) {
            known.model = model.id.into();
        }
        self.changed = true;
        if let Err(err) = self.save() {
            warn!("could not save the identified dock model: {err}");
        }
        self.tell_plugins_of_docks();
        self.sync_plugins();
        self.emit(EngineEvent::DockNotice {
            key: format!("model-{device}"),
            message: trf!("usb.identified", model = model.name),
        });
    }

    /// Match the serial before choosing the layout. An earlier D200X identification is positive
    /// evidence; a later generic DeviceType must not turn it back into a D200.
    fn known_device(
        &mut self,
        initial: &'static DeviceModel,
        info: &DeviceInfo,
        simulated: bool,
    ) -> (Uuid, &'static DeviceModel) {
        let serial = info.serial.trim();
        let family = identity_model(initial.id);
        let claimed = self.docks.sessions.values().any(|session| {
            identity_model(session.model.id) == family && session.info.serial == serial
        });
        let serial = (!serial.is_empty() && !claimed).then_some(serial);
        let free = |known: &&KnownDevice| {
            identity_model(&known.model) == family && self.docks.get(known.id).is_none()
        };
        let same_unit = serial.and_then(|serial| {
            self.config
                .devices
                .iter()
                .filter(free)
                .filter(|known| known.serial.as_deref() == Some(serial))
                // Older builds could save the same serial under both models.
                .min_by_key(|known| known.model != D200X_MODEL)
        });
        let model = same_unit
            .filter(|known| known.model == D200X_MODEL)
            .and_then(|known| crate::driver::model(&known.model))
            .unwrap_or(initial);
        let unclaimed = || {
            if simulated || claimed {
                return None;
            }
            self.config.devices.iter().filter(free).find(|known| {
                known.serial.is_none()
                    && (known.id == crate::config::FIRST_DOCK
                        || (serial.is_some() && known.model == model.id))
            })
        };
        let (id, mut changed) = if let Some(known) = same_unit.or_else(unclaimed) {
            (known.id, false)
        } else {
            let id = serial
                .filter(|_| model.stable_serial)
                .map(|serial| dock_id(model.id, serial))
                .filter(|id| self.config.device(*id).is_none())
                .unwrap_or_else(Uuid::new_v4);
            self.config.devices.push(KnownDevice {
                id,
                model: model.id.into(),
                name: String::new(),
                serial: serial.map(str::to_owned),
                settings: DEFAULT_SETTINGS,
            });
            (id, true)
        };
        if let Some(known) = self.config.device_mut(id) {
            if known.serial.is_none() && serial.is_some() {
                known.serial = serial.map(str::to_owned);
                changed = true;
            }
            if known.model != model.id {
                known.model = model.id.into();
                changed = true;
            }
        }
        changed |= self.give_a_profile(id);
        if changed && let Err(err) = self.save() {
            warn!("could not save the new dock: {err}");
        }
        (id, model)
    }

    /// A dock with no profile gets one to start with. Its ids follow from the dock's, so two
    /// computers that give one to the same dock give the same one. Returns whether it did.
    pub(super) fn give_a_profile(&mut self, device: Uuid) -> bool {
        if self.config.profiles_of(device).next().is_some() {
            return false;
        }
        let Some(model) = self.model_of(device) else {
            return false;
        };
        let profile = derived_id(device, device);
        let ids = (profile, derived_id(profile, device));
        if self.config.id_taken(profile) {
            return false;
        }
        match starter_profile(model, device, ids, &self.store.assets) {
            Ok(profile) => {
                self.config.active_profiles.insert(device, profile.id);
                self.config.profiles.push(profile);
                true
            }
            Err(err) => {
                warn!("could not make a profile for the dock: {err}");
                false
            }
        }
    }

    pub(super) fn settings_of(&self, device: Uuid) -> DeviceSettings {
        self.config
            .device(device)
            .map(|d| d.settings.clone())
            .unwrap_or(DEFAULT_SETTINGS)
    }

    /// The model of a known dock, if this version of the app knows it.
    pub(super) fn model_of(&self, device: Uuid) -> Option<&'static DeviceModel> {
        if let Some(session) = self.docks.get(device) {
            return Some(session.model);
        }
        crate::driver::model(&self.config.device(device)?.model)
    }

    pub(super) fn showing_keys(&self, device: Uuid) -> bool {
        self.docks
            .get(device)
            .is_none_or(|session| session.screen.showing_keys())
    }

    /// The dock the editor shows, which commands without one are about.
    pub(super) fn focused(&self) -> Uuid {
        self.focus
    }

    pub(super) fn focus_device(&mut self, device: Uuid) -> Result<(), super::CommandError> {
        if self.config.device(device).is_none() {
            return Err(super::CommandError::UnknownDevice(device));
        }
        if self.focus != device {
            self.focus = device;
            self.changed = true;
        }
        Ok(())
    }

    pub(super) fn device_name(&self, device: Uuid) -> String {
        name_of(&self.config, device)
    }

    /// Stream Deck plugins hear of the docks that came or went. Until a dock connects, or one
    /// goes, they take the focused one for connected, as when the app knew a single dock.
    pub(super) fn tell_plugins_of_docks(&self) {
        let Some(host) = self.plugin_keys.host() else {
            return;
        };
        let mut connected: std::collections::BTreeSet<String> =
            self.docks.ids().iter().map(Uuid::to_string).collect();
        if connected.is_empty() && !self.docks.lost {
            connected.insert(self.focused().to_string());
        }
        host.set_docks(plugin_docks(&self.config), connected);
    }
}

/// Legacy release lists stay in storage only. Hardware up closes the original press.
fn control_actions(
    key: &crate::config::Key,
    kind: ControlInputKind,
) -> Option<Vec<crate::config::Action>> {
    match kind {
        ControlInputKind::Press => Some(key.actions.clone()),
        ControlInputKind::Release => None,
        ControlInputKind::TurnLeft => Some(key.long_press.clone()),
        ControlInputKind::TurnRight => key.second_state.as_ref().map(|state| state.actions.clone()),
    }
}

#[cfg(test)]
mod control_input_tests {
    use super::*;
    use crate::config::{Action, Appearance, Key, KeyState};
    use crate::render::{Background, Color};

    #[test]
    fn release_never_selects_a_list_and_turns_stay_independent() {
        let action = |url: &str| Action::OpenUrl { url: url.into() };
        let key = Key {
            kind: None,
            appearance: Appearance {
                background: Background::Solid {
                    color: Color::BLACK,
                },
                layers: vec![],
            },
            actions: vec![action("press")],
            double_press: vec![action("release")],
            long_press: vec![action("left")],
            second_state: Some(KeyState {
                appearance: Appearance {
                    background: Background::Solid {
                        color: Color::BLACK,
                    },
                    layers: vec![],
                },
                actions: vec![action("right")],
            }),
        };
        assert_eq!(
            control_actions(&key, ControlInputKind::Press),
            Some(vec![action("press")])
        );
        assert_eq!(control_actions(&key, ControlInputKind::Release), None);
        assert_eq!(key.double_press, [action("release")]);
        assert_eq!(
            control_actions(&key, ControlInputKind::TurnLeft),
            Some(vec![action("left")])
        );
        assert_eq!(
            control_actions(&key, ControlInputKind::TurnRight),
            Some(vec![action("right")])
        );
    }
}

/// How the app names a dock: the user's name, or its model's, with its serial number when there
/// are two alike.
pub(super) fn name_of(config: &Config, device: Uuid) -> String {
    let Some(known) = config.device(device) else {
        return String::new();
    };
    if !known.name.trim().is_empty() {
        return known.name.clone();
    }
    let model = crate::driver::model(&known.model).map_or(known.model.as_str(), |m| m.name);
    let alike = config
        .devices
        .iter()
        .filter(|d| d.model == known.model && d.name.trim().is_empty())
        .count();
    match &known.serial {
        Some(serial) if alike > 1 => format!("{model} ({})", serial.trim()),
        _ => model.to_owned(),
    }
}

/// Every known dock of a model this version knows, as Stream Deck plugins are told of them.
pub(super) fn plugin_docks(config: &Config) -> Vec<PluginDock> {
    config
        .devices
        .iter()
        .filter_map(|known| {
            let model = crate::driver::model(&known.model)?;
            Some(PluginDock {
                id: known.id.to_string(),
                name: name_of(config, known.id),
                columns: model.columns,
                rows: model.rows,
                kind: model.plugins.elgato_type,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FIRST_DOCK, first_device};

    fn config(devices: Vec<KnownDevice>) -> Config {
        Config {
            schema: crate::config::SCHEMA_VERSION,
            revision: 0,
            devices,
            preferences: Default::default(),
            active_profiles: Default::default(),
            profiles: Vec::new(),
            plugin_settings: Default::default(),
            integrations: Vec::new(),
            local_profiles: Default::default(),
            plugins: Default::default(),
            declined_plugins: Default::default(),
        }
    }

    #[test]
    fn docks_alike_are_told_apart_by_their_serial() {
        let first = first_device(DEFAULT_SETTINGS);
        let mut config = config(vec![first.clone()]);
        assert_eq!(
            name_of(&config, FIRST_DOCK),
            "Ulanzi D200",
            "alone, its model"
        );
        let other = Uuid::new_v4();
        config.devices.push(KnownDevice {
            id: other,
            serial: Some("SN-TEST-42".into()),
            ..first
        });
        assert_eq!(name_of(&config, other), "Ulanzi D200 (SN-TEST-42)");
        assert_eq!(name_of(&config, FIRST_DOCK), "Ulanzi D200", "no serial yet");
        config.devices[0].name = "Mesa".into();
        assert_eq!(name_of(&config, FIRST_DOCK), "Mesa");
        assert_eq!(
            name_of(&config, other),
            "Ulanzi D200",
            "the other one is alone now"
        );
    }

    mod plugged {
        use super::*;
        use crate::config::{Action, FIRST_DOCK, derived_id, dock_id};
        use crate::engine::test_engine::{SETTINGS, engine, key, known_d200, profile};
        use uuid::Uuid;

        #[test]
        fn model_upgrade_keeps_the_device_profiles_and_plugin_instances_on_reconnect() {
            let mut existing = profile("Desk", FIRST_DOCK);
            let placement = Uuid::new_v4();
            existing.pages[0].keys.insert(
                0,
                key(vec![Action::Plugin {
                    action: "com.example.plugin.action".into(),
                    id: placement,
                    settings: serde_json::json!({ "level": 5 }),
                    resources: serde_json::json!({ "sound": "a.mp3" }),
                }]),
            );
            let mut setup = engine(Vec::new(), vec![existing.clone()]);
            let id = setup.plug("SN-X", false);
            assert_eq!(id, FIRST_DOCK);
            let connection = setup.engine.docks.get(id).unwrap().connection;
            let x = crate::driver::model(D200X_MODEL).unwrap();
            setup.engine.on_dock(DockEvent {
                connection,
                event: Event::ModelIdentified(x),
            });
            assert_eq!(setup.engine.model_of(id).unwrap().id, D200X_MODEL);
            assert_eq!(setup.engine.config.devices.len(), 1);
            assert_eq!(setup.engine.config.device(id).unwrap().settings, SETTINGS);
            assert_eq!(setup.engine.config.profiles, [existing.clone()]);
            let persisted = setup.engine.store.load().unwrap().unwrap();
            assert_eq!(persisted.device(id).unwrap().model, D200X_MODEL);
            assert_eq!(persisted.profiles, [existing]);
            setup.unplug(id);
            assert_eq!(setup.plug("SN-X", false), id);
            assert_eq!(setup.engine.model_of(id).unwrap().id, D200X_MODEL);
            assert_eq!(setup.engine.config.devices.len(), 1);
            assert_eq!(
                setup.engine.docks.get(id).unwrap().info.model,
                "Ulanzi D200"
            );
        }

        #[test]
        fn early_evidence_and_a_generic_handshake_claim_the_same_existing_serial() {
            let mut known = known_d200(FIRST_DOCK);
            known.serial = Some("SN-X".into());
            let existing = profile("Desk", FIRST_DOCK);
            let mut setup = engine(Vec::new(), vec![existing.clone()]);
            setup.engine.config.devices[0] = known;
            let d200 = crate::driver::model(crate::driver::FIRST_MODEL).unwrap();
            let x = crate::driver::model(D200X_MODEL).unwrap();
            let [attached, connected] = crate::driver::plugged(d200, "SN-X", false);
            let connection = attached.connection;
            setup.engine.on_dock(attached);
            setup.engine.on_dock(DockEvent {
                connection,
                event: Event::ModelIdentified(x),
            });
            setup.engine.on_dock(connected);
            assert_eq!(setup.engine.docks.ids(), [FIRST_DOCK]);
            assert_eq!(setup.engine.config.devices.len(), 1);
            assert_eq!(setup.engine.config.profiles, [existing]);
            assert_eq!(setup.engine.model_of(FIRST_DOCK).unwrap().id, D200X_MODEL);
        }

        #[test]
        fn reconnect_reuses_the_legacy_d200x_registration_and_leaves_saved_d200_data() {
            let legacy_id = Uuid::new_v4();
            let legacy = KnownDevice {
                model: D200X_MODEL.into(),
                serial: Some("SN-X".into()),
                ..known_d200(legacy_id)
            };
            let first_profile = profile("Previously offline", FIRST_DOCK);
            let x_profile = profile("D200X", legacy_id);
            let mut setup = engine(vec![legacy], vec![first_profile.clone(), x_profile.clone()]);
            assert_eq!(setup.plug("SN-X", false), legacy_id);
            assert_eq!(setup.engine.focused(), legacy_id);
            assert_eq!(setup.engine.docks.ids(), [legacy_id]);
            assert_eq!(setup.engine.config.profiles, [first_profile, x_profile]);
            assert_eq!(setup.engine.config.devices.len(), 2);
        }

        #[test]
        fn two_units_of_the_same_model_keep_distinct_ids_and_focus_follows_the_connected_unit() {
            let mut setup = engine(Vec::new(), vec![profile("Desk", FIRST_DOCK)]);
            assert!(setup.engine.docks.ids().is_empty());
            let first = setup.plug("SN-A", false);
            assert_eq!(setup.engine.focused(), first);
            let second = setup.plug("SN-B", false);
            assert_ne!(first, second);
            assert_eq!(setup.engine.docks.ids().len(), 2);
            assert_eq!(
                setup.engine.model_of(first).unwrap().id,
                setup.engine.model_of(second).unwrap().id
            );
            assert_eq!(setup.engine.focused(), first);
            setup.unplug(first);
            assert_eq!(setup.engine.focused(), second);
            assert_eq!(setup.engine.config.devices.len(), 2);
            assert_eq!(setup.plug("SN-A", false), first);
            assert_eq!(setup.engine.focused(), second);
            setup.unplug(second);
            assert_eq!(setup.engine.focused(), first);
        }

        #[test]
        fn the_first_d200_takes_the_first_dock_and_keeps_it_by_its_serial() {
            let mut setup = engine(Vec::new(), vec![profile("Mesa", FIRST_DOCK)]);
            assert_eq!(setup.plug("SN-A", false), FIRST_DOCK);
            let known = setup.engine.config.device(FIRST_DOCK).unwrap();
            assert_eq!(known.serial.as_deref(), Some("SN-A"));
            setup.unplug(FIRST_DOCK);
            assert!(setup.engine.docks.get(FIRST_DOCK).is_none());
            assert_eq!(setup.plug("SN-A", false), FIRST_DOCK, "the same unit again");
            assert_eq!(
                setup.engine.config.profiles.len(),
                1,
                "no profile was added"
            );
        }

        #[test]
        fn another_unit_is_a_dock_of_its_own_with_a_profile_to_start_with() {
            let mut setup = engine(Vec::new(), vec![profile("Mesa", FIRST_DOCK)]);
            setup.plug("SN-A", false);
            let other = setup.plug("SN-B", false);
            assert_eq!(other, dock_id("ulanzi.d200", "SN-B"));
            let profiles: Vec<Uuid> = setup
                .engine
                .config
                .profiles_of(other)
                .map(|p| p.id)
                .collect();
            assert_eq!(profiles, [derived_id(other, other)]);
            assert_eq!(
                setup.engine.config.active_profile_of(other).unwrap().id,
                profiles[0]
            );
            assert_eq!(setup.engine.config.profiles_of(FIRST_DOCK).count(), 1);
        }

        #[test]
        fn two_computers_make_the_same_dock_and_profile_for_a_new_unit() {
            let made = || {
                let mut setup = engine(Vec::new(), vec![profile("Mesa", FIRST_DOCK)]);
                setup.plug("SN-A", false);
                let dock = setup.plug("SN-B", false);
                let profile = setup
                    .engine
                    .config
                    .profiles_of(dock)
                    .next()
                    .unwrap()
                    .clone();
                (dock, profile.id, profile.home_page)
            };
            assert_eq!(made(), made());
        }

        #[test]
        fn a_virtual_dock_never_takes_one_a_real_unit_may_be() {
            let mut setup = engine(Vec::new(), vec![profile("Mesa", FIRST_DOCK)]);
            let virtual_dock = setup.plug("VIRTUAL-1", true);
            assert_ne!(virtual_dock, FIRST_DOCK);
            assert_eq!(setup.engine.config.device(FIRST_DOCK).unwrap().serial, None);
            assert_eq!(setup.plug("SN-A", false), FIRST_DOCK);
        }

        #[test]
        fn a_unit_takes_a_dock_of_its_model_that_no_unit_took_yet() {
            let synced = Uuid::new_v4();
            let mut setup = engine(
                vec![known_d200(synced)],
                vec![profile("Mesa", FIRST_DOCK), profile("Sala", synced)],
            );
            setup.plug("SN-A", false);
            assert_eq!(setup.plug("SN-B", false), synced);
        }
    }
}
