use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    pub openai_api_key: Option<String>,
    pub openai_base_url: Option<String>,
    pub openai_model: Option<String>,
    /// Preset: nvidia | openai | openrouter | ollama | custom
    pub provider: Option<String>,
    pub model_fast: Option<String>,
    pub model_strong: Option<String>,
    pub memory_enabled: Option<bool>,
}

fn settings_path() -> PathBuf {
    let base = dirs::config_dir()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
        .join("neox_g");
    // migrar desde carpeta antigua si existe
    let legacy = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("asistente_escritorio")
        .join("settings.json");
    let path = base.join("settings.json");
    let _ = fs::create_dir_all(&base);
    if !path.is_file() && legacy.is_file() {
        let _ = fs::copy(&legacy, &path);
    }
    path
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
    load_settings()
        .openai_api_key
        .filter(|k| !k.trim().is_empty() && !k.starts_with('['))
}

/// Aplica preset de proveedor si la URL no esta fijada manualmente de forma explicita.
pub fn apply_provider_defaults(provider: &str) -> (String, String) {
    match provider.to_lowercase().as_str() {
        "openai" => (
            "https://api.openai.com/v1".into(),
            "gpt-4o-mini".into(),
        ),
        "openrouter" => (
            "https://openrouter.ai/api/v1".into(),
            "openai/gpt-4o-mini".into(),
        ),
        "ollama" => (
            "http://127.0.0.1:11434/v1".into(),
            "llama3.2".into(),
        ),
        "nvidia" | _ => (
            "https://integrate.api.nvidia.com/v1".into(),
            "nvidia/nemotron-3.5-super-vl-120b-a12b".into(),
        ),
    }
}

pub fn resolve_base_url() -> String {
    if let Ok(u) = std::env::var("OPENAI_BASE_URL") {
        if !u.trim().is_empty() {
            return u;
        }
    }
    let s = load_settings();
    if let Some(u) = s.openai_base_url.filter(|u| !u.trim().is_empty()) {
        return u;
    }
    if let Some(p) = s.provider {
        return apply_provider_defaults(&p).0;
    }
    "https://integrate.api.nvidia.com/v1".to_string()
}

pub fn resolve_model() -> String {
    if let Ok(m) = std::env::var("OPENAI_MODEL") {
        if !m.trim().is_empty() {
            return m;
        }
    }
    let s = load_settings();
    if let Some(m) = s.openai_model.filter(|m| !m.trim().is_empty()) {
        return m;
    }
    if let Some(m) = s.model_strong.filter(|m| !m.trim().is_empty()) {
        return m;
    }
    if let Some(p) = s.provider {
        return apply_provider_defaults(&p).1;
    }
    "nvidia/nemotron-3.5-super-vl-120b-a12b".to_string()
}
