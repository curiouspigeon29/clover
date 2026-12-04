use crate::error::AppError;
use crate::profiles::profile_data_dir;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
use sysinfo::System;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Default)]
pub struct AppState {
    pub running: Mutex<HashMap<String, u32>>,
    pub relays: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl AppState {
    pub fn remember_relay(&self, profile_id: &str, shutdown: Arc<AtomicBool>) {
        self.stop_relay(profile_id);
        if let Ok(mut relays) = self.relays.lock() {
            relays.insert(profile_id.to_string(), shutdown);
        }
    }

    pub fn stop_relay(&self, profile_id: &str) {
        if let Ok(mut relays) = self.relays.lock()
            && let Some(flag) = relays.remove(profile_id)
        {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn stop_all_relays(&self) {
        if let Ok(mut relays) = self.relays.lock() {
            for flag in relays.values() {
                flag.store(true, Ordering::Relaxed);
            }
            relays.clear();
        }
    }
}

pub fn user_data_flag(dir: &Path) -> String {
    format!("--user-data-dir={}", dir.display())
}

fn cmd_line(process: &sysinfo::Process) -> String {
    process
        .cmd()
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

fn matches_user_data_dir(process: &sysinfo::Process, dir: &Path) -> bool {
    let displayed = dir.display().to_string();
    let flag = user_data_flag(dir);
    let quoted = format!("--user-data-dir=\"{displayed}\"");
    let line = cmd_line(process);
    line.contains(&flag) || line.contains(&quoted)
}

fn load_system() -> Option<System> {
    let mut system = System::new().ok()?;
    system.refresh_all();
    Some(system)
}

pub fn pids_for_user_data_dir(dir: &Path) -> Vec<u32> {
    let Some(system) = load_system() else {
        return Vec::new();
    };
    system
        .processes()
        .iter()
        .filter(|(_, process)| matches_user_data_dir(process, dir))
        .map(|(pid, _)| pid.as_u32())
        .collect()
}

pub fn is_pid_alive(pid: u32) -> bool {
    let Some(system) = load_system() else {
        return false;
    };
    system.process(sysinfo::Pid::from_u32(pid)).is_some()
}

pub fn stop_user_data_dir(dir: &Path) -> Result<(), AppError> {
    let pids = pids_for_user_data_dir(dir);
    if pids.is_empty() {
        return Ok(());
    }

    let Some(system) = load_system() else {
        return Err(AppError::Io(
            "Could not inspect running processes.".to_string(),
        ));
    };
    for pid in &pids {
        if let Some(process) = system.process(sysinfo::Pid::from_u32(*pid)) {
            let _ = process.kill();
        }
    }

    let deadline = std::time::Instant::now() + Duration::from_secs(4);
    while std::time::Instant::now() < deadline {
        if pids_for_user_data_dir(dir).is_empty() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(80));
    }

    if let Some(system) = load_system() {
        for pid in pids_for_user_data_dir(dir) {
            if let Some(process) = system.process(sysinfo::Pid::from_u32(pid)) {
                let _ = process.kill();
            }
        }
    }

    Ok(())
}

pub fn remember_pid(state: &AppState, profile_id: &str, pid: u32) {
    if let Ok(mut running) = state.running.lock() {
        running.insert(profile_id.to_string(), pid);
    }
}

pub fn forget_pid(state: &AppState, profile_id: &str) {
    if let Ok(mut running) = state.running.lock() {
        running.remove(profile_id);
    }
}

pub fn running_id_set(state: &AppState) -> HashSet<String> {
    state
        .running
        .lock()
        .map(|running| running.keys().cloned().collect())
        .unwrap_or_default()
}

pub fn pid_for(state: &AppState, profile_id: &str) -> Option<u32> {
    state
        .running
        .lock()
        .ok()
        .and_then(|running| running.get(profile_id).copied())
}

pub fn reconcile(root: &Path, state: &AppState, profiles: &[crate::profiles::Profile]) {
    let mut idle = Vec::new();
    if let Ok(mut running) = state.running.lock() {
        running.retain(|_, pid| is_pid_alive(*pid));
        for profile in profiles {
            let dir = profile_data_dir(root, &profile.id);
            if let Some(pid) = pids_for_user_data_dir(&dir).into_iter().next() {
                running.insert(profile.id.clone(), pid);
            } else {
                running.remove(&profile.id);
                idle.push(profile.id.clone());
            }
        }
    }
    for id in idle {
        state.stop_relay(&id);
    }
}

pub fn spawn_watcher(app: AppHandle) {
    thread::spawn(move || {
        let mut previous: HashSet<String> = HashSet::new();
        loop {
            thread::sleep(Duration::from_secs(1));
            let Some(state) = app.try_state::<AppState>() else {
                continue;
            };
            let Ok(home) = app.path().home_dir() else {
                continue;
            };
            let root = crate::profiles::clover_root_from_home(&home);
            let Ok(store) = crate::profiles::load_store(&root) else {
                continue;
            };
            reconcile(&root, &state, &store.profiles);
            let current = running_id_set(&state);
            if current != previous {
                previous = current;
                let _ = app.emit("profiles-changed", ());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn user_data_flag_preserves_spaces() {
        let dir = Path::new("/tmp/Clover Profiles/abc");
        assert_eq!(
            user_data_flag(dir),
            "--user-data-dir=/tmp/Clover Profiles/abc"
        );
    }
}
