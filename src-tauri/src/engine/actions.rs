//! A key's actions: checked before they are saved, run in order when it is pressed.

use std::collections::HashMap;
use std::thread;

use log::warn;
use uuid::Uuid;

use super::commands::{CommandError, Input, KeySlot};
use super::gestures::Gesture;
use super::plugins::{ControlPress, PluginRelease, physical_plugin_events};
use super::runtime::Engine;
use crate::actions;
use crate::config::{Action, AssetStore, Config, Integration, Key, Profile, rules};
use crate::driver::ControlInputKind;
use crate::plugins::{event, key_fields, settings_object};

const MAX_DELAY_MS: u32 = 60_000;

impl Engine {
    /// On a thread of their own, because opening apps or waiting takes time. Steps that move the
    /// dock come back to the engine as inputs, so they still happen in the order of the list.
    pub(super) fn run_actions(&self, list: Vec<Action>, slot: KeySlot) {
        self.run_input_actions(list, slot, None, None);
    }

    pub(super) fn run_input_actions(
        &self,
        list: Vec<Action>,
        slot: KeySlot,
        input: Option<ControlInputKind>,
        mut press: Option<ControlPress>,
    ) {
        if list.is_empty() {
            return;
        }
        let inputs = self.inputs.clone();
        let context = self.context.clone();
        let plugins = self.plugin_keys.host().cloned();
        let placements: HashMap<Uuid, _> = list
            .iter()
            .filter_map(|action| match action {
                Action::Plugin { action, id, .. } => {
                    if input.is_some()
                        && !self
                            .config
                            .device_of_page(slot.page)
                            .and_then(|device| self.model_of(device))
                            .is_some_and(|model| self.plugin_runs_on(action, model, slot.index))
                    {
                        return None;
                    }
                    Some((*id, self.placement(action, slot.page, slot.index, *id)))
                }
                _ => None,
            })
            .collect();
        // Dispatch single plugin inputs in report order. Native shortcuts and lists with
        // potentially blocking steps still run off the engine thread.
        let direct = input.is_some()
            && matches!(list.as_slice(),
            [Action::Plugin { action, settings, .. }] if plugins.as_ref().is_some_and(|host| host.shortcut(action, settings).is_none()));
        let run = move || {
            for action in list {
                if let Action::Plugin {
                    action,
                    id,
                    settings,
                    ..
                } = &action
                {
                    let (Some(host), Some((instance, dock))) = (&plugins, placements.get(id))
                    else {
                        continue;
                    };
                    if let Some(combo) = host.shortcut(action, settings) {
                        if let Err(err) = actions::press_hotkey(&combo) {
                            warn!("plugin shortcut {action}: {err}");
                        }
                    } else {
                        let fields = key_fields(&settings_object(settings), dock);
                        let plugin = host.plugin_id(action);
                        if let Some(input) = input {
                            let events = |kind| {
                                physical_plugin_events(
                                    kind,
                                    instance,
                                    fields.clone(),
                                    dock.controller,
                                    host.stream_deck(action),
                                )
                            };
                            if host.to_main_events(&plugin, &events(input))
                                && let Some(held) = press.take()
                            {
                                held.get_or_init(|| PluginRelease {
                                    host: host.clone(),
                                    plugin,
                                    events: events(ControlInputKind::Release),
                                });
                            }
                        } else {
                            host.to_main(&plugin, &event("run", instance, fields));
                        }
                    }
                    continue;
                }
                if action.navigates() {
                    let step = Input::Navigate {
                        page: slot.page,
                        step: action,
                    };
                    if inputs.send(step).is_err() {
                        break;
                    }
                    continue;
                }
                let result = actions::run(&action, &context);
                if let Err(err) = &result {
                    warn!("action failed: {err}");
                }
                if action.shows_result() || (result.is_err() && action.shows_failure()) {
                    let ok = result.is_ok();
                    if inputs.send(Input::KeyResult { slot, ok }).is_err() {
                        break;
                    }
                }
            }
        };
        if direct {
            run();
        } else {
            thread::spawn(run);
        }
    }

