//! Desktop-only YAML storage. Tauri command registration and frontend migration live outside this module.

use anyhow::{anyhow, bail, Context, Result};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value as JsonValue;
use serde_yaml::{Mapping, Value as YamlValue};
use std::{
    collections::{BTreeMap, HashMap},
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::Mutex,
};
use tempfile::Builder;

const CONFIG_FILE: &str = "config.yml";
const PRESETS_FILE: &str = "presets.yml";
const LEGACY_PRESETS_FILE: &str = "presets.json";
const LEGACY_RPE_FILE: &str = "rpe_path.txt";
const FILE_LOGGING_KEY: &str = "fileLogging";
const LOG_LIMIT_KEY: &str = "logLimitKb";
const RPE_PATH_KEY: &str = "rpePath";
const SETTINGS_IMPORTED_KEY: &str = "_legacySettingsImported";
#[cfg(any(target_os = "linux", target_os = "macos"))]
const APP_IDENTIFIER: &str = "com.cnmdbook.phi.tkc"; // tauri.conf.json

// Serialize each file's read/modify/write operations, including initial migrations.
static CONFIG_LOCK: Mutex<()> = Mutex::new(());
static PRESETS_LOCK: Mutex<()> = Mutex::new(());

pub(crate) type Settings = BTreeMap<String, JsonValue>;

pub(crate) fn config_dir() -> Result<PathBuf> {
    #[cfg(target_os = "windows")]
    return executable_dir().context("Could not locate the Phi-TKC config directory");
    #[cfg(target_os = "linux")]
    return xdg_user_dir(std::env::var_os("XDG_CONFIG_HOME"), ".config", home_dir)
        .context("Could not locate the Phi-TKC config directory");
    #[cfg(target_os = "macos")]
    return Ok(home_dir()?
        .join("Library/Application Support")
        .join(APP_IDENTIFIER));
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    bail!("Desktop YAML storage is not supported on this platform");
}

pub(crate) fn log_dir() -> io::Result<PathBuf> {
    #[cfg(target_os = "windows")]
    return executable_dir();
    #[cfg(target_os = "linux")]
    return xdg_user_dir(std::env::var_os("XDG_STATE_HOME"), ".local/state", home_dir);
    #[cfg(target_os = "macos")]
    return Ok(home_dir()?.join("Library/Logs").join(APP_IDENTIFIER));
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Desktop logging is not supported",
    ))
}

#[cfg(target_os = "windows")]
fn executable_dir() -> io::Result<PathBuf> {
    std::env::current_exe()?
        .parent()
        .map(Path::to_owned)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Phi-TKC executable has no parent directory",
            )
        })
}

#[cfg(target_os = "linux")]
fn xdg_user_dir(
    value: Option<std::ffi::OsString>,
    home_default: &str,
    home: impl FnOnce() -> io::Result<PathBuf>,
) -> io::Result<PathBuf> {
    let base = match value.map(PathBuf::from) {
        Some(path) if path.is_absolute() => path,
        _ => home()?.join(home_default),
    };
    Ok(base.join(APP_IDENTIFIER))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn home_dir() -> io::Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not an absolute path"))
}

fn with_config<T>(operation: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    let _lock = CONFIG_LOCK
        .lock()
        .map_err(|_| anyhow!("Desktop settings lock poisoned"))?;
    operation(&config_dir()?.join(CONFIG_FILE))
}

fn with_presets<T>(operation: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    let _lock = PRESETS_LOCK
        .lock()
        .map_err(|_| anyhow!("Desktop presets lock poisoned"))?;
    operation(&config_dir()?.join(PRESETS_FILE))
}

fn yaml_key(key: &str) -> YamlValue {
    YamlValue::String(key.to_owned())
}

fn open_document(path: &Path) -> Result<Option<File>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).with_context(|| format!("Could not inspect {}", path.display()))
        }
    };
    // Do not overwrite a symlink on commit or block when reading a special file.
    if !metadata.is_file() {
        bail!("Expected a regular file at {}", path.display());
    }
    File::open(path)
        .with_context(|| format!("Could not open {}", path.display()))
        .map(Some)
}

fn read_yaml_map(path: &Path) -> Result<Option<Mapping>> {
    let Some(file) = open_document(path)? else {
        return Ok(None);
    };
    // Decode as a value first: a blank/null document is not the same as an empty map.
    match serde_yaml::from_reader(file)
        .with_context(|| format!("Invalid YAML in {}", path.display()))?
    {
        YamlValue::Mapping(map) => Ok(Some(map)),
        _ => bail!("Expected a YAML mapping in {}", path.display()),
    }
}

