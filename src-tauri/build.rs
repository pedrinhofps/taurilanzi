/// The app's own commands, so capabilities can decide which windows may call them.
const COMMANDS: &[&str] = &[
    "get_state",
    "set_key",
    "clear_key",
    "move_key",
    "create_page",
    "update_page",
    "duplicate_page",
    "delete_page",
    "set_home_page",
    "show_page",
    "edit_page",
    "set_device",
    "dock_models",
    "focus_device",
    "rename_device",
    "forget_device",
    "transfer_plan",
    "transfer_profile",
    "set_preferences",
    "try_screensaver",
    "set_paused",
    "set_profile",
    "fonts",
    "put_asset",
    "press_key",
    "accessibility_granted",
    "request_accessibility",
    "open_external",
    "audio_outputs",
    "undo",
    "redo",
    "create_profile",
    "rename_profile",
    "duplicate_profile",
    "delete_profile",
    "move_profile",
    "link_app",
    "unlink_app",
    "app_at_path",
    "running_apps",
    "app_detection",
    "set_up_app_detection",
    "save_integration",
    "delete_integration",
    "obs_connect",
    "obs_set_password",
    "obs_names",
    "hass_connect",
    "hass_set_token",
    "hass_catalog",
    "hass_set_code",
    "hass_code_saved",
    "try_http",
    "plugin_catalog",
    "install_plugin",
    "uninstall_plugin",
    "reload_plugins",
    "restart_plugin",
    "show_plugins_folder",
    "store_plugins",
    "install_store_plugin",
    "update_offer",
    "install_update",
    "remind_update_later",
    "set_profile_local",
    "cloud_status",
    "cloud_sign_in",
    "cloud_open_web",
    "cloud_cancel_sign_in",
    "cloud_sign_out",
    "cloud_sync_now",
    "cloud_set_paused",
    "cloud_join",
    "cloud_bring_back",
    "mcp_status",
    "set_mcp_enabled",
    "regenerate_mcp_token",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest())
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("tauri build");
    embed_windows_manifest();
}

/// The app needs version 6 of the common controls, which only a manifest asks for. tauri-build
/// puts it in the app's program alone, so the test programs would not even start
/// (STATUS_ENTRYPOINT_NOT_FOUND); the linker puts it in every program instead.
fn embed_windows_manifest() {
    let target = |name: &str| std::env::var(name).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") != "windows" {
        return;
    }
    let manifest = std::path::Path::new(&target("CARGO_MANIFEST_DIR"))
        .join("packaging")
        .join("windows")
        .join("app.manifest");
    println!("cargo:rerun-if-changed=packaging/windows/app.manifest");
    if target("CARGO_CFG_TARGET_ENV") == "gnu" {
        // The same v6 controls are needed in GNU test executables and the NSIS payload.
        let out = std::path::PathBuf::from(target("OUT_DIR"));
        let script = out.join("controls.rc");
        let object = out.join("controls.o");
        std::fs::write(&script, r#"1 24 "app.manifest""#).expect("write manifest resource");
        let tool = std::env::var("WINDRES").unwrap_or_else(|_| "windres".into());
        let status = std::process::Command::new(tool)
            .arg("-I")
            .arg(manifest.parent().expect("manifest directory"))
            .arg("-i")
            .arg(script)
            .args(["-O", "coff", "-o"])
            .arg(&object)
            .status()
            .expect("start windres");
        assert!(status.success(), "compile Windows manifest");
        println!("cargo:rustc-link-arg={}", object.display());
        return;
    }
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
}
