use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    pub openai_api_key: Option<String>,
    pub openai_base_url: Option<String>,
    pub openai_model: Option<String>,
}

fn settings_path() -> PathBuf {
    let base = dirs::config_dir()
        .unwrap_or_else(|| {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        })
        .join("asistente_escritorio");
    let _ = fs::create_dir_all(&base);
    base.join("settings.json")
}

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    if path.is_file() {
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(s) = serde_json::from_str(&data) {
                return s;
            }
        }
    }
    AppSettings::default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let data = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(&path, data).map_err(|e| e.to_string())
}

pub fn resolve_api_key() -> Option<String> {
    if let Ok(k) = std::env::var("OPENAI_API_KEY") {
        let k = k.trim().to_string();
        if !k.is_empty() && !k.starts_with('[') {
            return Some(k);
        }
    }
    let s = load_settings();
    s.openai_api_key
        .filter(|k| !k.trim().is_empty() && !k.starts_with('['))
}

pub fn resolve_base_url() -> String {
    if let Ok(u) = std::env::var("OPENAI_BASE_URL") {
        if !u.trim().is_empty() {
            return u;
        }
    }
    load_settings()
        .openai_base_url
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| "https://integrate.api.nvidia.com/v1".to_string())
}

pub fn resolve_model() -> String {
    if let Ok(m) = std::env::var("OPENAI_MODEL") {
        if !m.trim().is_empty() {
            return m;
        }
    }
    load_settings()
        .openai_model
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| "nvidia/nemotron-3.5-super-vl-120b-a12b".to_string())
}