fn write_yaml_map(path: &Path, map: &Mapping, replace: bool) -> Result<()> {
    (|| -> Result<()> {
        let parent = path.parent().context("Missing parent directory")?;
        fs::create_dir_all(parent)?;
        let mut temp = Builder::new().prefix(".phi-tkc-").tempfile_in(parent)?;
        serde_yaml::to_writer(temp.as_file_mut(), map)?;
        temp.as_file().sync_all()?;
        // Same-directory rename on Unix; tempfile uses MoveFileExW with replacement
        // on Windows. Never delete the destination as a fallback (e.g. if it is locked).
        if replace {
            temp.persist(path).map_err(|error| error.error)?;
        } else {
            temp.persist_noclobber(path).map_err(|error| error.error)?;
        }
        Ok(())
    })()
    .with_context(|| format!("Could not save {}", path.display()))
}

fn reserved_setting(key: &str) -> bool {
    matches!(
        key,
        FILE_LOGGING_KEY | LOG_LIMIT_KEY | RPE_PATH_KEY | SETTINGS_IMPORTED_KEY
    )
}

fn ensure_frontend_key(key: &str) -> Result<()> {
    if key.is_empty() || reserved_setting(key) {
        bail!("Not a frontend setting: {key:?}");
    }
    Ok(())
}

fn read_config(path: &Path) -> Result<Option<Mapping>> {
    let Some(map) = read_yaml_map(path)? else {
        return Ok(None);
    };
    for key in [SETTINGS_IMPORTED_KEY, FILE_LOGGING_KEY] {
        if map.get(yaml_key(key)).is_some_and(|value| !value.is_bool()) {
            bail!("Expected a boolean for {key} in {}", path.display());
        }
    }
    if map
        .get(yaml_key(RPE_PATH_KEY))
        .is_some_and(|value| !value.is_null() && !value.is_string())
    {
        bail!(
            "Expected a path or null for {RPE_PATH_KEY} in {}",
            path.display()
        );
    }
    Ok(Some(map))
}

fn load_settings_at(path: &Path, legacy: Option<Settings>) -> Result<Settings> {
    let loaded = read_config(path)?;
    let replace = loaded.is_some();
    let mut config = loaded.unwrap_or_default();
    let migration_key = yaml_key(SETTINGS_IMPORTED_KEY);
    if let Some(legacy) =
        legacy.filter(|_| config.get(&migration_key) != Some(&YamlValue::Bool(true)))
    {
        for (key, value) in legacy {
            ensure_frontend_key(&key)?;
            let key = yaml_key(&key);
            if !config.contains_key(&key) {
                config.insert(key, serde_yaml::to_value(value)?);
            }
        }
        // Record this even for an empty migration, so deleted preferences never resurrect.
        config.insert(migration_key, YamlValue::Bool(true));
        write_yaml_map(path, &config, replace)?;
    }
    // YAML-only extension values and non-string keys stay on disk even if JSON IPC cannot carry them.
    Ok(config
        .into_iter()
        .filter_map(|(key, value)| {
            let YamlValue::String(key) = key else {
                return None;
            };
            if reserved_setting(&key) {
                return None;
            }
            serde_json::to_value(value).ok().map(|value| (key, value))
        })
        .collect())
}

pub(crate) fn load_settings(legacy: Option<Settings>) -> Result<Settings> {
    with_config(|path| load_settings_at(path, legacy))
}

fn update_config_at(path: &Path, update: impl FnOnce(&mut Mapping)) -> Result<()> {
    let loaded = read_config(path)?;
    let mut config = loaded.clone().unwrap_or_default();
    update(&mut config);
    if loaded.as_ref() != Some(&config) && (loaded.is_some() || !config.is_empty()) {
        write_yaml_map(path, &config, loaded.is_some())?;
    }
    Ok(())
}

