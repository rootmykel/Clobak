use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_true")]
    pub splash: bool,
}

fn default_model() -> String { "openrouter/auto".to_string() }
fn default_true() -> bool { true }

impl Default for Config {
    fn default() -> Self {
        Self { api_key: None, model: default_model(), splash: true }
    }
}

pub fn config_path() -> Result<PathBuf> {
    let base = dirs::config_dir().context("no config dir found")?;
    Ok(base.join("clobak").join("config.toml"))
}

pub fn load() -> Config {
    let Ok(path) = config_path() else { return Config::default() };
    let Ok(text) = fs::read_to_string(&path) else { return Config::default() };
    toml::from_str(&text).unwrap_or_default()
}

pub fn save(cfg: &Config) -> Result<()> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = toml::to_string_pretty(cfg)?;
    fs::write(&path, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn clear_key() -> Result<()> {
    let mut cfg = load();
    cfg.api_key = None;
    save(&cfg)
}
