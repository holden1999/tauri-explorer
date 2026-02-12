use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub show_hidden_files: bool,
    pub preview_pane_width: f32,
    pub preview_debounce_ms: u64,
    pub last_directory: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            show_hidden_files: true,
            preview_pane_width: 350.0,
            preview_debounce_ms: 150,
            last_directory: None,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        if let Some(config_dir) = directories::ProjectDirs::from("com", "fastfile", "fastfile") {
            let config_path = config_dir.config_dir().join("config.toml");
            if let Ok(contents) = std::fs::read_to_string(&config_path) {
                if let Ok(config) = toml::from_str(&contents) {
                    return config;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        if let Some(config_dir) = directories::ProjectDirs::from("com", "fastfile", "fastfile") {
            std::fs::create_dir_all(config_dir.config_dir())?;
            let config_path = config_dir.config_dir().join("config.toml");
            let contents = toml::to_string_pretty(self)?;
            std::fs::write(config_path, contents)?;
        }
        Ok(())
    }
}
