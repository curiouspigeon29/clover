use crate::error::AppError;
use crate::proxy::{ProxyConfig, validate_proxy, validate_user_agent};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const STORE_VERSION: u32 = 1;
pub const NAME_MAX_CHARS: usize = 40;
pub const PROFILE_COLORS: [&str; 8] = [
    "sage", "moss", "fern", "mist", "slate", "sand", "bloom", "dusk",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub color: String,
    pub created_at: String,
    pub last_launched_at: Option<String>,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub proxy: Option<ProxyConfig>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDraft {
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub proxy: Option<ProxyConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Store {
    pub version: u32,
    pub profiles: Vec<Profile>,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            version: STORE_VERSION,
            profiles: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub version: u32,
    pub chrome_path: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: STORE_VERSION,
            chrome_path: None,
        }
    }
}

#[must_use]
pub fn clover_root_from_home(home: &Path) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        return home.join("AppData").join("Roaming").join("Clover");
    }
    #[cfg(target_os = "macos")]
    {
        return home.join("Library/Application Support/Clover");
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        home.join(".config").join("Clover")
    }
}

#[must_use]
pub fn profiles_json(root: &Path) -> PathBuf {
    root.join("profiles.json")
}

#[must_use]
pub fn config_json(root: &Path) -> PathBuf {
    root.join("config.json")
}

#[must_use]
pub fn profile_data_dir(root: &Path, id: &str) -> PathBuf {
    root.join("profiles").join(id)
}

pub fn validate_name(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::ProfileNameInvalid(
            "Name is required.".to_string(),
        ));
    }
    if trimmed.chars().count() > NAME_MAX_CHARS {
        return Err(AppError::ProfileNameInvalid(
            "Name must be 40 characters or fewer.".to_string(),
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(AppError::ProfileNameInvalid(
            "Name contains invalid characters.".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

fn name_taken(store: &Store, name: &str, except: Option<&str>) -> bool {
    store.profiles.iter().any(|profile| {
        except != Some(profile.id.as_str()) && profile.name.eq_ignore_ascii_case(name)
    })
}

fn unique_copy_name(store: &Store, base: &str) -> String {
    let stem = if base.chars().count() > 32 {
        base.chars().take(32).collect::<String>()
    } else {
        base.to_string()
    };
    let first = format!("{stem} copy");
    if !name_taken(store, &first, None) {
        return first;
    }
    for index in 2..1000 {
        let candidate = format!("{stem} copy {index}");
        if !name_taken(store, &candidate, None) {
            return candidate;
        }
    }
    format!("{stem} copy {}", Uuid::new_v4())
}

pub fn validate_color(color: &str) -> Result<String, AppError> {
    if PROFILE_COLORS.contains(&color) {
        Ok(color.to_string())
    } else {
        Err(AppError::InvalidColor(format!(
            "Unknown profile color `{color}`."
        )))
    }
}

pub fn now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format_unix_iso(secs)
}

fn format_unix_iso(secs: u64) -> String {
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;
    let (year, month, day) = civil_from_days(i64::try_from(days).unwrap_or(0));
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (
        i32::try_from(y).unwrap_or(1970),
        u32::try_from(m).unwrap_or(1),
        u32::try_from(d).unwrap_or(1),
    )
}

pub fn ensure_root(root: &Path) -> Result<(), AppError> {
    fs::create_dir_all(root)?;
    fs::create_dir_all(root.join("profiles"))?;
    Ok(())
}

fn atomic_write(path: &Path, contents: &str) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, contents)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn load_store(root: &Path) -> Result<Store, AppError> {
    ensure_root(root)?;
    let path = profiles_json(root);
    if !path.exists() {
        let store = Store::default();
        save_store(root, &store)?;
        return Ok(store);
    }

    let raw = fs::read_to_string(&path)?;
    match serde_json::from_str::<Store>(&raw) {
        Ok(store) if store.version == STORE_VERSION => Ok(store),
        Ok(_) | Err(_) => {
            let backup = path.with_extension("json.bak");
            fs::write(&backup, &raw)?;
            Err(AppError::StoreCorrupt(
                "Profile list could not be read. A backup was saved as profiles.json.bak."
                    .to_string(),
            ))
        }
    }
}

pub fn save_store(root: &Path, store: &Store) -> Result<(), AppError> {
    ensure_root(root)?;
    let json = serde_json::to_string_pretty(store)?;
    atomic_write(&profiles_json(root), &json)
}

pub fn load_config(root: &Path) -> Result<AppConfig, AppError> {
    ensure_root(root)?;
    let path = config_json(root);
    if !path.exists() {
        let config = AppConfig::default();
        save_config(root, &config)?;
        return Ok(config);
    }

    let raw = fs::read_to_string(&path)?;
    match serde_json::from_str::<AppConfig>(&raw) {
        Ok(config) if config.version == STORE_VERSION => Ok(config),
        Ok(_) | Err(_) => {
            let backup = path.with_extension("json.bak");
            fs::write(&backup, &raw)?;
            Err(AppError::StoreCorrupt(
                "Settings could not be read. A backup was saved as config.json.bak.".to_string(),
            ))
        }
    }
}

pub fn save_config(root: &Path, config: &AppConfig) -> Result<(), AppError> {
    ensure_root(root)?;
    let json = serde_json::to_string_pretty(config)?;
    atomic_write(&config_json(root), &json)
}

pub fn create_profile(root: &Path, draft: ProfileDraft) -> Result<Profile, AppError> {
    let name = validate_name(&draft.name)?;
    let color = validate_color(&draft.color)?;
    let user_agent = validate_user_agent(draft.user_agent.as_deref())?;
    let proxy = validate_proxy(draft.proxy)?;
    let mut store = load_store(root)?;
    if name_taken(&store, &name, None) {
        return Err(AppError::DuplicateName(
            "A profile with that name already exists.".to_string(),
        ));
    }
    let id = Uuid::new_v4().to_string();
    let dir = profile_data_dir(root, &id);
    fs::create_dir_all(&dir)?;

    let profile = Profile {
        id,
        name,
        color,
        created_at: now_iso(),
        last_launched_at: None,
        user_agent,
        proxy,
    };
    store.profiles.push(profile.clone());
    save_store(root, &store)?;
    Ok(profile)
}

pub fn update_profile(root: &Path, id: &str, draft: ProfileDraft) -> Result<Profile, AppError> {
    let name = validate_name(&draft.name)?;
    let color = validate_color(&draft.color)?;
    let user_agent = validate_user_agent(draft.user_agent.as_deref())?;
    let proxy = validate_proxy(draft.proxy)?;
    let mut store = load_store(root)?;
    if name_taken(&store, &name, Some(id)) {
        return Err(AppError::DuplicateName(
            "A profile with that name already exists.".to_string(),
        ));
    }
    let profile = store
        .profiles
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| AppError::ProfileNotFound(format!("No profile with id {id}.")))?;
    profile.name = name;
    profile.color = color;
    profile.user_agent = user_agent;
    profile.proxy = proxy;
    let cloned = profile.clone();
    save_store(root, &store)?;
    Ok(cloned)
}

pub fn mark_launched(root: &Path, id: &str) -> Result<Profile, AppError> {
    let mut store = load_store(root)?;
    let profile = store
        .profiles
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| AppError::ProfileNotFound(format!("No profile with id {id}.")))?;
    profile.last_launched_at = Some(now_iso());
    let cloned = profile.clone();
    save_store(root, &store)?;
    Ok(cloned)
}

pub fn get_profile<'a>(store: &'a Store, id: &str) -> Result<&'a Profile, AppError> {
    store
        .profiles
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| AppError::ProfileNotFound(format!("No profile with id {id}.")))
}

