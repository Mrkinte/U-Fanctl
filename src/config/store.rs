use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use arc_swap::ArcSwap;
use thiserror::Error;
use tokio::sync::Mutex;

use crate::config::model::AppConfig;
use crate::config::normalize::normalize;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("配置文件路径不能为空")]
    EmptyPath,
    #[error("配置文件内容为空：{path}")]
    EmptyContent { path: String },
    #[error("配置文件格式错误：{path}（{message}）")]
    Invalid { path: String, message: String },
    #[error("无法读取配置文件：{path}（{message}）")]
    Read { path: String, message: String },
    #[error("无法保存配置文件：{path}（{message}）")]
    Write { path: String, message: String },
}

pub struct ConfigStore {
    path: PathBuf,
    current: ArcSwap<AppConfig>,
    write_lock: Mutex<()>,
}

impl ConfigStore {
    pub fn open(path: PathBuf) -> Result<Self, ConfigError> {
        if path.as_os_str().is_empty() {
            return Err(ConfigError::EmptyPath);
        }

        let current = load(&path)?;

        Ok(Self {
            path,
            current: ArcSwap::from_pointee(current),
            write_lock: Mutex::new(()),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn current(&self) -> std::sync::Arc<AppConfig> {
        self.current.load_full()
    }

    pub async fn update<F>(&self, update: F) -> Result<std::sync::Arc<AppConfig>, ConfigError>
    where
        F: FnOnce(&AppConfig) -> AppConfig + Send,
    {
        let _guard = self.write_lock.lock().await;
        let next = normalize(update(&self.current.load()));
        let path = self.path.clone();
        let persisted = next.clone();

        match tokio::task::spawn_blocking(move || persist(&path, &persisted)).await {
            Ok(result) => result?,
            Err(error) => {
                return Err(ConfigError::Write {
                    path: self.path.display().to_string(),
                    message: error.to_string(),
                })
            }
        }

        let next = std::sync::Arc::new(next);
        self.current.store(next.clone());
        Ok(next)
    }
}

fn load(path: &Path) -> Result<AppConfig, ConfigError> {
    let display = path.display().to_string();

    if !path.exists() {
        let defaults = normalize(AppConfig::default());
        persist(path, &defaults)?;
        return Ok(defaults);
    }

    let content = fs::read_to_string(path).map_err(|error| ConfigError::Read {
        path: display.clone(),
        message: error.to_string(),
    })?;

    if content.trim().is_empty() {
        return Err(ConfigError::EmptyContent { path: display });
    }

    let config: AppConfig =
        serde_json::from_str(&content).map_err(|error| ConfigError::Invalid {
            path: display,
            message: error.to_string(),
        })?;

    Ok(normalize(config))
}

fn persist(path: &Path, config: &AppConfig) -> Result<(), ConfigError> {
    let display = path.display().to_string();

    if let Some(directory) = path.parent() {
        if !directory.as_os_str().is_empty() {
            fs::create_dir_all(directory).map_err(|error| ConfigError::Write {
                path: display.clone(),
                message: error.to_string(),
            })?;
        }
    }

    let mut temp_name = OsString::from(path.as_os_str());
    temp_name.push(".tmp");
    let temp_path = PathBuf::from(temp_name);

    let result = write_atomic(&temp_path, path, config);

    if let Err(error) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(ConfigError::Write {
            path: display,
            message: error,
        });
    }

    Ok(())
}

fn write_atomic(temp_path: &Path, path: &Path, config: &AppConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;

    fs::write(temp_path, json).map_err(|error| error.to_string())?;
    fs::rename(temp_path, path).map_err(|error| error.to_string())?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
            .map_err(|error| error.to_string())?;
    }

    Ok(())
}
