//! Configuration management for AeroShare.
//!
//! Config is stored as TOML in `~/.config/aeroshare/config.toml`.
//! Created with defaults on first run.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Default port range for TCP listener.
const DEFAULT_PORT_RANGE: &str = "49152-65535";
/// Default max concurrent transfers.
const DEFAULT_MAX_TRANSFERS: u32 = 4;
/// Default download directory.
const DEFAULT_DOWNLOAD_DIR: &str = "~/Downloads/AeroShare";

/// AeroShare configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub port_range: String,
    pub max_transfers: u32,
    pub download_dir: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port_range: DEFAULT_PORT_RANGE.to_string(),
            max_transfers: DEFAULT_MAX_TRANSFERS,
            download_dir: DEFAULT_DOWNLOAD_DIR.to_string(),
        }
    }
}

impl Config {
    /// Load config from the default path, or create with defaults if missing.
    pub fn load() -> Self {
        let path = config_file_path();
        if path.exists() {
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|content| toml::from_str(&content).ok())
                .unwrap_or_default()
        } else {
            let config = Config::default();
            let _ = config.save();
            config
        }
    }

    /// Save config to the default path.
    pub fn save(&self) -> anyhow::Result<()> {
        let path = config_file_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    /// Reset config to defaults and save.
    pub fn reset_and_save() -> Self {
        let config = Config::default();
        let _ = config.save();
        config
    }

    /// Expand `~` in a path to the home directory.
    pub fn expand_path(path: &str) -> PathBuf {
        if let Some(rest) = path.strip_prefix("~/") {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
            PathBuf::from(home).join(rest)
        } else {
            PathBuf::from(path)
        }
    }
}

/// Path to the config file.
fn config_file_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".config/aeroshare/config.toml")
}

/// Path to the config directory.
pub fn config_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".config/aeroshare")
}