pub fn delete_profile(root: &Path, id: &str) -> Result<(), AppError> {
    let mut store = load_store(root)?;
    let before = store.profiles.len();
    store.profiles.retain(|p| p.id != id);
    if store.profiles.len() == before {
        return Err(AppError::ProfileNotFound(format!(
            "No profile with id {id}."
        )));
    }
    save_store(root, &store)?;
    let dir = profile_data_dir(root, id);
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

pub fn reset_store(root: &Path) -> Result<Store, AppError> {
    let store = Store::default();
    save_store(root, &store)?;
    Ok(store)
}

fn skip_chrome_lock(name: &str) -> bool {
    matches!(
        name,
        "SingletonLock" | "SingletonCookie" | "SingletonSocket" | "lockfile"
    )
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<(), AppError> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if skip_chrome_lock(&name_str) {
            continue;
        }
        let from = entry.path();
        let to = dst.join(&name);
        if entry.file_type()?.is_dir() {
            copy_dir_all(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

pub fn clone_profile(root: &Path, id: &str) -> Result<Profile, AppError> {
    let store = load_store(root)?;
    let source = get_profile(&store, id)?.clone();
    let name = unique_copy_name(&store, &source.name);
    let new_id = Uuid::new_v4().to_string();
    let dest = profile_data_dir(root, &new_id);
    let src_dir = profile_data_dir(root, &source.id);
    if src_dir.exists() {
        copy_dir_all(&src_dir, &dest)?;
    } else {
        fs::create_dir_all(&dest)?;
    }
    let profile = Profile {
        id: new_id,
        name,
        color: source.color,
        created_at: now_iso(),
        last_launched_at: None,
        user_agent: source.user_agent,
        proxy: source.proxy,
    };
    let mut store = load_store(root)?;
    store.profiles.push(profile.clone());
    save_store(root, &store)?;
    Ok(profile)
}

pub fn export_store(root: &Path, dest: &Path) -> Result<(), AppError> {
    let store = load_store(root)?;
    let json = serde_json::to_string_pretty(&store)?;
    atomic_write(dest, &json)
}

pub fn import_store(root: &Path, src: &Path) -> Result<Vec<Profile>, AppError> {
    let raw = fs::read_to_string(src)?;
    let incoming: Store = serde_json::from_str(&raw).map_err(|_| {
        AppError::StoreCorrupt("That file is not a Clover profile list.".to_string())
    })?;
    let mut created = Vec::new();
    for profile in incoming.profiles {
        let original_name = profile.name.clone();
        let draft = ProfileDraft {
            name: original_name.clone(),
            color: profile.color.clone(),
            user_agent: profile.user_agent.clone(),
            proxy: profile.proxy.clone(),
        };
        match create_profile(root, draft) {
            Ok(saved) => created.push(saved),
            Err(AppError::DuplicateName(_)) => {
                let store = load_store(root)?;
                let name = unique_copy_name(&store, &original_name);
                created.push(create_profile(
                    root,
                    ProfileDraft {
                        name,
                        color: profile.color,
                        user_agent: profile.user_agent,
                        proxy: profile.proxy,
                    },
                )?);
            }
            Err(err) => return Err(err),
        }
    }
    Ok(created)
}

pub fn reveal_root(root: &Path) -> Result<(), AppError> {
    ensure_root(root)?;
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(root)
            .status()
            .map_err(|err| AppError::Io(err.to_string()))?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(root)
            .status()
            .map_err(|err| AppError::Io(err.to_string()))?;
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        std::process::Command::new("xdg-open")
            .arg(root)
            .status()
            .map_err(|err| AppError::Io(err.to_string()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn name_validation_rejects_empty_and_long() {
        assert!(validate_name("  ").is_err());
        assert!(validate_name(&"a".repeat(41)).is_err());
        assert_eq!(validate_name("  Work  ").unwrap(), "Work");
    }

    #[test]
    fn color_validation_accepts_known_tokens() {
        assert_eq!(validate_color("sage").unwrap(), "sage");
        assert!(validate_color("neon").is_err());
    }

    #[test]
    fn store_round_trip_create_update_delete() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        let created = create_profile(
            root,
            ProfileDraft {
                name: "Personal".into(),
                color: "moss".into(),
                user_agent: None,
                proxy: None,
            },
        )
        .unwrap();
        assert_eq!(created.name, "Personal");
        assert!(profile_data_dir(root, &created.id).is_dir());

        let updated = update_profile(
            root,
            &created.id,
            ProfileDraft {
                name: "Client A".into(),
                color: "dusk".into(),
                user_agent: Some("CloverTest/1.0".into()),
                proxy: None,
            },
        )
        .unwrap();
        assert_eq!(updated.name, "Client A");
        assert_eq!(updated.color, "dusk");
        assert_eq!(updated.user_agent.as_deref(), Some("CloverTest/1.0"));

        delete_profile(root, &created.id).unwrap();
        assert!(!profile_data_dir(root, &created.id).exists());
        assert_eq!(load_store(root).unwrap().profiles.len(), 0);
    }

    #[test]
    fn corrupt_store_is_backed_up() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        ensure_root(root).unwrap();
        fs::write(profiles_json(root), "{not json").unwrap();
        let err = load_store(root).unwrap_err();
        assert_eq!(err.code(), "STORE_CORRUPT");
        assert!(root.join("profiles.json.bak").exists());
    }

    #[test]
    fn legacy_profiles_json_loads_without_session_fields() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        ensure_root(root).unwrap();
        fs::write(
            profiles_json(root),
            r#"{
              "version": 1,
              "profiles": [{
                "id": "abc",
                "name": "Old",
                "color": "sage",
                "createdAt": "2024-01-01T00:00:00Z",
                "lastLaunchedAt": null
              }]
            }"#,
        )
        .unwrap();
        let store = load_store(root).unwrap();
        let profile = store.profiles.first().unwrap();
        assert_eq!(profile.name, "Old");
        assert_eq!(profile.user_agent, None);
        assert_eq!(profile.proxy, None);
    }

    #[test]
    fn duplicate_names_are_rejected() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        let draft = ProfileDraft {
            name: "Work".into(),
            color: "sage".into(),
            user_agent: None,
            proxy: None,
        };
        create_profile(root, draft.clone()).unwrap();
        assert_eq!(
            create_profile(root, draft).unwrap_err().code(),
            "DUPLICATE_NAME"
        );
    }

    #[test]
    fn clone_profile_copies_data_dir() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        let created = create_profile(
            root,
            ProfileDraft {
                name: "Work".into(),
                color: "sage".into(),
                user_agent: None,
                proxy: None,
            },
        )
        .unwrap();
        fs::write(profile_data_dir(root, &created.id).join("marker.txt"), "ok").unwrap();
        let cloned = clone_profile(root, &created.id).unwrap();
        assert_eq!(cloned.name, "Work copy");
        assert_ne!(cloned.id, created.id);
        assert_eq!(
            fs::read_to_string(profile_data_dir(root, &cloned.id).join("marker.txt")).unwrap(),
            "ok"
        );
    }

    #[test]
    fn iso_formatter_is_stable() {
        assert_eq!(format_unix_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_unix_iso(1_704_067_200), "2024-01-01T00:00:00Z");
    }
}