fn write_settings_at(path: &Path, changes: BTreeMap<String, Option<JsonValue>>) -> Result<()> {
    let changes = changes
        .into_iter()
        .map(|(key, value)| {
            ensure_frontend_key(&key)?;
            Ok((key, value.map(serde_yaml::to_value).transpose()?))
        })
        .collect::<Result<Vec<_>>>()?;
    update_config_at(path, |config| {
        for (key, value) in changes {
            let yaml_key = yaml_key(&key);
            match value {
                Some(value) => {
                    // Older UIs editing known options must retain newer nested render options.
                    if key == "defaultRenderConfig" {
                        if let Some(original) = config.get_mut(&yaml_key) {
                            overlay_yaml(original, value);
                            continue;
                        }
                    }
                    config.insert(yaml_key, value);
                }
                None => {
                    config.remove(yaml_key);
                }
            }
        }
    })
}

pub(crate) fn write_settings(changes: BTreeMap<String, Option<JsonValue>>) -> Result<()> {
    with_config(|path| write_settings_at(path, changes))
}

fn file_logging_enabled_at(path: &Path) -> Result<bool> {
    Ok(read_config(path)?
        .and_then(|config| {
            config
                .get(yaml_key(FILE_LOGGING_KEY))
                .and_then(YamlValue::as_bool)
        })
        .unwrap_or(false))
}

pub(crate) fn file_logging_enabled() -> Result<bool> {
    with_config(file_logging_enabled_at)
}

pub(crate) fn log_limit_kb() -> Result<u32> {
    with_config(|path| {
        let config = read_config(path)?;
        let Some(value) = config
            .as_ref()
            .and_then(|map| map.get(yaml_key(LOG_LIMIT_KEY)))
        else {
            return Ok(crate::log_limit::DEFAULT_KB);
        };
        let kb = value
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .context("logLimitKb must be a whole number")?;
        Ok(crate::log_limit::validate_kb(kb)?)
    })
}

pub(crate) fn set_log_limit_kb(kb: u32) -> Result<()> {
    let kb = crate::log_limit::validate_kb(kb)?;
    with_config(|path| {
        update_config_at(path, |config| {
            config.insert(yaml_key(LOG_LIMIT_KEY), YamlValue::Number(kb.into()));
        })
    })
}

fn set_file_logging_at(path: &Path, enabled: bool) -> Result<()> {
    update_config_at(path, |config| {
        config.insert(yaml_key(FILE_LOGGING_KEY), YamlValue::Bool(enabled));
    })
}

pub(crate) fn set_file_logging(enabled: bool) -> Result<()> {
    with_config(|path| set_file_logging_at(path, enabled))
}

fn load_rpe_path_at(path: &Path, legacy_dir: &Path) -> Result<Option<PathBuf>> {
    let loaded = read_config(path)?;
    let replace = loaded.is_some();
    let mut config = loaded.unwrap_or_default();
    let key = yaml_key(RPE_PATH_KEY);
    if let Some(value) = config.get(&key) {
        return Ok(value.as_str().map(PathBuf::from));
    }
    let legacy = legacy_dir.join(LEGACY_RPE_FILE);
    let Some(mut file) = open_document(&legacy)? else {
        return Ok(None);
    };
    let mut value = String::new();
    file.read_to_string(&mut value)
        .with_context(|| format!("Could not read {}", legacy.display()))?;
    let migrated = (!value.is_empty()).then(|| PathBuf::from(&value));
    config.insert(
        key,
        if migrated.is_some() {
            YamlValue::String(value)
        } else {
            YamlValue::Null
        },
    );
    write_yaml_map(path, &config, replace)?;
    Ok(migrated)
}

pub(crate) fn load_rpe_path(legacy_dir: &Path) -> Result<Option<PathBuf>> {
    with_config(|path| load_rpe_path_at(path, legacy_dir))
}

fn set_rpe_path_at(config: &Path, path: Option<&Path>) -> Result<()> {
    let value = match path {
        Some(path) => YamlValue::String(
            path.to_str()
                .context("RPE path is not valid Unicode")?
                .to_owned(),
        ),
        // Null explicitly clears the preference without re-importing rpe_path.txt later.
        None => YamlValue::Null,
    };
    update_config_at(config, |map| {
        map.insert(yaml_key(RPE_PATH_KEY), value);
    })
}

pub(crate) fn set_rpe_path(path: Option<&Path>) -> Result<()> {
    with_config(|config| set_rpe_path_at(config, path))
}

fn read_legacy_presets(path: &Path) -> Result<Option<Mapping>> {
    let Some(file) = open_document(path)? else {
        return Ok(None);
    };
    // Decode raw JSON, not RenderConfig, so old or future fields survive migration. Using a
    // YAML value here also rejects duplicate keys instead of silently dropping one value.
    match serde_json::from_reader(io::BufReader::new(file))
        .with_context(|| format!("Invalid legacy presets in {}", path.display()))?
    {
        YamlValue::Mapping(map) => Ok(Some(map)),
        _ => bail!("Expected a preset name mapping in {}", path.display()),
    }
}