    /// Does what a gesture on a key does, as if it happened on the dock, from any page.
    pub(super) fn press_key(
        &mut self,
        page: Uuid,
        index: u8,
        gesture: Gesture,
    ) -> Result<(), CommandError> {
        let page_keys = &self
            .owner(page)?
            .page(page)
            .ok_or(CommandError::UnknownPage(page))?
            .keys;
        if !page_keys.contains_key(&index) {
            return Err(CommandError::InvalidKey(index));
        }
        let device = self.owner(page)?.device;
        self.check_index(device, index)?;
        if self
            .model_of(device)
            .and_then(|m| m.base_control(index))
            .is_some()
        {
            // UI previews and MCP presses are taps. They never toggle the encoder's right turn.
            if gesture != Gesture::Press {
                return Err(CommandError::InvalidActions(
                    "physical controls can only preview a press",
                ));
            }
            self.run_input_actions(
                page_keys[&index].actions.clone(),
                KeySlot { page, index },
                Some(ControlInputKind::Press),
                Some(ControlPress::default()),
            );
            return Ok(());
        }
        self.perform(page, index, gesture);
        Ok(())
    }

    /// Moves the dock of `from`, the page of the key that asked.
    pub(super) fn navigate_to(&mut self, from: Uuid, step: Action) {
        let Some(device) = self.config.device_of_page(from) else {
            return;
        };
        match step {
            Action::OpenPage { page, .. } => {
                self.navigate(device, |nav, profile| nav.open(profile, page))
            }
            Action::Back => self.navigate(device, |nav, profile| nav.back(profile)),
            Action::Home => self.navigate(device, |nav, profile| nav.home(profile)),
            Action::PreviousPage => self.step_page(device, -1),
            Action::NextPage => self.step_page(device, 1),
            Action::SwitchProfile { profile } => {
                if let Err(err) = self.set_profile(profile) {
                    warn!("could not switch profile: {err}");
                }
            }
            _ => {}
        }
    }

    /// In the order of the profile's pages, wrapping around, so one key can cycle through all.
    fn step_page(&mut self, device: Uuid, by: isize) {
        self.navigate(device, |nav, profile| {
            let count = profile.pages.len() as isize;
            if count < 2 {
                return false;
            }
            let current = nav.current(profile);
            let at = profile
                .pages
                .iter()
                .position(|page| page.id == current)
                .unwrap_or(0) as isize;
            let next = profile.pages[(at + by).rem_euclid(count) as usize].id;
            nav.open(profile, next)
        });
    }
}

/// Each list follows the rules of a list. Only physical D200X encoders may combine gestures and
/// a second-state action list, where those lists mean separate hardware inputs.
pub(super) fn check_key(
    config: &Config,
    profile: &Profile,
    page: Uuid,
    key: &Key,
    assets: &AssetStore,
) -> Result<(), CommandError> {
    check_key_lists(config, profile, page, key, assets, false, false)
}

/// Physical D200X controls use the gesture lists and second-state list as independent input
/// bindings; LCD keys and all other models retain the mutually exclusive key behavior.
pub(super) fn check_control_input_key(
    config: &Config,
    profile: &Profile,
    page: Uuid,
    key: &Key,
    assets: &AssetStore,
    independent_encoder_inputs: bool,
) -> Result<(), CommandError> {
    check_key_lists(
        config,
        profile,
        page,
        key,
        assets,
        true,
        independent_encoder_inputs,
    )
}

