use crate::chrome::{
    LaunchOptions, focus_pid, resolve_chrome_binary, resolved_chrome_path, spawn_chrome,
};
use crate::error::AppError;
use crate::process::{
    AppState, is_pid_alive, pid_for, pids_for_user_data_dir, remember_pid, stop_user_data_dir,
};
use crate::profiles::{
    clover_root_from_home, get_profile, load_config, load_store, mark_launched, profile_data_dir,
    save_config,
};
use crate::proxy::chrome_proxy_server;
use crate::proxy_relay::start_auth_relay;
use serde::Serialize;
use std::path::Path;
use tauri::{AppHandle, Manager, State};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeStatus {
    pub found: bool,
    pub path: Option<String>,
}

fn root(app: &AppHandle) -> Result<std::path::PathBuf, AppError> {
    let home = app
        .path()
        .home_dir()
        .map_err(|err| AppError::Io(err.to_string()))?;
    Ok(clover_root_from_home(&home))
}

#[tauri::command]
pub fn chrome_status(app: AppHandle) -> Result<ChromeStatus, AppError> {
    let root = root(&app)?;
    let config = load_config(&root)?;
    match resolved_chrome_path(config.chrome_path.as_deref()) {
        Ok(path) => Ok(ChromeStatus {
            found: true,
            path: Some(path.display().to_string()),
        }),
        Err(_) => Ok(ChromeStatus {
            found: false,
            path: config.chrome_path,
        }),
    }
}

#[tauri::command]
pub fn set_chrome_path(app: AppHandle, path: String) -> Result<ChromeStatus, AppError> {
    let root = root(&app)?;
    let resolved = resolve_chrome_binary(Path::new(&path));
    if !resolved.is_file() {
        return Err(AppError::ChromeNotFound(format!(
            "Chrome was not found at {}.",
            resolved.display()
        )));
    }

    let mut config = load_config(&root)?;
    config.chrome_path = Some(resolved.display().to_string());
    save_config(&root, &config)?;
    chrome_status(app)
}

#[tauri::command]
pub fn launch_profile(
    app: AppHandle,
    id: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let root = root(&app)?;
    let store = load_store(&root)?;
    let profile = get_profile(&store, &id)?;
    let dir = profile_data_dir(&root, &id);

    if let Some(pid) = pid_for(&state, &id)
        && is_pid_alive(pid)
    {
        focus_pid(pid);
        return Ok(());
    }

    if let Some(pid) = pids_for_user_data_dir(&dir).into_iter().next() {
        remember_pid(&state, &id, pid);
        focus_pid(pid);
        return Ok(());
    }

    let user_agent = profile.user_agent.clone();
    let proxy = profile.proxy.clone();
    state.stop_relay(&id);
    let proxy_server = match proxy.as_ref() {
        None => None,
        Some(settings) if settings.has_auth() => {
            let (port, shutdown) = start_auth_relay(settings)?;
            state.remember_relay(&id, shutdown);
            Some(format!("http://127.0.0.1:{port}"))
        }
        Some(settings) => Some(chrome_proxy_server(settings)),
    };

    let config = load_config(&root)?;
    let binary = resolved_chrome_path(config.chrome_path.as_deref())?;
    let pid = spawn_chrome(
        &binary,
        &LaunchOptions {
            user_data_dir: &dir,
            user_agent: user_agent.as_deref(),
            proxy_server: proxy_server.as_deref(),
        },
    )?;
    remember_pid(&state, &id, pid);
    mark_launched(&root, &id)?;
    Ok(())
}

#[tauri::command]
pub fn stop_profile(
    app: AppHandle,
    id: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let root = root(&app)?;
    let store = load_store(&root)?;
    get_profile(&store, &id)?;
    let dir = profile_data_dir(&root, &id);
    stop_user_data_dir(&dir)?;
    state.stop_relay(&id);
    crate::process::forget_pid(&state, &id);
    Ok(())
}
