use std::env;
use std::path::{Path, PathBuf};

const CONFIG_ENV: &str = "UFANCTL_CONFIG";
const APP_DEST_ENV: &str = "TRIM_APPDEST";

pub fn resolve_config_path(command_line: Option<&Path>) -> PathBuf {
    let configured = command_line.map(Path::to_path_buf).or_else(|| {
        env::var(CONFIG_ENV)
            .ok()
            .filter(|value| !value.trim().is_empty())
            .map(PathBuf::from)
    });

    let base = executable_dir();

    match configured {
        None => base.join("config.json"),
        Some(path) if path.is_absolute() => path,
        Some(path) => base.join(path),
    }
}

pub fn resolve_socket_path(command_line: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = command_line {
        return Some(absolute(path));
    }

    let app_dest = env::var(APP_DEST_ENV).ok()?;
    let app_dest = app_dest.trim();

    if app_dest.is_empty() {
        None
    } else {
        Some(Path::new(app_dest).join("app.sock"))
    }
}

pub fn resolve_content_root() -> PathBuf {
    let base = executable_dir();
    let current = env::current_dir().unwrap_or_else(|_| base.clone());

    let candidates = [base.clone(), current.clone(), current.join("src")];

    for candidate in &candidates {
        if candidate.join("wwwroot").join("index.html").is_file() {
            return candidate.clone();
        }
    }

    if base.join("wwwroot").is_dir() {
        base
    } else {
        current
    }
}

pub fn wwwroot() -> PathBuf {
    resolve_content_root().join("wwwroot")
}

fn executable_dir() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map(|directory| directory.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}