fn decode_presets<T: DeserializeOwned>(
    document: &Mapping,
    path: &Path,
) -> Result<HashMap<String, T>> {
    let mut presets = HashMap::with_capacity(document.len());
    for (name, config) in document {
        let name = name
            .as_str()
            .with_context(|| format!("Expected a string preset name in {}", path.display()))?;
        if !config.is_mapping() {
            bail!(
                "Expected a mapping for preset {name:?} in {}",
                path.display()
            );
        }
        let config = serde_yaml::from_value(config.clone())
            .with_context(|| format!("Invalid preset {name:?} in {}", path.display()))?;
        presets.insert(name.to_owned(), config);
    }
    Ok(presets)
}

// Use existing YAML, or read (but do not yet copy) legacy JSON. The caller validates
// through the usual RenderConfig before anything is written.
fn read_presets(path: &Path, legacy: &Path) -> Result<(Mapping, bool, bool)> {
    if let Some(document) = read_yaml_map(path)? {
        return Ok((document, true, false));
    }
    if let Some(document) = read_legacy_presets(legacy)? {
        return Ok((document, false, true));
    }
    Ok((Mapping::new(), false, false))
}

fn load_presets_at<T: DeserializeOwned>(path: &Path, legacy: &Path) -> Result<HashMap<String, T>> {
    let (document, _, migrate) = read_presets(path, legacy)?;
    let presets = decode_presets(&document, if migrate { legacy } else { path })?;
    if migrate {
        write_yaml_map(path, &document, false)?;
    }
    Ok(presets)
}

pub(crate) fn load_presets<T: DeserializeOwned>(legacy_dir: &Path) -> Result<HashMap<String, T>> {
    with_presets(|path| load_presets_at(path, &legacy_dir.join(LEGACY_PRESETS_FILE)))
}

fn overlay_yaml(original: &mut YamlValue, update: YamlValue) {
    match (original, update) {
        (YamlValue::Mapping(original), YamlValue::Mapping(update)) => {
            for (key, value) in update {
                if let Some(old) = original.get_mut(&key) {
                    overlay_yaml(old, value);
                } else {
                    original.insert(key, value);
                }
            }
        }
        (original, update) => *original = update,
    }
}

fn update_presets_at<T: DeserializeOwned + Serialize>(
    path: &Path,
    legacy: &Path,
    update: impl FnOnce(&mut HashMap<String, T>) -> Result<()>,
) -> Result<()> {
    let (mut document, replace, migrate) = read_presets(path, legacy)?;
    let mut presets = decode_presets(&document, if migrate { legacy } else { path })?;
    let before = serde_yaml::to_value(&presets)?;
    update(&mut presets)?;
    let after = serde_yaml::to_value(&presets)?;
    if before != after {
        document.retain(|key, _| key.as_str().is_some_and(|name| presets.contains_key(name)));
        // Only touch edited entries; a typed round trip would strip fields unknown to RenderConfig.
        for (name, value) in after
            .as_mapping()
            .context("Expected a serialized preset mapping")?
        {
            if before.get(name) != Some(value) {
                if !value.is_mapping() {
                    bail!("Expected a mapping for preset {name:?}");
                }
                if let Some(old) = document.get_mut(name) {
                    overlay_yaml(old, value.clone());
                } else {
                    document.insert(name.clone(), value.clone());
                }
            }
        }
    }
    if migrate || before != after {
        write_yaml_map(path, &document, replace)?;
    }
    Ok(())
}