fn check_key_lists(
    config: &Config,
    profile: &Profile,
    page: Uuid,
    key: &Key,
    assets: &AssetStore,
    physical_control: bool,
    independent_encoder_inputs: bool,
) -> Result<(), CommandError> {
    check_actions(config, profile, page, &key.actions)?;
    let plugins = key
        .actions
        .iter()
        .filter(|a| matches!(a, Action::Plugin { .. }))
        .count();
    if plugins > 1 {
        return Err(CommandError::InvalidActions(
            "a key can hold one plugin action at most",
        ));
    }
    if plugins == 1 && key.second_state.is_some() && !independent_encoder_inputs {
        return Err(CommandError::InvalidActions(
            "a key of a plugin cannot have two states: the plugin draws it",
        ));
    }
    if key.second_state.is_some() && key.has_gestures() && !independent_encoder_inputs {
        return Err(CommandError::InvalidActions(
            "a key with two states cannot have gestures",
        ));
    }
    if physical_control
        && !independent_encoder_inputs
        && (!key.long_press.is_empty() || key.second_state.is_some())
    {
        return Err(CommandError::InvalidActions(
            "buttons only have press actions",
        ));
    }
    let others = [&key.double_press, &key.long_press]
        .into_iter()
        .chain(key.second_state.iter().map(|state| &state.actions));
    for list in others {
        if list.iter().any(|a| matches!(a, Action::OpenPage { .. })) {
            return Err(CommandError::InvalidActions(
                "only a simple press can lead to a page of the canvas",
            ));
        }
        if !physical_control && list.iter().any(|a| matches!(a, Action::Plugin { .. })) {
            return Err(CommandError::InvalidActions(
                "a plugin action only goes in the list of a simple press",
            ));
        }
        if physical_control
            && list
                .iter()
                .filter(|a| matches!(a, Action::Plugin { .. }))
                .count()
                > 1
        {
            return Err(CommandError::InvalidActions(
                "an event can hold one plugin action at most",
            ));
        }
        check_actions(config, profile, page, list)?;
    }
    let known_assets = rules::KnownAssets::new(assets, &config.profiles);
    Ok(if physical_control {
        rules::check_control_key(key, &known_assets)
    } else {
        rules::check_key(key, &known_assets)
    }?)
}

/// A key may move the dock once, only to another page of its profile, and never from inside
/// a random pick.
pub(super) fn check_actions(
    config: &Config,
    profile: &Profile,
    page: Uuid,
    list: &[Action],
) -> Result<(), CommandError> {
    if list.iter().filter(|a| a.navigates()).count() > 1 {
        return Err(CommandError::InvalidActions(
            "a key can only move the dock once",
        ));
    }
    for action in list {
        check(config, profile, page, action)?;
    }
    Ok(())
}

fn check(
    config: &Config,
    profile: &Profile,
    page: Uuid,
    action: &Action,
) -> Result<(), CommandError> {
    let invalid = |reason| Err(CommandError::InvalidActions(reason));
    match action {
        Action::OpenPage { page: target, .. } => {
            if *target == page {
                return invalid("a key cannot lead to its own page");
            }
            if profile.page(*target).is_none() {
                return Err(CommandError::UnknownPage(*target));
            }
        }
        Action::SwitchProfile { profile: target } => {
            if !config.profiles_of(profile.device).any(|p| p.id == *target) {
                return Err(CommandError::UnknownProfile(*target));
            }
        }
        Action::Open { path } | Action::CloseApp { app: path } if path.trim().is_empty() => {
            return invalid("choose what to open or close");
        }
        Action::TypeText { text, .. } if text.is_empty() => return invalid("write the text"),
        Action::Hotkey { keys } if keys.key.is_empty() => return invalid("record the shortcut"),
        Action::Delay { ms } if *ms > MAX_DELAY_MS => {
            return invalid("a wait can be at most a minute");
        }
        Action::PlaySound { volume, .. } if *volume > 100 => {
            return invalid("the volume goes up to 100");
        }
        Action::Random { actions } => {
            if actions.is_empty() {
                return invalid("a random action needs actions to pick from");
            }
            if actions.iter().any(|a| {
                a.navigates() || matches!(a, Action::Random { .. } | Action::Plugin { .. })
            }) {
                return invalid("a random action cannot move the dock or hold another one");
            }
            for inner in actions {
                check(config, profile, page, inner)?;
            }
        }
        Action::Obs { server, command } => {
            if !has_server(config, *server, false) {
                return invalid("choose the OBS server");
            }
            if let Some(problem) = command.problem() {
                return invalid(problem);
            }
        }
        Action::Http { request } => {
            if let Some(problem) = request.problem() {
                return invalid(problem);
            }
        }
        Action::HomeAssistant { server, command } => {
            if !has_server(config, *server, true) {
                return invalid("choose the Home Assistant server");
            }
            if let Some(problem) = command.problem() {
                return invalid(problem);
            }
        }
        Action::Plugin { action, .. } if !crate::plugins::valid_action_id(action) => {
            return invalid("that is not the id of a plugin action");
        }
        _ => {}
    }
    Ok(())
}

