//! Installing a plugin from the ZIP the stores hand out, `<id>.ulanziPlugin/manifest.json` or
//! `<id>.sdPlugin/manifest.json` inside, or from a package folder; and removing one installed in
//! the app's folder.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use super::manifest::{Manifest, Runtime};
use super::registry::{
    PACKAGE_SUFFIX, STREAM_DECK_SUFFIX, protocol_of, read_manifest, valid_plugin_id,
};

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error(
        "{}",
        tr!("plugins.install.notAPlugin")
    )]
    NotAPlugin,
    #[error(
        "{}",
        tr!("plugins.install.unsafePaths")
    )]
    UnsafePath,
    #[error("{}", tr!("plugins.install.tooLarge"))]
    TooLarge,
    #[error("{}", tr!("plugins.install.wrongPlugin"))]
    WrongPlugin,
    #[error(
        "{}",
        trf!("plugins.install.badManifest", reason = .0)
    )]
    BadManifest(String),
    #[error("{}", tr!("plugins.install.otherSystem"))]
    OtherSystem,
    #[error("{}", tr!("plugins.install.protected"))]
    Protected,
    #[error("{}", tr!("plugins.install.device"))]
    Device,
    #[error("{}", tr!("plugins.install.fileAccess"))]
    Io(#[from] io::Error),
    #[error("{}", trf!("plugins.install.damagedZip", reason = .0))]
    Zip(#[from] zip::result::ZipError),
}

/// Copies the package into `plugins`, replacing an older version of the same folder. Returns the
/// id of the plugin.
#[cfg(test)]
pub fn install(source: &Path, plugins: &Path) -> Result<String, InstallError> {
    install_checked(source, plugins, None, |_| {})
}

pub(super) fn install_checked(
    source: &Path,
    plugins: &Path,
    expected: Option<&str>,
    before_replace: impl FnOnce(&str),
) -> Result<String, InstallError> {
    fs::create_dir_all(plugins)?;
    let staging = tempfile_dir(plugins)?;
    let result = (|| {
        let package = if source.is_dir() {
            copy_package(source, &staging)?
        } else if let Some(inner) = packed_inside(source, &staging)? {
            unzip(&inner, &staging)?
        } else {
            unzip(source, &staging)?
        };
        if protected(&package) {
            return Err(InstallError::Protected);
        }
        let manifest =
            read_manifest(&package).map_err(|e| InstallError::BadManifest(e.to_string()))?;
        if manifest
            .device_namespace
            .as_deref()
            .is_some_and(|n| !n.trim().is_empty())
        {
            return Err(InstallError::Device);
        }
        if !valid_plugin_id(&manifest.uuid) {
            return Err(InstallError::BadManifest(trf!(
                "plugins.install.invalidId",
                id = format!("{:?}", manifest.uuid)
            )));
        }
        if expected.is_some_and(|id| id != manifest.uuid) {
            return Err(InstallError::WrongPlugin);
        }
        let name = package
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or(InstallError::NotAPlugin)?
            .to_owned();
        let protocol = protocol_of(&name).ok_or(InstallError::NotAPlugin)?;
        if !manifest.safe_entry_point(&package, protocol) {
            return Err(InstallError::UnsafePath);
        }
        // Manifests often list one system and run on any; what cannot run is a program built
        // only for another.
        if let Runtime::Native(code) = manifest.runtime(&package, protocol)
            && !super::launcher::runs_here(&code)
        {
            return Err(InstallError::OtherSystem);
        }
        let target = plugins.join(&name);
        if target.exists() && !read_manifest(&target).is_ok_and(|old| old.uuid == manifest.uuid) {
            return Err(InstallError::WrongPlugin);
        }
        // Windows holds the working directory open for the life of the plugin. Only stop a
        // running copy after the new package has passed every check, before the first rename.
        let copies = copies_of(&manifest.uuid, plugins);
        if !copies.is_empty() {
            before_replace(&manifest.uuid);
        }
        // Keep the old copies outside staging until the final rename succeeds.
        let mut backups = Vec::new();
        let replace = (|| -> io::Result<()> {
            for old in copies {
                let backup = plugins.join(format!(".previous-{}", uuid::Uuid::new_v4()));
                fs::rename(&old, &backup)?;
                backups.push((old, backup));
            }
            fs::rename(&package, &target)
        })();
        for (old, backup) in backups {
            if replace.is_err() {
                fs::rename(backup, old)?;
            } else if let Err(err) = fs::remove_dir_all(backup) {
                log::warn!("could not remove previous plugin copy: {err}");
            }
        }
        replace?;
        unquarantine(&target);
        Ok(manifest.uuid)
    })();
    let _ = fs::remove_dir_all(&staging);
    result
}

pub fn uninstall(dir: &Path, plugins: &Path) -> io::Result<()> {
    let climbs = dir.components().any(|c| {
        !matches!(
            c,
            Component::Normal(_) | Component::RootDir | Component::Prefix(_)
        )
    });
    if climbs || !dir.starts_with(plugins) || dir == plugins {
        return Err(io::Error::other(tr!("plugins.install.notRemovable")));
    }
    fs::remove_dir_all(dir)
}

/// Packages of the same plugin under another folder name, which a new version replaces.
fn copies_of(id: &str, plugins: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(plugins) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|dir| {
            dir.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| protocol_of(n).is_some())
                && read_manifest(dir).is_ok_and(|m| m.uuid == id)
        })
        .collect()
}