pub(crate) fn update_presets<T: DeserializeOwned + Serialize>(
    legacy_dir: &Path,
    update: impl FnOnce(&mut HashMap<String, T>) -> Result<()>,
) -> Result<()> {
    with_presets(|path| update_presets_at(path, &legacy_dir.join(LEGACY_PRESETS_FILE), update))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use serde_json::json;
    use tempfile::tempdir;

    #[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    enum Playback {
        Normal,
    }

    #[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
    struct Preset {
        fps: u32,
        playback: Playback,
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn xdg_config_and_state_use_distinct_dirs_and_ignore_relative_overrides() -> Result<()> {
        let user_home = || Ok(PathBuf::from("/home/user"));
        assert_eq!(
            xdg_user_dir(Some("/state/override".into()), ".local/state", || panic!(
                "no HOME needed"
            ))?,
            Path::new("/state/override/com.cnmdbook.phi.tkc")
        );
        for env_value in [None, Some("".into()), Some("relative".into())] {
            assert_eq!(
                xdg_user_dir(env_value.clone(), ".local/state", user_home)?,
                Path::new("/home/user/.local/state/com.cnmdbook.phi.tkc")
            );
            assert_eq!(
                xdg_user_dir(env_value, ".config", user_home)?,
                Path::new("/home/user/.config/com.cnmdbook.phi.tkc")
            );
        }
        Ok(())
    }

    #[test]
    fn missing_documents_return_defaults_without_creating_files() -> Result<()> {
        let dir = tempdir()?;
        let config = dir.path().join(CONFIG_FILE);
        let presets = dir.path().join(PRESETS_FILE);
        assert!(load_settings_at(&config, None)?.is_empty());
        assert!(!file_logging_enabled_at(&config)?);
        assert_eq!(load_rpe_path_at(&config, dir.path())?, None);
        assert!(
            load_presets_at::<Preset>(&presets, &dir.path().join(LEGACY_PRESETS_FILE))?.is_empty()
        );
        assert_eq!(fs::read_dir(dir.path())?.count(), 0);
        Ok(())
    }

    #[test]
    fn settings_migrate_once_after_logging_write_and_preserve_unknown_keys() -> Result<()> {
        let dir = tempdir()?;
        let config = dir.path().join(CONFIG_FILE);
        fs::write(&config, "locale: zh-CN\nfuture:\n  [complex, key]: value\n")?;
        let future = read_config(&config)?.unwrap().remove(yaml_key("future"));
        set_file_logging_at(&config, true)?;
        let legacy = BTreeMap::from([
            ("locale".into(), json!("old-locale")),
            ("serverPort".into(), json!(6787)),
            (
                "defaultRenderConfig".into(),
                json!({"fps": 30, "extra": {"future": [1, 2]}}),
            ),
        ]);
        let loaded = load_settings_at(&config, Some(legacy.clone()))?;
        assert_eq!(loaded["locale"], "zh-CN");
        assert_eq!(loaded["serverPort"], 6787);
        assert!(!loaded.contains_key(FILE_LOGGING_KEY));
        assert!(file_logging_enabled_at(&config)?);

        write_settings_at(
            &config,
            BTreeMap::from([
                ("serverPort".into(), None),
                ("defaultRenderConfig".into(), Some(json!({"fps": 60}))),
            ]),
        )?;
        let loaded = load_settings_at(&config, Some(legacy))?;
        assert!(!loaded.contains_key("serverPort"));
        assert_eq!(
            loaded["defaultRenderConfig"],
            json!({"fps": 60, "extra": {"future": [1, 2]}})
        );
        let disk = read_config(&config)?.unwrap();
        assert_eq!(disk.get(yaml_key("future")), future.as_ref());
        assert_eq!(
            disk.get(yaml_key(FILE_LOGGING_KEY)),
            Some(&YamlValue::Bool(true))
        );
        Ok(())
    }

    #[test]
    fn settings_batch_rejects_reserved_keys_without_partial_writes() -> Result<()> {
        let dir = tempdir()?;
        let config = dir.path().join(CONFIG_FILE);
        let original = "bgColor: old\nfileLogging: false\n";
        fs::write(&config, original)?;
        let changes = BTreeMap::from([
            ("bgColor".into(), Some(json!("new"))),
            (FILE_LOGGING_KEY.into(), Some(json!(true))),
        ]);
        assert!(write_settings_at(&config, changes).is_err());
        assert_eq!(fs::read_to_string(&config)?, original);
        Ok(())
    }

    #[test]
    fn corrupt_settings_are_never_overwritten() -> Result<()> {
        let dir = tempdir()?;
        let config = dir.path().join(CONFIG_FILE);
        for invalid in [
            "",
            "[",
            "[]",
            "locale: one\nlocale: two\n",
            "fileLogging: 'true'\n",
        ] {
            fs::write(&config, invalid)?;
            assert!(
                load_settings_at(&config, Some(Settings::new())).is_err(),
                "{invalid:?}"
            );
            assert!(set_file_logging_at(&config, true).is_err());
            assert_eq!(fs::read_to_string(&config)?, invalid);
        }
        Ok(())
    }

    #[test]
    fn rpe_path_migrates_and_explicit_unset_does_not_revive_legacy() -> Result<()> {
        let dir = tempdir()?;
        let config = dir.path().join(CONFIG_FILE);
        let legacy = dir.path().join(LEGACY_RPE_FILE);
        fs::write(&legacy, "C:\\PhiEdit\\测试")?;
        assert_eq!(
            load_rpe_path_at(&config, dir.path())?,
            Some(PathBuf::from("C:\\PhiEdit\\测试"))
        );
        set_rpe_path_at(&config, None)?;
        assert_eq!(load_rpe_path_at(&config, dir.path())?, None);
        assert_eq!(fs::read_to_string(&legacy)?, "C:\\PhiEdit\\测试");
        Ok(())
    }

    #[test]
    fn presets_migrate_raw_values_and_modify_only_requested_entries() -> Result<()> {
        let dir = tempdir()?;
        let presets = dir.path().join(PRESETS_FILE);
        let legacy = dir.path().join(LEGACY_PRESETS_FILE);
        let original = r#"{"旧预设":{"fps":30,"playback":"normal","future":{"a":[1,true]}}}"#;
        fs::write(&legacy, original)?;
        assert_eq!(
            load_presets_at::<Preset>(&presets, &legacy)?["旧预设"].fps,
            30
        );
        update_presets_at::<Preset>(&presets, &legacy, |map| {
            map.get_mut("旧预设").unwrap().fps = 42;
            map.insert(
                "new".into(),
                Preset {
                    fps: 60,
                    playback: Playback::Normal,
                },
            );
            Ok(())
        })?;
        assert_eq!(
            load_presets_at::<Preset>(&presets, &legacy)?["旧预设"].fps,
            42
        );
        let disk = read_yaml_map(&presets)?.unwrap();
        assert_eq!(
            serde_json::to_value(&disk[yaml_key("旧预设")]["future"])?,
            json!({"a": [1, true]})
        );
        update_presets_at::<Preset>(&presets, &legacy, |map| {
            map.clear();
            Ok(())
        })?;
        assert!(load_presets_at::<Preset>(&presets, &legacy)?.is_empty());
        assert_eq!(fs::read_to_string(&legacy)?, original);
        Ok(())
    }

    #[test]
    fn malformed_presets_block_migration_and_updates() -> Result<()> {
        let dir = tempdir()?;
        let presets = dir.path().join(PRESETS_FILE);
        let legacy = dir.path().join(LEGACY_PRESETS_FILE);
        for malformed_legacy in [r#"{"bad":false}"#, r#"{"dup":{},"dup":{}}"#] {
            fs::write(&legacy, malformed_legacy)?;
            assert!(load_presets_at::<Preset>(&presets, &legacy).is_err());
            assert!(!presets.exists());
            assert_eq!(fs::read_to_string(&legacy)?, malformed_legacy);
        }
        fs::write(&legacy, r#"{"usable":{"fps":30,"playback":"normal"}}"#)?;
        let malformed = "bad: {fps: no, playback: normal}\n";
        fs::write(&presets, malformed)?;
        assert!(load_presets_at::<Preset>(&presets, &legacy).is_err());
        assert!(update_presets_at::<Preset>(&presets, &legacy, |_| panic!(
            "invalid data must not reach update closure"
        ))
        .is_err());
        assert_eq!(fs::read_to_string(&presets)?, malformed);
        Ok(())
    }

    #[test]
    fn failed_first_write_does_not_clobber_existing_file_or_leave_temp_files() -> Result<()> {
        let dir = tempdir()?;
        let path = dir.path().join(CONFIG_FILE);
        let original = "locale: zh-CN\n";
        fs::write(&path, original)?;
        assert!(write_yaml_map(&path, &Mapping::new(), false).is_err());
        assert_eq!(fs::read_to_string(&path)?, original);
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        write_yaml_map(&path, &Mapping::new(), true)?;
        assert!(read_yaml_map(&path)?.unwrap().is_empty());
        Ok(())
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn failed_windows_replacement_retains_open_file() -> Result<()> {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = tempdir()?;
        let path = dir.path().join(CONFIG_FILE);
        let original = "locale: zh-CN\n";
        fs::write(&path, original)?;
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)?;
        assert!(write_yaml_map(&path, &Mapping::new(), true).is_err());
        drop(lock);
        assert_eq!(fs::read_to_string(&path)?, original);
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        Ok(())
    }
}
