use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeMode {
    #[default]
    DiscordDark,
    AmoledMidnight,
    ZaloDefault,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::DiscordDark => "Discord Dark",
            Self::AmoledMidnight => "AMOLED Midnight",
            Self::ZaloDefault => "Zalo Original",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::DiscordDark => Self::AmoledMidnight,
            Self::AmoledMidnight => Self::ZaloDefault,
            Self::ZaloDefault => Self::DiscordDark,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: ThemeMode,
    pub compact_mode: bool,
    pub close_to_tray: bool,
    pub start_minimized: bool,
    pub notifications: bool,
    pub window_width: i32,
    pub window_height: i32,
    pub custom_css_path: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::DiscordDark,
            compact_mode: false,
            close_to_tray: true,
            start_minimized: false,
            notifications: true,
            window_width: 1220,
            window_height: 820,
            custom_css_path: None,
        }
    }
}

impl AppConfig {
    pub fn config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("zalo-rs")
    }

    pub fn config_file() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    pub fn data_dir() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("zalo-rs")
    }

    pub fn cache_dir() -> PathBuf {
        dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("zalo-rs")
    }

    pub fn load() -> Self {
        let path = Self::config_file();
        match fs::read_to_string(&path) {
            Ok(content) => toml::from_str(&content).unwrap_or_default(),
            Err(_) => {
                let cfg = Self::default();
                let _ = cfg.save();
                cfg
            }
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = Self::config_dir();
        fs::create_dir_all(&dir).map_err(|e| format!("create config dir failed: {e}"))?;
        let content =
            toml::to_string_pretty(self).map_err(|e| format!("serialize config failed: {e}"))?;
        fs::write(Self::config_file(), content).map_err(|e| format!("write config failed: {e}"))
    }

    pub fn load_custom_css(&self) -> String {
        let default_path = Self::config_dir().join("custom.css");
        let path = self
            .custom_css_path
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or(default_path);
        fs::read_to_string(path).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_cycle_roundtrip() {
        let t = ThemeMode::DiscordDark;
        assert_eq!(t.cycle(), ThemeMode::AmoledMidnight);
        assert_eq!(t.cycle().cycle(), ThemeMode::ZaloDefault);
        assert_eq!(t.cycle().cycle().cycle(), ThemeMode::DiscordDark);
    }

    #[test]
    fn config_toml_roundtrip() {
        let cfg = AppConfig {
            theme: ThemeMode::AmoledMidnight,
            compact_mode: true,
            close_to_tray: false,
            start_minimized: true,
            notifications: false,
            window_width: 1440,
            window_height: 900,
            custom_css_path: Some("/tmp/test.css".into()),
        };
        let s = toml::to_string_pretty(&cfg).expect("serialize");
        let parsed: AppConfig = toml::from_str(&s).expect("deserialize");
        assert_eq!(parsed.theme, ThemeMode::AmoledMidnight);
        assert!(parsed.compact_mode);
        assert!(!parsed.close_to_tray);
        assert_eq!(parsed.window_width, 1440);
    }
}