fn tempfile_dir(plugins: &Path) -> io::Result<PathBuf> {
    let dir = plugins.join(format!(".installing-{}", uuid::Uuid::new_v4().simple()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// A folder chosen by the user: the package itself, or a folder holding one.
fn copy_package(source: &Path, staging: &Path) -> Result<PathBuf, InstallError> {
    let package = if is_package(source) {
        source.to_path_buf()
    } else {
        fs::read_dir(source)?
            .flatten()
            .map(|e| e.path())
            .find(|p| is_package(p))
            .ok_or(InstallError::NotAPlugin)?
    };
    let target = staging.join(package.file_name().ok_or(InstallError::NotAPlugin)?);
    copy_dir(&package, &target, &mut Budget::default())?;
    Ok(target)
}

fn is_package(path: &Path) -> bool {
    path.is_dir()
        && path.join("manifest.json").is_file()
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| protocol_of(n).is_some())
}

const MAX_BYTES: u64 = 512 * 1024 * 1024;
const MAX_ENTRIES: usize = 32_768;

#[derive(Default)]
struct Budget {
    bytes: u64,
    entries: usize,
}

impl Budget {
    fn copy(&mut self, source: impl Read, target: &Path) -> Result<(), InstallError> {
        let mut output = File::create_new(target).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => InstallError::UnsafePath,
            _ => InstallError::Io(e),
        })?;
        let remaining = MAX_BYTES - self.bytes;
        let limit = if target
            .file_name()
            .is_some_and(|f| f.eq_ignore_ascii_case("manifest.json"))
        {
            remaining.min(super::manifest::MAX_MANIFEST)
        } else {
            remaining
        };
        let copied = io::copy(&mut source.take(limit + 1), &mut output)?;
        if copied > limit {
            return Err(InstallError::TooLarge);
        }
        self.bytes += copied;
        Ok(())
    }
}

fn copy_dir(from: &Path, to: &Path, budget: &mut Budget) -> Result<(), InstallError> {
    let metadata = from.symlink_metadata()?;
    if metadata.is_symlink() {
        return Err(InstallError::UnsafePath);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(InstallError::UnsafePath);
        }
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let path = entry.path();
        budget.entries += 1;
        if budget.entries > MAX_ENTRIES {
            return Err(InstallError::TooLarge);
        }
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_dir(&path, &target, budget)?;
        } else if kind.is_file() {
            budget.copy(File::open(&path)?, &target)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = entry.metadata()?.permissions().mode();
                fs::set_permissions(&target, fs::Permissions::from_mode(mode & 0o755 | 0o600))?;
            }
        } else {
            return Err(InstallError::UnsafePath);
        }
    }
    Ok(())
}

