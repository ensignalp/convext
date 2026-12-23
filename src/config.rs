use serde::Deserialize;

/// User settings from `~/.config/convext/config.toml`. Unknown keys are
/// ignored, so files written by Convext 1.x keep working.
#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub auto_reveal_in_file_manager: bool,
    pub default_output_suffix: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            auto_reveal_in_file_manager: true,
            default_output_suffix: "_convext".to_string(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        dirs::config_dir()
            .and_then(|dir| std::fs::read_to_string(dir.join("convext/config.toml")).ok())
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }
}
