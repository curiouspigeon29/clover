use crate::error::AppError;
use crate::process::{AppState, reconcile, running_id_set, stop_user_data_dir};
use crate::profiles::{
    self, Profile, ProfileDraft, clover_root_from_home, profile_data_dir,
};
use crate::proxy::ProxyConfig;
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileView {
    pub id: String,
    pub name: String,
    pub color: String,
    pub created_at: String,
    pub last_launched_at: Option<String>,
    pub user_agent: Option<String>,
    pub proxy: Option<ProxyConfig>,
    pub running: bool,
}

impl ProfileView {
    fn from_profile(profile: Profile, running: bool) -> Self {
        Self {
            id: profile.id,
            name: profile.name,
            color: profile.color,
            created_at: profile.created_at,
            last_launched_at: profile.last_launched_at,
            user_agent: profile.user_agent,
            proxy: profile.proxy,
            running,
        }
    }
}

fn root(app: &AppHandle) -> Result<std::path::PathBuf, AppError> {
    let home = app
        .path()
        .home_dir()
        .map_err(|err| AppError::Io(err.to_string()))?;
    Ok(clover_root_from_home(&home))
}

fn sort_views(mut views: Vec<ProfileView>) -> Vec<ProfileView> {
    views.sort_by(|left, right| {
        right
            .running
            .cmp(&left.running)
            .then(right.last_launched_at.cmp(&left.last_launched_at))
            .then(left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    views
}

#[tauri::command]
pub fn list_profiles(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<ProfileView>, AppError> {
    let root = root(&app)?;
    let store = profiles::load_store(&root)?;
    reconcile(&root, &state, &store.profiles);
    let running = running_id_set(&state);
    Ok(sort_views(
        store
            .profiles
            .into_iter()
            .map(|profile| {
                let is_running = running.contains(&profile.id);
                ProfileView::from_profile(profile, is_running)
            })
            .collect(),
    ))
}

#[tauri::command]
pub fn create_profile(app: AppHandle, draft: ProfileDraft) -> Result<ProfileView, AppError> {
    let root = root(&app)?;
    let profile = profiles::create_profile(&root, draft)?;
    Ok(ProfileView::from_profile(profile, false))
}

#[tauri::command]
pub fn update_profile(
    app: AppHandle,
    id: String,
    draft: ProfileDraft,
    state: State<'_, AppState>,
) -> Result<ProfileView, AppError> {
    let root = root(&app)?;
    let profile = profiles::update_profile(&root, &id, draft)?;
    let running = running_id_set(&state).contains(&id);
    Ok(ProfileView::from_profile(profile, running))
}

#[tauri::command]
pub fn clone_profile(
    app: AppHandle,
    id: String,
) -> Result<ProfileView, AppError> {
    let root = root(&app)?;
    let profile = profiles::clone_profile(&root, &id)?;
    Ok(ProfileView::from_profile(profile, false))
}

#[tauri::command]
pub fn delete_profile(
    app: AppHandle,
    id: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let root = root(&app)?;
    let dir = profile_data_dir(&root, &id);
    stop_user_data_dir(&dir)?;
    state.stop_relay(&id);
    crate::process::forget_pid(&state, &id);
    profiles::delete_profile(&root, &id)
}

#[tauri::command]
pub fn reset_store(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<ProfileView>, AppError> {
    let root = root(&app)?;
    if let Ok(mut running) = state.running.lock() {
        running.clear();
    }
    state.stop_all_relays();
    let store = profiles::reset_store(&root)?;
    Ok(store
        .profiles
        .into_iter()
        .map(|profile| ProfileView::from_profile(profile, false))
        .collect())
}

#[tauri::command]
pub fn export_profiles(app: AppHandle, path: String) -> Result<(), AppError> {
    let root = root(&app)?;
    profiles::export_store(&root, &PathBuf::from(path))
}

#[tauri::command]
pub fn import_profiles(app: AppHandle, path: String) -> Result<Vec<ProfileView>, AppError> {
    let root = root(&app)?;
    let created = profiles::import_store(&root, &PathBuf::from(path))?;
    Ok(created
        .into_iter()
        .map(|profile| ProfileView::from_profile(profile, false))
        .collect())
}

#[tauri::command]
pub fn reveal_data_dir(app: AppHandle) -> Result<(), AppError> {
    let root = root(&app)?;
    profiles::reveal_root(&root)
}

#[tauri::command]
pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