/// Some authors zip the `.streamDeckPlugin` file itself: that one, taken out, is the package.
fn packed_inside(source: &Path, staging: &Path) -> Result<Option<PathBuf>, InstallError> {
    let mut archive = zip::ZipArchive::new(File::open(source)?)?;
    if archive.len() > MAX_ENTRIES {
        return Err(InstallError::TooLarge);
    }
    let names: Vec<String> = archive
        .file_names()
        .flatten()
        .map(|n| n.into_owned())
        .filter(|n| !n.starts_with("__MACOSX/"))
        .collect();
    if names
        .iter()
        .any(|n| n.replace('\\', "/").ends_with("manifest.json"))
    {
        return Ok(None);
    }
    let packed: Vec<&String> = names
        .iter()
        .filter(|n| n.to_ascii_lowercase().ends_with(".streamdeckplugin"))
        .collect();
    let [inner] = packed[..] else {
        return Ok(None);
    };
    let target = staging.join("packed.zip");
    Budget::default().copy(archive.by_name(inner)?, &target)?;
    Ok(Some(target))
}

/// Every entry must sit under one package folder, without absolute paths or `..`. Leftovers of
/// macOS archiving are skipped. A ZIP holds the package folder, or (as some packages do) its
/// contents with the manifest at the top, which then go into a folder named after the plugin.
fn unzip(source: &Path, staging: &Path) -> Result<PathBuf, InstallError> {
    let mut archive = zip::ZipArchive::new(File::open(source)?)?;
    if archive.len() > MAX_ENTRIES {
        return Err(InstallError::TooLarge);
    }
    let mut budget = Budget::default();
    let flat = archive
        .file_names()
        .flatten()
        .any(|name| name.replace('\\', "/") == "manifest.json");
    let mut root: Option<String> = flat.then(|| FLAT_ROOT.to_owned());
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name()?.replace('\\', "/");
        if name.starts_with("__MACOSX/") || name.ends_with(".DS_Store") {
            continue;
        }
        let path = Path::new(&name);
        if entry.is_symlink()
            || name.split('/').any(|s| {
                s.contains(':') || (s != "." && s.ends_with([' ', '.'])) || s.contains('\0')
            })
            || path
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(InstallError::UnsafePath);
        }
        let target = if flat {
            staging.join(FLAT_ROOT).join(path)
        } else {
            let first = name.split('/').next().unwrap_or_default().to_owned();
            if protocol_of(&first).is_none() {
                return Err(InstallError::NotAPlugin);
            }
            match &root {
                Some(existing) if *existing != first => return Err(InstallError::UnsafePath),
                None => root = Some(first),
                _ => {}
            }
            staging.join(path)
        };
        if entry.is_dir() {
            fs::create_dir_all(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            budget.copy(&mut entry, &target)?;
            #[cfg(unix)]
            if let Some(mode) = entry.unix_mode() {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&target, fs::Permissions::from_mode(mode & 0o755 | 0o600))?;
            }
        }
    }
    let package = staging.join(root.ok_or(InstallError::NotAPlugin)?);
    if !package.join("manifest.json").is_file() {
        return Err(InstallError::NotAPlugin);
    }
    if !flat || protected(&package) {
        return Ok(package);
    }
    let manifest = read_manifest(&package).map_err(|e| InstallError::BadManifest(e.to_string()))?;
    if !valid_plugin_id(&manifest.uuid) {
        return Err(InstallError::BadManifest(trf!(
            "plugins.install.invalidId",
            id = format!("{:?}", manifest.uuid)
        )));
    }
    let suffix = if stream_deck(&manifest) {
        STREAM_DECK_SUFFIX
    } else {
        PACKAGE_SUFFIX
    };
    let named = staging.join(format!("{}{suffix}", manifest.uuid));
    fs::rename(&package, &named)?;
    Ok(named)
}

/// The Elgato Marketplace encrypts the files of its packages, which then only the Stream Deck can
/// read: their manifest starts with this mark instead of JSON.
fn protected(package: &Path) -> bool {
    let mut start = [0u8; 6];
    File::open(package.join("manifest.json"))
        .and_then(|mut f| io::Read::read_exact(&mut f, &mut start))
        .is_ok_and(|()| &start == b"ELGATO")
}

/// Only Stream Deck manifests have these, so a package without its folder can be told apart.
fn stream_deck(manifest: &Manifest) -> bool {
    !manifest.sdk_version.is_null()
        || !manifest.code_path_mac.trim().is_empty()
        || !manifest.code_path_win.trim().is_empty()
}

/// Where a ZIP without its package folder is unpacked before the folder gets its name.
const FLAT_ROOT: &str = "unpacked";

