//! The plugins as one piece: the packages found, the host they talk to and their processes.

use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock};

use log::{info, warn};
use serde::Serialize;

use super::catalog::{Catalog, CatalogError, CatalogPlugin};
use super::desktop::Desktop;
use super::elgato::protocol::PluginDock;
use super::hub::{HubSetup, PluginHost, PluginInput};
use super::install::{self, InstallError};
use super::launcher::{Launcher, RunState};
use super::manifest::{ActionManifest, Protocol, Runtime};
use super::node;
use super::pages::{self, Pages};
use super::python;
use super::registry::{Plugin, Registry};
use super::server;
use super::ulanzi::protocol::settings_object;
use crate::driver::{ControlKind, DeviceModel};

pub struct PluginsSetup {
    pub data_dir: PathBuf,
    /// The app's resources, where its Node and its Python are.
    pub resources: Option<PathBuf>,
    pub language: String,
    pub notify: Box<dyn Fn(PluginInput) + Send>,
    pub desktop: Arc<dyn Desktop>,
    /// The known docks, which Stream Deck plugins are told of as they start.
    pub docks: Vec<PluginDock>,
}

pub struct Plugins {
    host: PluginHost,
    launcher: Launcher,
    registry: Arc<RwLock<Registry>>,
    folder: PathBuf,
    catalog: Catalog,
    pages: Pages,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct PluginCatalog {
    /// Where the host listens; the pages of the plugins are served from it.
    pub port: u16,
    /// The Node that runs plugins, if one was found.
    pub node: Option<String>,
    /// The Python that runs plugins, if one was found.
    pub python: Option<String>,
    pub language: String,
    pub plugins: Vec<PluginInfo>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub version: String,
    /// The group of its actions in the catalog.
    pub category: String,
    /// Relative to the plugin folder.
    pub icon: Option<String>,
    /// The package folder, ending in `.ulanziPlugin` or `.sdPlugin`.
    pub folder: String,
    /// How it talks to the host.
    pub protocol: PluginProtocol,
    /// What runs its main service.
    pub runtime: PluginRuntime,
    pub run: RunState,
    /// Its main service is connected to the host.
    pub connected: bool,
    /// Where to read about it: its own website, or its page in the store it came from.
    pub website: Option<String>,
    pub actions: Vec<PluginActionInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum PluginProtocol {
    /// Made for Ulanzi Studio.
    Ulanzi,
    /// Made for the Stream Deck or for Mirabox's Stream Dock.
    StreamDeck,
}

impl From<Protocol> for PluginProtocol {
    fn from(protocol: Protocol) -> Self {
        match protocol {
            Protocol::Ulanzi => Self::Ulanzi,
            Protocol::StreamDeck => Self::StreamDeck,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum PluginRuntime {
    Node,
    Html,
    Python,
    /// A program of its own.
    Native,
    /// Keyboard shortcuts the host presses, in Stream Dock plugins that run nothing.
    Shortcuts,
    /// Nothing runs: images only.
    None,
}

impl From<&Runtime> for PluginRuntime {
    fn from(runtime: &Runtime) -> Self {
        match runtime {
            Runtime::Node(_) => Self::Node,
            Runtime::Html(_) => Self::Html,
            Runtime::Python(_) => Self::Python,
            Runtime::Native(_) => Self::Native,
            Runtime::None => Self::None,
        }
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct PluginActionInfo {
    pub uuid: String,
    pub name: String,
    pub tooltip: String,
    pub icon: Option<String>,
    /// Its property inspector page, relative to the plugin folder.
    pub inspector: Option<String>,
    /// The declared inspector is a file the plugin host can serve.
    pub inspector_available: bool,
    /// Dock models where at least one declared controller is available, by id.
    pub models: Vec<String>,
    /// Exact controller capabilities declared by the plugin manifest (for example Keypad/Encoder).
    pub controllers: Vec<String>,
    /// What a new key of it starts with.
    #[specta(type = specta_typescript::Any)]
    pub settings: serde_json::Value,
    /// Offered to put on keys. Plugins hide those only the profiles they bring use, which keys
    /// may still have.
    pub visible: bool,
}

impl Plugins {
    pub fn start(setup: PluginsSetup) -> std::io::Result<Self> {
        let folder = setup.data_dir.join("plugins");
        std::fs::create_dir_all(&folder)?;
        let registry = Arc::new(RwLock::new(Registry::scan(&folder, &setup.language)));
        let host = PluginHost::new(HubSetup {
            registry: Arc::clone(&registry),
            notify: setup.notify,
            desktop: Arc::clone(&setup.desktop),
            logs: setup.data_dir.join("plugin-logs"),
        });
        host.set_docks(setup.docks, Default::default());
        let port = server::start(host.clone())?;
        if let Err(err) = super::elgato::system_events::watch(host.clone(), Arc::clone(&registry)) {
            warn!("plugins will not hear of apps and sleep: {err}");
        }
        let node = node::find(setup.resources.as_deref());
        match &node {
            Some(node) => info!(
                "plugins run with Node {} ({})",
                node.version,
                node.path.display()
            ),
            None => warn!("the bundled Node is missing: plugins written in JavaScript cannot run"),
        }
        let python = python::find(setup.resources.as_deref());
        match &python {
            Some(python) => info!(
                "plugins run with Python {} ({})",
                python.version,
                python.path.display()
            ),
            None => warn!("the bundled Python is missing: plugins written in Python cannot run"),
        }
        let launcher = Launcher::new(
            node,
            python,
            setup.desktop,
            port,
            setup.language.clone(),
            &setup.data_dir,
        );
        let plugins = Self {
            host,
            launcher,
            registry,
            pages: Pages::open(setup.data_dir.join("plugin-pages.json")),
            folder,
            catalog: Catalog::new(),
        };
        plugins.start_all();
        Ok(plugins)
    }

    pub fn host(&self) -> PluginHost {
        self.host.clone()
    }

    pub fn registry(&self) -> Arc<RwLock<Registry>> {
        Arc::clone(&self.registry)
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    fn start_all(&self) {
        let registry = self.registry.read().unwrap_or_else(PoisonError::into_inner);
        for plugin in registry.plugins() {
            self.launcher.start(plugin, &self.host.docks());
        }
    }

    pub fn catalog(&self) -> PluginCatalog {
        let connected = self.host.connected_plugins();
        let registry = self.registry.read().unwrap_or_else(PoisonError::into_inner);
        let plugins = registry
            .plugins()
            .iter()
            .map(|plugin| {
                let m = &plugin.manifest;
                // The host presses what these plugins hold: there is nothing to wait for.
                let shortcuts = plugin.protocol == Protocol::StreamDeck
                    && plugin.runtime == Runtime::None
                    && m.actions
                        .iter()
                        .any(|a| super::mirabox::shortcut::from_settings(&a.settings).is_some());
                PluginInfo {
                    id: m.uuid.clone(),
                    name: m.name.clone(),
                    author: m.author.clone(),
                    description: m.description.clone(),
                    version: m.version.clone(),
                    category: Some(m.category.clone())
                        .filter(|c| !c.trim().is_empty())
                        .unwrap_or_else(|| m.name.clone()),
                    icon: Some(m.icon.clone()).filter(|i| !i.is_empty()),
                    folder: plugin.folder.clone(),
                    protocol: PluginProtocol::from(plugin.protocol),
                    runtime: if shortcuts {
                        PluginRuntime::Shortcuts
                    } else {
                        PluginRuntime::from(&plugin.runtime)
                    },
                    run: if shortcuts {
                        RunState::Running
                    } else {
                        self.launcher.state(plugin)
                    },
                    connected: shortcuts || connected.contains(&m.uuid),
                    website: m
                        .url
                        .as_deref()
                        .map(str::trim)
                        .filter(|u| pages::web_page(u))
                        .map(str::to_owned)
                        .or_else(|| self.pages.get(&m.uuid)),
                    actions: m
                        .actions
                        .iter()
                        .map(|a| PluginActionInfo {
                            uuid: a.uuid.clone(),
                            name: a.name.clone(),
                            tooltip: a.tooltip.clone(),
                            icon: Some(a.icon.clone())
                                .filter(|i| !i.is_empty())
                                .or_else(|| a.state_image(0).map(str::to_owned)),
                            inspector: Some(a.property_inspector_path.clone())
                                .filter(|p| !p.is_empty()),
                            inspector_available: plugin
                                .file(&a.property_inspector_path)
                                .is_some_and(|path| path.is_file()),
                            models: crate::driver::models()
                                .iter()
                                .filter(|model| action_fits_model(a, plugin.protocol, model))
                                .map(|model| model.id.to_owned())
                                .collect(),
                            controllers: a.controllers.clone(),
                            settings: settings_object(&a.settings),
                            visible: a.visible_in_actions_list,
                        })
                        .collect(),
                }
            })
            .collect();
        PluginCatalog {
            port: self.host.port(),
            node: self.launcher.node().map(|n| n.version.clone()),
            python: self.launcher.python().map(|p| p.version.clone()),
            language: crate::i18n::current().tag().into(),
            plugins,
        }
    }

    /// Reads the folders again and starts what changed. Plugins that stay are left running.
    pub fn reload(&self) {
        self.reload_replacing(None);
    }

    fn reload_replacing(&self, stopped: Option<&str>) {
        // Names and descriptions in the language shown now, which may have changed.
        let fresh = Registry::scan(&self.folder, crate::i18n::current().tag());
        // The hub reads the registry while it holds itself: nothing here holds the registry while
        // it reaches the hub.
        let (gone, changed) = {
            let registry = self.registry.read().unwrap_or_else(PoisonError::into_inner);
            let same = |a: &Plugin, b: &Plugin| {
                stopped != Some(a.manifest.uuid.as_str())
                    && a.dir == b.dir
                    && a.manifest.version == b.manifest.version
            };
            let gone: Vec<String> = registry
                .plugins()
                .iter()
                .filter(|old| {
                    !fresh
                        .plugin(&old.manifest.uuid)
                        .is_some_and(|p| same(p, old))
                })
                .map(|old| old.manifest.uuid.clone())
                .collect();
            let changed: Vec<Plugin> = fresh
                .plugins()
                .iter()
                .filter(|new| {
                    !registry
                        .plugin(&new.manifest.uuid)
                        .is_some_and(|p| same(p, new))
                })
                .cloned()
                .collect();
            (gone, changed)
        };
        for id in &gone {
            self.launcher.stop(id);
            self.host.drop_plugin(id);
        }
        *self
            .registry
            .write()
            .unwrap_or_else(PoisonError::into_inner) = fresh;
        for plugin in &changed {
            self.launcher.start(plugin, &self.host.docks());
        }
    }

    pub fn install(&self, source: &Path) -> Result<String, InstallError> {
        self.install_package(source, None)
    }

    fn install_package(
        &self,
        source: &Path,
        expected: Option<&str>,
    ) -> Result<String, InstallError> {
        let mut stopped = None;
        let result = install::install_checked(source, &self.folder, expected, |id| {
            self.launcher.stop(id);
            self.host.drop_plugin(id);
            stopped = Some(id.to_owned());
        });
        // A failed swap restores the backup. Restart it too, even when the version is unchanged.
        if result.is_ok() || stopped.is_some() {
            self.reload_replacing(stopped.as_deref());
        }
        let id = result?;
        info!("plugin {id} installed");
        Ok(id)
    }

    pub fn uninstall(&self, id: &str) -> std::io::Result<()> {
        let dir = {
            let registry = self.registry.read().unwrap_or_else(PoisonError::into_inner);
            registry.plugin(id).map(|p| p.dir.clone())
        };
        let dir = dir.ok_or_else(|| std::io::Error::other(tr!("plugins.notInstalled")))?;
        self.launcher.stop(id);
        self.host.drop_plugin(id);
        install::uninstall(&dir, &self.folder)?;
        info!("plugin {id} removed");
        self.pages.set(id, None);
        self.reload();
        Ok(())
    }

    pub fn restart(&self, id: &str) -> Result<(), String> {
        let plugin = self
            .registry
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .plugin(id)
            .cloned()
            .ok_or_else(|| tr!("plugins.notInstalled").to_owned())?;
        if let RunState::Unavailable { reason } = self.launcher.state(&plugin) {
            return Err(reason);
        }
        // The host may read the registry while dropping the old connection.
        self.host.drop_plugin(id);
        self.launcher.start(&plugin, &self.host.docks());
        Ok(())
    }

    /// What the stores offer that runs here, and which of it is installed.
    pub fn store(&self, refresh: bool) -> Result<Vec<CatalogPlugin>, CatalogError> {
        let registry = self.registry.read().unwrap_or_else(PoisonError::into_inner);
        self.catalog
            .plugins(refresh, &registry, crate::i18n::current().tag())
    }

    /// Installs, or updates, a plugin of a store. Returns its id.
    pub fn install_from_store(&self, id: &str) -> Result<String, String> {
        self.install_store_package(id, None)?
            .ok_or_else(|| CatalogError::Unknown.to_string())
    }

    pub(super) fn install_store_package(
        &self,
        id: &str,
        expected: Option<&str>,
    ) -> Result<Option<String>, String> {
        let store = self.store(false).map_err(|err| err.to_string())?;
        let Some(entry) = store.into_iter().find(|entry| entry.id == id) else {
            return Ok(None);
        };
        let expected = expected.or_else(|| entry.installed.as_ref().map(|_| entry.plugin.as_str()));
        let zip = self
            .catalog
            .download(id, crate::i18n::current().tag(), &std::env::temp_dir())
            .map_err(|err| err.to_string())?;
        let installed = self
            .install_package(&zip, expected)
            .map_err(|err| err.to_string());
        let _ = std::fs::remove_file(&zip);
        let plugin = installed?;
        self.pages.set(&plugin, entry.source_url);
        Ok(Some(plugin))
    }

    pub fn store_image(&self, url: &str) -> Option<crate::render::ImageData> {
        self.catalog.image(url, crate::i18n::current().tag())
    }

    pub fn stop_all(&self) {
        self.launcher.stop_all();
    }
}

/// Whether an action can go on a dock of this model, as its manifest's `Devices` says.
pub fn runs_on(action: &ActionManifest, model: &DeviceModel) -> bool {
    action.supports_device(model.plugins.ulanzi_model.unwrap_or(model.name))
}

fn action_fits_model(action: &ActionManifest, protocol: Protocol, model: &DeviceModel) -> bool {
    runs_on(action, model)
        && model
            .controls
            .iter()
            .any(|control| action_controller(action, protocol, control.kind).is_some())
}

pub fn action_controller(
    action: &ActionManifest,
    protocol: Protocol,
    control: ControlKind,
) -> Option<&'static str> {
    if protocol == Protocol::Ulanzi
        && control == ControlKind::Encoder
        && action.supports_controller("Encoder")
    {
        Some("Encoder")
    } else {
        action.supports_keys().then_some("Keypad")
    }
}

#[cfg(test)]
mod controller_tests {
    use super::*;

    #[test]
    fn encoder_catalog_respects_the_device_list_and_protocol() {
        let action = serde_json::from_value(serde_json::json!({
            "Controllers": ["Encoder"],
            "Devices": ["D200X"]
        }))
        .unwrap();
        let d200x = crate::driver::ulanzi::models::d200x();
        let d200 = crate::driver::ulanzi::models::d200();
        assert!(action_fits_model(&action, Protocol::Ulanzi, &d200x));
        assert!(!action_fits_model(&action, Protocol::Ulanzi, &d200));
        assert!(!action_fits_model(&action, Protocol::StreamDeck, &d200x));
        assert_eq!(
            action_controller(&action, Protocol::Ulanzi, ControlKind::Button),
            None
        );
    }
}