fn has_server(config: &Config, server: Uuid, hass: bool) -> bool {
    config.integrations.iter().any(|integration| {
        integration.id() == server
            && matches!(integration, Integration::HomeAssistant { .. }) == hass
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::config::{DeviceSettings, KeyCombo, Page, Position};

    fn config() -> Config {
        let pages: Vec<Page> = (0..2)
            .map(|i| Page {
                id: Uuid::new_v4(),
                name: format!("P{i}"),
                keys: BTreeMap::new(),
                position: Position::default(),
            })
            .collect();
        let profile = Profile {
            id: Uuid::new_v4(),
            device: crate::config::FIRST_DOCK,
            name: "Test".into(),
            home_page: pages[0].id,
            pages,
            apps: Vec::new(),
        };
        Config {
            schema: crate::config::SCHEMA_VERSION,
            revision: 0,
            devices: vec![crate::config::first_device(DeviceSettings {
                brightness: 50,
                sleep_minutes: 0,
            })],
            preferences: Default::default(),
            active_profiles: std::collections::BTreeMap::from([(
                crate::config::FIRST_DOCK,
                profile.id,
            )]),
            profiles: vec![profile],
            plugin_settings: Default::default(),
            integrations: Vec::new(),
            local_profiles: Default::default(),
            plugins: Default::default(),
            declined_plugins: Default::default(),
        }
    }

    fn assets() -> (tempfile::TempDir, AssetStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = AssetStore::open(dir.path().to_path_buf()).unwrap();
        (dir, store)
    }

    fn open_page(page: Uuid) -> Action {
        Action::OpenPage {
            page,
            waypoints: Vec::new(),
        }
    }

    #[test]
    fn keys_move_the_dock_once_and_only_to_other_pages() {
        let config = config();
        let p = &config.profiles[0];
        let (home, other) = (p.pages[0].id, p.pages[1].id);
        let url = Action::OpenUrl {
            url: "https://example.com".into(),
        };
        let check = |list: &[Action]| check_actions(&config, p, home, list);
        assert!(check(&[url.clone(), open_page(other)]).is_ok());
        assert!(check(&[Action::Back, url]).is_ok());
        assert!(check(&[Action::Back, Action::NextPage]).is_err());
        assert!(check(&[open_page(home)]).is_err());
        assert!(matches!(
            check(&[open_page(Uuid::new_v4())]),
            Err(CommandError::UnknownPage(_))
        ));
        assert!(matches!(
            check(&[Action::SwitchProfile {
                profile: Uuid::new_v4()
            }]),
            Err(CommandError::UnknownProfile(_))
        ));
    }

    #[test]
    fn gestures_and_states_follow_their_own_rules() {
        use crate::config::{Appearance, KeyState};
        use crate::render::{Background, Color};

        let config = config();
        let p = &config.profiles[0];
        let (home, other) = (p.pages[0].id, p.pages[1].id);
        let look = || Appearance {
            background: Background::Solid {
                color: Color::BLACK,
            },
            layers: Vec::new(),
        };
        let key = |long_press: Vec<Action>, second_state: Option<KeyState>| Key {
            kind: None,
            appearance: look(),
            actions: vec![open_page(other)],
            double_press: Vec::new(),
            long_press,
            second_state,
        };
        let (_dir, assets) = assets();
        let check = |key: &Key| check_key(&config, p, home, key, &assets);
        assert!(check(&key(vec![Action::Home], None)).is_ok());
        assert!(
            check(&key(vec![open_page(other)], None)).is_err(),
            "lines only for a press"
        );
        let second = KeyState {
            appearance: look(),
            actions: vec![Action::Back],
        };
        assert!(check(&key(Vec::new(), Some(second.clone()))).is_ok());
        assert!(
            check(&key(vec![Action::Home], Some(second))).is_err(),
            "two states and gestures do not mix"
        );
    }

    #[test]
    fn independent_control_actions_are_allowed_only_through_control_validation() {
        use crate::config::{Appearance, KeyState};
        use crate::render::{Background, Color};

        let config = config();
        let p = &config.profiles[0];
        let home = p.pages[0].id;
        let look = || Appearance {
            background: Background::Solid {
                color: Color::BLACK,
            },
            layers: Vec::new(),
        };
        let key = Key {
            kind: Some(crate::config::KeyKind::TwoStates),
            appearance: look(),
            actions: vec![Action::Home],
            double_press: vec![Action::Back],
            long_press: vec![Action::NextPage],
            second_state: Some(KeyState {
                appearance: look(),
                actions: vec![Action::PreviousPage],
            }),
        };
        let (_dir, assets) = assets();
        let encoded = serde_json::to_vec(&key).unwrap();
        let loaded: Key = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(loaded, key, "all event lists survive config serialization");
        assert!(
            check_key(&config, p, home, &key, &assets).is_err(),
            "ordinary keys keep the exclusivity rule"
        );
        assert!(check_control_input_key(&config, p, home, &key, &assets, true).is_ok());
        let plugin = Action::Plugin {
            action: "com.example.plugin.action".into(),
            id: Uuid::new_v4(),
            settings: serde_json::Value::Null,
            resources: serde_json::Value::Null,
        };
        let binding = || match plugin.clone() {
            Action::Plugin {
                action,
                settings,
                resources,
                ..
            } => Action::Plugin {
                action,
                id: Uuid::new_v4(),
                settings,
                resources,
            },
            _ => unreachable!(),
        };
        let with_plugin = Key {
            actions: vec![binding()],
            double_press: vec![binding()],
            long_press: vec![binding()],
            second_state: Some(KeyState {
                appearance: look(),
                actions: vec![binding()],
            }),
            ..key
        };
        assert!(check_key(&config, p, home, &with_plugin, &assets).is_err());
        assert!(check_control_input_key(&config, p, home, &with_plugin, &assets, true).is_ok());
        assert!(
            check_control_input_key(&config, p, home, &with_plugin, &assets, false).is_err(),
            "buttons cannot have encoder event lists"
        );

        let button = Key {
            kind: Some(crate::config::KeyKind::Basic),
            appearance: look(),
            actions: vec![Action::Home],
            double_press: vec![Action::Back],
            long_press: Vec::new(),
            second_state: None,
        };
        assert!(check_control_input_key(&config, p, home, &button, &assets, false).is_ok());
        let button_plugin = Key {
            actions: vec![binding()],
            double_press: vec![binding()],
            ..button
        };
        assert!(check_key(&config, p, home, &button_plugin, &assets).is_err());
        assert!(check_control_input_key(&config, p, home, &button_plugin, &assets, false).is_ok());
    }

    #[test]
    fn random_picks_only_from_actions_that_stay_on_the_page() {
        let config = config();
        let p = &config.profiles[0];
        let home = p.pages[0].id;
        let hotkey = Action::Hotkey {
            keys: KeyCombo {
                key: "KeyC".into(),
                command: true,
                shift: false,
                option: false,
                control: false,
            },
        };
        let random = |actions| Action::Random { actions };
        let check = |list: &[Action]| check_actions(&config, p, home, list);
        assert!(check(&[random(vec![hotkey.clone(), Action::StopSounds])]).is_ok());
        assert!(check(&[random(Vec::new())]).is_err());
        assert!(check(&[random(vec![Action::Home])]).is_err());
        assert!(check(&[random(vec![random(vec![hotkey])])]).is_err());
        assert!(check(&[Action::Delay { ms: 61_000 }]).is_err());
    }

    #[test]
    fn a_plugin_action_goes_alone_in_a_simple_press() {
        use crate::config::{Appearance, KeyState};
        use crate::render::{Background, Color};

        let config = config();
        let p = &config.profiles[0];
        let home = p.pages[0].id;
        let look = || Appearance {
            background: Background::Solid {
                color: Color::BLACK,
            },
            layers: Vec::new(),
        };
        let plugin = || Action::Plugin {
            action: "com.a.b.c.act".into(),
            id: Uuid::new_v4(),
            settings: serde_json::Value::Null,
            resources: serde_json::Value::Null,
        };
        let key = |actions: Vec<Action>| Key {
            kind: None,
            appearance: look(),
            actions,
            double_press: Vec::new(),
            long_press: Vec::new(),
            second_state: None,
        };
        let (_dir, assets) = assets();
        let check = |key: &Key| check_key(&config, p, home, key, &assets);
        assert!(check(&key(vec![plugin()])).is_ok());
        assert!(check(&key(vec![Action::StopSounds, plugin(), Action::Back])).is_ok());
        assert!(
            check(&key(vec![plugin(), plugin()])).is_err(),
            "one per key"
        );
        let named = |action: &str| Action::Plugin {
            action: action.into(),
            id: Uuid::new_v4(),
            settings: serde_json::Value::Null,
            resources: serde_json::Value::Null,
        };
        assert!(
            check(&key(vec![named("com.mutedeck.plugin.togglemute")])).is_ok(),
            "Stream Deck actions have fewer parts"
        );
        assert!(
            check(&key(vec![named("com.a")])).is_err(),
            "the id of a plugin, not of an action"
        );
        assert!(check(&key(vec![named("not an action")])).is_err());
        assert!(
            check(&key(vec![Action::Random {
                actions: vec![plugin()]
            }]))
            .is_err()
        );

        let mut long = key(Vec::new());
        long.long_press = vec![plugin()];
        assert!(check(&long).is_err());
        let mut double = key(Vec::new());
        double.double_press = vec![plugin()];
        assert!(check(&double).is_err());
        let mut gesture = key(vec![plugin()]);
        gesture.long_press = vec![Action::StopSounds];
        assert!(
            check(&gesture).is_ok(),
            "other gestures can do other things"
        );

        let state = |actions| KeyState {
            appearance: look(),
            actions,
        };
        let mut two_states = key(vec![plugin()]);
        two_states.second_state = Some(state(Vec::new()));
        assert!(check(&two_states).is_err(), "the plugin draws the key");
        let mut in_second = key(Vec::new());
        in_second.second_state = Some(state(vec![plugin()]));
        assert!(check(&in_second).is_err());
    }

    /// Whether a configuration of a real data folder still passes every rule, so an update
    /// with stricter rules does not leave keys the editor cannot save. Run on a copy:
    /// `TAURILANZI_CHECK_DIR=<copy> cargo test --lib stored_configuration -- --ignored --nocapture`
    #[test]
    #[ignore = "reads the data folder in TAURILANZI_CHECK_DIR"]
    fn stored_configuration_passes_the_rules() {
        use crate::config::{Store, rules};

        let dir = std::env::var_os("TAURILANZI_CHECK_DIR").expect("TAURILANZI_CHECK_DIR");
        let store = Store::open(dir.into()).unwrap();
        let config = store.load().unwrap().expect("a configuration");
        let mut problems = Vec::new();
        for profile in &config.profiles {
            for page in &profile.pages {
                for (index, key) in &page.keys {
                    let control_kind = config
                        .device(profile.device)
                        .filter(|device| device.model == "ulanzi.d200x")
                        .and_then(|device| crate::driver::model(&device.model))
                        .and_then(|model| model.control(*index))
                        .map(|control| control.kind);
                    let encoder = control_kind == Some(crate::driver::ControlKind::Encoder);
                    let physical_control =
                        encoder || control_kind == Some(crate::driver::ControlKind::Button);
                    let result = if physical_control {
                        check_control_input_key(
                            &config,
                            profile,
                            page.id,
                            key,
                            &store.assets,
                            encoder,
                        )
                    } else {
                        check_key(&config, profile, page.id, key, &store.assets)
                    };
                    if let Err(err) = result {
                        problems.push(format!(
                            "{} / {} / key {index}: {err}",
                            profile.name, page.name
                        ));
                    }
                }
            }
        }
        let defaults = crate::config::Preferences::default();
        if let Err(err) = rules::check_preferences(&config.preferences, &defaults, &store.assets) {
            problems.push(format!("preferences: {err}"));
        }
        let device = DeviceSettings {
            brightness: 100,
            sleep_minutes: 0,
        };
        for known in &config.devices {
            let offered = crate::driver::model(&known.model).map_or(&[][..], |m| &m.sleep_minutes);
            if let Err(err) = rules::check_device(&known.settings, &device, offered) {
                problems.push(format!("dock {}: {err}", known.id));
            }
        }
        for integration in &config.integrations {
            if let Err(err) = rules::check_integration(integration) {
                problems.push(format!("integration: {err}"));
            }
        }
        let keys: usize = config
            .profiles
            .iter()
            .flat_map(|p| &p.pages)
            .map(|p| p.keys.len())
            .sum();
        println!("{keys} keys checked");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}