/// Files downloaded from the internet carry a quarantine mark that stops their programs.
fn unquarantine(dir: &Path) {
    if cfg!(target_os = "macos") {
        // The system's: a Python package can put another `xattr` first in the PATH.
        let _ = Command::new("/usr/bin/xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(dir)
            .stderr(std::process::Stdio::null())
            .status();
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use serde_json::json;
    use zip::write::{SimpleFileOptions, ZipWriter};

    use super::*;

    const FOLDER: &str = "com.a.b.c.ulanziPlugin";
    #[test]
    fn store_identity_and_entry_point_are_checked_before_replacement() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        install(&package(&dir.path().join("old"), "1.0.0"), &plugins).unwrap();
        let update = package(&dir.path().join("new"), "2.0.0");
        assert!(matches!(
            install_checked(&update, &plugins, Some("com.other.plugin"), |_| {
                panic!("a rejected update must leave the running plugin alone")
            }),
            Err(InstallError::WrongPlugin)
        ));
        for path in [
            "../other.js",
            "./../../other.py",
            "C:/outside.exe",
            ".//outside.js",
        ] {
            fs::write(
                update.join("manifest.json"),
                json!({"UUID":"com.a.b.c","Name":"P","CodePath":path}).to_string(),
            )
            .unwrap();
            assert!(
                matches!(install(&update, &plugins), Err(InstallError::UnsafePath)),
                "{path}"
            );
        }
        assert_eq!(version(&plugins), "1.0.0");
    }

    #[test]
    fn a_validated_update_releases_the_old_package_before_renaming_it() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        let old = package(&dir.path().join("old"), "1.0.0");
        let new = package(&dir.path().join("new"), "1.1.0");
        let id = install(&old, &plugins).unwrap();
        let mut stopped = false;
        install_checked(&new, &plugins, Some(&id), |running| {
            assert_eq!(running, id);
            assert_eq!(version(&plugins), "1.0.0");
            stopped = true;
        })
        .unwrap();
        assert!(stopped);
        assert_eq!(version(&plugins), "1.1.0");
    }

    #[test]
    fn actual_bytes_are_bounded_and_existing_files_cannot_be_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let mut budget = Budget {
            bytes: MAX_BYTES - 2,
            entries: 0,
        };
        let path = dir.path().join("file");
        budget.copy(&b"ok"[..], &path).unwrap();
        assert!(matches!(
            budget.copy(&b"x"[..], &path),
            Err(InstallError::UnsafePath)
        ));
        assert!(matches!(
            budget.copy(&b"x"[..], &dir.path().join("extra")),
            Err(InstallError::TooLarge)
        ));
        assert_eq!(fs::read(path).unwrap(), b"ok");
    }

    fn manifest(id: &str, version: &str) -> String {
        json!({ "UUID": id, "Name": "P", "Version": version }).to_string()
    }

    fn zip(dir: &Path, entries: &[(&str, &str)]) -> PathBuf {
        let path = dir.join("plugin.zip");
        let mut zip = ZipWriter::new(File::create(&path).unwrap());
        for (name, content) in entries {
            if name.ends_with('/') {
                zip.add_directory(*name, SimpleFileOptions::default())
                    .unwrap();
            } else {
                zip.start_file(*name, SimpleFileOptions::default()).unwrap();
                zip.write_all(content.as_bytes()).unwrap();
            }
        }
        zip.finish().unwrap();
        path
    }

    fn package(parent: &Path, version: &str) -> PathBuf {
        let dir = parent.join(FOLDER);
        fs::create_dir_all(dir.join("images")).unwrap();
        fs::write(dir.join("manifest.json"), manifest("com.a.b.c", version)).unwrap();
        fs::write(dir.join("images/icon.svg"), "<svg/>").unwrap();
        dir
    }

    fn version(plugins: &Path) -> String {
        Manifest::read(&plugins.join(FOLDER)).unwrap().version
    }

    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_zip_without_its_folder_gets_one_named_after_the_plugin() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        let source = zip(
            dir.path(),
            &[
                ("manifest.json", &manifest("com.flat.plugin", "1.0.0")),
                ("images/", ""),
                ("images/icon.svg", "<svg/>"),
                ("__MACOSX/._manifest.json", "junk"),
            ],
        );
        assert_eq!(install(&source, &plugins).unwrap(), "com.flat.plugin");
        assert_eq!(
            entries(&plugins),
            vec!["com.flat.plugin.ulanziPlugin".to_owned()]
        );
        assert!(
            plugins
                .join("com.flat.plugin.ulanziPlugin/images/icon.svg")
                .is_file()
        );
        let escaping = zip(
            dir.path(),
            &[
                ("manifest.json", &manifest("com.flat.plugin", "1.0.0")),
                ("../evil", "x"),
            ],
        );
        assert!(matches!(
            install(&escaping, &plugins),
            Err(InstallError::UnsafePath)
        ));
    }

    #[test]
    fn a_new_version_under_another_folder_replaces_the_old_one() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        install(&package(&dir.path().join("old"), "1.0.0"), &plugins).unwrap();
        let renamed = dir.path().join("new/com.a.b.renamed.ulanziPlugin");
        fs::create_dir_all(&renamed).unwrap();
        fs::write(
            renamed.join("manifest.json"),
            manifest("com.a.b.c", "2.0.0"),
        )
        .unwrap();
        assert_eq!(install(&renamed, &plugins).unwrap(), "com.a.b.c");
        assert_eq!(
            entries(&plugins),
            vec!["com.a.b.renamed.ulanziPlugin".to_owned()]
        );
    }

    #[test]
    fn installs_a_package_folder_or_a_folder_holding_one() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        let source = package(&dir.path().join("download"), "1.0.0");
        assert_eq!(install(&source, &plugins).unwrap(), "com.a.b.c");
        assert_eq!(entries(&plugins), vec![FOLDER.to_owned()]);
        assert!(plugins.join(FOLDER).join("images/icon.svg").is_file());

        fs::remove_dir_all(&plugins).unwrap();
        assert_eq!(
            install(&dir.path().join("download"), &plugins).unwrap(),
            "com.a.b.c"
        );
        assert_eq!(entries(&plugins), vec![FOLDER.to_owned()]);
        assert!(
            source.join("manifest.json").is_file(),
            "the source is copied, not moved"
        );
    }

    #[test]
    fn installs_a_zip_skipping_macos_leftovers() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        let manifest = manifest("com.a.b.c", "1.0.0");
        let source = zip(
            dir.path(),
            &[
                ("__MACOSX/", ""),
                ("__MACOSX/._manifest.json", "junk"),
                ("com.a.b.c.ulanziPlugin/", ""),
                ("com.a.b.c.ulanziPlugin/.DS_Store", "junk"),
                ("com.a.b.c.ulanziPlugin/manifest.json", &manifest),
                ("com.a.b.c.ulanziPlugin/plugin/app.js", "console.log(1)"),
            ],
        );
        assert_eq!(install(&source, &plugins).unwrap(), "com.a.b.c");
        assert_eq!(entries(&plugins), vec![FOLDER.to_owned()]);
        assert_eq!(
            entries(&plugins.join(FOLDER)),
            vec!["manifest.json".to_owned(), "plugin".to_owned()]
        );
        assert_eq!(
            fs::read_to_string(plugins.join(FOLDER).join("plugin/app.js")).unwrap(),
            "console.log(1)"
        );
    }

    #[test]
    fn a_new_version_replaces_the_old_one() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        let old = package(&dir.path().join("old"), "1.0.0");
        fs::write(old.join("old.txt"), "old").unwrap();
        install(&old, &plugins).unwrap();
        let manifest = manifest("com.a.b.c", "2.0.0");
        let new = zip(
            dir.path(),
            &[("com.a.b.c.ulanziPlugin/manifest.json", &manifest)],
        );
        install(&new, &plugins).unwrap();
        assert_eq!(version(&plugins), "2.0.0");
        assert!(!plugins.join(FOLDER).join("old.txt").exists());
        assert_eq!(entries(&plugins), vec![FOLDER.to_owned()]);
    }

    #[test]
    fn refuses_zips_that_leave_the_package() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        let manifest = manifest("com.a.b.c", "1.0.0");
        let cases: [&[(&str, &str)]; 3] = [
            &[
                ("com.a.b.c.ulanziPlugin/manifest.json", &manifest),
                ("com.a.b.c.ulanziPlugin/../evil.txt", "x"),
            ],
            &[
                ("com.a.b.c.ulanziPlugin/manifest.json", &manifest),
                ("/tmp/evil.txt", "x"),
            ],
            &[
                ("com.a.b.c.ulanziPlugin/manifest.json", &manifest),
                ("other.ulanziPlugin/manifest.json", &manifest),
            ],
        ];
        for entries_of_zip in cases {
            let source = zip(dir.path(), entries_of_zip);
            assert!(
                matches!(install(&source, &plugins), Err(InstallError::UnsafePath)),
                "{entries_of_zip:?}"
            );
        }
        assert!(!dir.path().join("evil.txt").exists());
        assert!(entries(&plugins).is_empty(), "nothing is left behind");
    }

    #[test]
    fn refuses_what_is_not_a_plugin() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        let manifest = manifest("com.a.b.c", "1.0.0");
        let no_manifest = zip(dir.path(), &[("com.a.b.c.ulanziPlugin/readme.txt", "x")]);
        assert!(matches!(
            install(&no_manifest, &plugins),
            Err(InstallError::NotAPlugin)
        ));
        let other_folder = zip(dir.path(), &[("folder/manifest.json", &manifest)]);
        assert!(matches!(
            install(&other_folder, &plugins),
            Err(InstallError::NotAPlugin)
        ));
        let empty = zip(dir.path(), &[]);
        assert!(matches!(
            install(&empty, &plugins),
            Err(InstallError::NotAPlugin)
        ));
        let not_zip = dir.path().join("plugin.zip");
        fs::write(&not_zip, "not a zip").unwrap();
        assert!(matches!(
            install(&not_zip, &plugins),
            Err(InstallError::Zip(_))
        ));
        let folder = dir.path().join("nothing");
        fs::create_dir_all(folder.join("x.ulanziPlugin")).unwrap();
        assert!(matches!(
            install(&folder, &plugins),
            Err(InstallError::NotAPlugin)
        ));
        assert!(entries(&plugins).is_empty());
    }

    #[test]
    fn refuses_bad_manifests_and_keeps_the_installed_version() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        install(&package(&dir.path().join("good"), "1.0.0"), &plugins).unwrap();
        let short = manifest("com a", "2.0.0");
        let bad_id = zip(
            dir.path(),
            &[("com.a.b.c.ulanziPlugin/manifest.json", &short)],
        );
        assert!(matches!(
            install(&bad_id, &plugins),
            Err(InstallError::BadManifest(_))
        ));
        let broken = zip(dir.path(), &[("com.a.b.c.ulanziPlugin/manifest.json", "{")]);
        assert!(matches!(
            install(&broken, &plugins),
            Err(InstallError::BadManifest(_))
        ));
        assert_eq!(version(&plugins), "1.0.0");
        assert_eq!(entries(&plugins), vec![FOLDER.to_owned()]);
    }

    #[test]
    fn uninstalls_only_inside_the_plugins_folder() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        install(&package(&dir.path().join("src"), "1.0.0"), &plugins).unwrap();
        let elsewhere = dir.path().join("src").join(FOLDER);
        assert!(uninstall(&elsewhere, &plugins).is_err());
        assert!(elsewhere.is_dir());
        assert!(uninstall(&plugins, &plugins).is_err());
        assert!(plugins.is_dir());
        uninstall(&plugins.join(FOLDER), &plugins).unwrap();
        assert!(entries(&plugins).is_empty());
    }

    #[test]
    fn uninstall_refuses_paths_that_climb_out() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        fs::create_dir_all(&plugins).unwrap();
        let victim = dir.path().join("victim");
        fs::create_dir_all(&victim).unwrap();
        assert!(uninstall(&plugins.join("../victim"), &plugins).is_err());
        assert!(victim.is_dir());
    }

    #[test]
    fn installs_stream_deck_packages_and_replaces_other_versions_of_the_plugin() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        install(&package(&dir.path().join("old"), "1.0.0"), &plugins).unwrap();
        let stream_dock =
            json!({ "Version": "2.0.0", "Actions": [{ "UUID": "com.a.b.c.act" }] }).to_string();
        let source = zip(
            dir.path(),
            &[
                ("com.a.b.c.sdPlugin/", ""),
                ("com.a.b.c.sdPlugin/manifest.json", &stream_dock),
            ],
        );
        assert_eq!(install(&source, &plugins).unwrap(), "com.a.b.c");
        assert_eq!(
            entries(&plugins),
            vec!["com.a.b.c.sdPlugin".to_owned()],
            "the Ulanzi package of the same plugin goes"
        );

        let flat = zip(
            dir.path(),
            &[(
                "manifest.json",
                &json!({ "SDKVersion": 2, "Actions": [{ "UUID": "com.flat.sd.act" }] }).to_string(),
            )],
        );
        assert_eq!(install(&flat, &plugins).unwrap(), "com.flat.sd");
        assert!(plugins.join("com.flat.sd.sdPlugin/manifest.json").is_file());
    }

    #[test]
    fn a_program_for_another_system_is_not_installed() {
        let dir = tempfile::tempdir().unwrap();
        let program = if cfg!(target_os = "windows") {
            "plugin/run"
        } else {
            "plugin/run.exe"
        };
        let manifest =
            json!({ "UUID": "com.a.b", "Name": "P", "SDKVersion": 2, "CodePath": program })
                .to_string();
        let package = zip(
            dir.path(),
            &[
                ("com.a.b.sdPlugin/manifest.json", &manifest),
                (&format!("com.a.b.sdPlugin/{program}"), "x"),
            ],
        );
        let plugins = dir.path().join("plugins");
        assert!(matches!(
            install(&package, &plugins),
            Err(InstallError::OtherSystem)
        ));
        let script =
            json!({ "UUID": "com.a.b", "Name": "P", "SDKVersion": 2, "CodePath": "plugin/index.js", "OS": [{ "Platform": "windows" }] }).to_string();
        let package = zip(
            dir.path(),
            &[
                ("com.a.b.sdPlugin/manifest.json", &script),
                ("com.a.b.sdPlugin/plugin/index.js", "x"),
            ],
        );
        assert_eq!(
            install(&package, &plugins).unwrap(),
            "com.a.b",
            "scripts run anywhere, whatever systems the manifest lists"
        );
    }

    #[test]
    fn packages_the_marketplace_encrypted_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let package = zip(
            dir.path(),
            &[
                (
                    "com.a.b.sdPlugin/manifest.json",
                    "ELGATO\u{1}\u{2}encrypted",
                ),
                ("com.a.b.sdPlugin/bin/plugin.js", "encrypted"),
            ],
        );
        let plugins = dir.path().join("plugins");
        assert!(matches!(
            install(&package, &plugins),
            Err(InstallError::Protected)
        ));
        let flat = zip(dir.path(), &[("manifest.json", "ELGATO\u{1}")]);
        assert!(matches!(
            install(&flat, &plugins),
            Err(InstallError::Protected)
        ));
        assert!(!plugins.join("com.a.b.sdPlugin").exists());
    }

    #[test]
    fn plugins_that_drive_devices_of_their_own_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = json!({ "UUID": "com.a.dev", "Name": "Dock", "SDKVersion": 2, "DeviceNamespace": "e9", "CodePath": "run.js" }).to_string();
        let package = zip(
            dir.path(),
            &[("com.a.dev.sdPlugin/manifest.json", &manifest)],
        );
        assert!(matches!(
            install(&package, &dir.path().join("plugins")),
            Err(InstallError::Device)
        ));
    }

    #[test]
    fn a_zip_holding_the_package_file_installs_what_it_holds() {
        let dir = tempfile::tempdir().unwrap();
        let manifest =
            json!({ "UUID": "com.a.inner", "Name": "P", "SDKVersion": 2, "CodePath": "app.js" })
                .to_string();
        let inner = zip(
            dir.path(),
            &[("com.a.inner.sdPlugin/manifest.json", &manifest)],
        );
        let inner = fs::read(inner).unwrap();
        let outer = dir.path().join("outer.zip");
        let mut writer = ZipWriter::new(File::create(&outer).unwrap());
        writer
            .start_file(
                "com.a.inner.v1.streamDeckPlugin",
                SimpleFileOptions::default(),
            )
            .unwrap();
        writer.write_all(&inner).unwrap();
        writer.finish().unwrap();
        assert_eq!(
            install(&outer, &dir.path().join("plugins")).unwrap(),
            "com.a.inner"
        );
    }
}
