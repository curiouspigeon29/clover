use crate::error::AppError;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct LaunchOptions<'a> {
    pub user_data_dir: &'a Path,
    pub user_agent: Option<&'a str>,
    pub proxy_server: Option<&'a str>,
}

#[must_use]
pub fn chrome_launch_args(options: &LaunchOptions<'_>) -> Vec<String> {
    let mut args = vec![
        format!("--user-data-dir={}", options.user_data_dir.display()),
        "--profile-directory=Default".to_string(),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
    ];

    if let Some(user_agent) = options.user_agent {
        args.push(format!("--user-agent={user_agent}"));
        args.push("--disable-features=UserAgentClientHint".to_string());
    }

    if let Some(proxy_server) = options.proxy_server {
        args.push(format!("--proxy-server={proxy_server}"));
    }

    args
}

#[must_use]
pub fn candidate_chrome_binaries() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    #[cfg(target_os = "macos")]
    {
        for app in [
            "Google Chrome",
            "Google Chrome Canary",
            "Chromium",
            "Brave Browser",
        ] {
            paths.push(PathBuf::from(format!(
                "/Applications/{app}.app/Contents/MacOS/{app}"
            )));
        }
    }

    #[cfg(target_os = "windows")]
    {
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
        let program_files = std::env::var_os("PROGRAMFILES").map(PathBuf::from);
        let program_files_x86 = std::env::var_os("PROGRAMFILES(X86)").map(PathBuf::from);
        for root in [program_files, program_files_x86, local].into_iter().flatten() {
            paths.push(root.join("Google/Chrome/Application/chrome.exe"));
            paths.push(root.join("Google/Chrome Beta/Application/chrome.exe"));
            paths.push(root.join("Chromium/Application/chrome.exe"));
            paths.push(root.join("BraveSoftware/Brave-Browser/Application/brave.exe"));
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        for binary in [
            "/usr/bin/google-chrome-stable",
            "/usr/bin/google-chrome",
            "/usr/bin/chromium-browser",
            "/usr/bin/chromium",
            "/usr/bin/brave-browser",
            "/snap/bin/chromium",
        ] {
            paths.push(PathBuf::from(binary));
        }
    }

    paths
}

#[must_use]
pub fn resolve_chrome_binary(path: &Path) -> PathBuf {
    if path.is_file() {
        return path.to_path_buf();
    }
    if path.is_dir() {
        let names = [
            "Google Chrome",
            "Google Chrome Canary",
            "Chromium",
            "Brave Browser",
            "chrome.exe",
            "brave.exe",
        ];
        if path.extension().is_some_and(|ext| ext == "app") {
            for name in names {
                let nested = path.join("Contents/MacOS").join(name);
                if nested.is_file() {
                    return nested;
                }
            }
        }
        for name in names {
            let nested = path.join(name);
            if nested.is_file() {
                return nested;
            }
        }
    }
    path.to_path_buf()
}

pub fn resolved_chrome_path(configured: Option<&str>) -> Result<PathBuf, AppError> {
    if let Some(configured) = configured {
        let path = resolve_chrome_binary(Path::new(configured));
        if path.is_file() {
            return Ok(path);
        }
        return Err(AppError::ChromeNotFound(format!(
            "Chrome was not found at {configured}."
        )));
    }

    for candidate in candidate_chrome_binaries() {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }

    Err(AppError::ChromeNotFound(
        "Google Chrome was not found.".to_string(),
    ))
}

pub fn spawn_chrome(binary: &Path, options: &LaunchOptions<'_>) -> Result<u32, AppError> {
    let child = Command::new(binary)
        .args(chrome_launch_args(options))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| AppError::ChromeSpawnFailed(format!("Could not start Chrome: {err}")))?;

    Ok(child.id())
}

pub fn focus_pid(pid: u32) {
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "tell application \"System Events\" to set frontmost of (first process whose unix id is {pid}) to true"
        );
        let _ = Command::new("osascript").args(["-e", &script]).status();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = pid;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn launch_args_include_isolated_user_data_dir() {
        let dir = Path::new("/tmp/clover-profile");
        let args = chrome_launch_args(&LaunchOptions {
            user_data_dir: dir,
            user_agent: None,
            proxy_server: None,
        });
        assert_eq!(args[0], "--user-data-dir=/tmp/clover-profile");
        assert!(args.contains(&"--profile-directory=Default".to_string()));
        assert!(!args.iter().any(|arg| arg.starts_with("--user-agent=")));
        assert!(!args.iter().any(|arg| arg.starts_with("--proxy-server=")));
    }

    #[test]
    fn launch_args_include_user_agent_and_proxy() {
        let dir = Path::new("/tmp/clover-profile");
        let args = chrome_launch_args(&LaunchOptions {
            user_data_dir: dir,
            user_agent: Some("CloverTest/1.0"),
            proxy_server: Some("http://127.0.0.1:41234"),
        });
        assert!(args.contains(&"--user-agent=CloverTest/1.0".to_string()));
        assert!(args.contains(&"--proxy-server=http://127.0.0.1:41234".to_string()));
        assert!(!args.iter().any(|arg| arg.contains("user:pass@")));
    }

    #[test]
    fn resolve_chrome_binary_passthrough_for_files() {
        let path = Path::new("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
        assert_eq!(resolve_chrome_binary(path), path);
    }
}
