//! Memoria local persistente de Neox G (preferencias + notas de proyecto).
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAX_NOTES: usize = 80;
const MAX_NOTE_LEN: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemoryStore {
    pub enabled: bool,
    pub preferences: Vec<String>,
    pub project_notes: Vec<String>,
    pub session_facts: Vec<String>,
}

fn memory_path() -> PathBuf {
    let base = dirs::config_dir()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
        .join("neox_g");
    let _ = fs::create_dir_all(&base);
    base.join("memory.json")
}

pub fn load() -> MemoryStore {
    let path = memory_path();
    if path.is_file() {
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(mut m) = serde_json::from_str::<MemoryStore>(&data) {
                if m.preferences.len() > MAX_NOTES {
                    m.preferences.truncate(MAX_NOTES);
                }
                if m.project_notes.len() > MAX_NOTES {
                    m.project_notes.truncate(MAX_NOTES);
                }
                return m;
            }
        }
    }
    MemoryStore {
        enabled: true,
        ..Default::default()
    }
}

pub fn save(store: &MemoryStore) -> Result<(), String> {
    let path = memory_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let data = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    fs::write(path, data).map_err(|e| e.to_string())
}

fn looks_sensitive(s: &str) -> bool {
    let l = s.to_lowercase();
    l.contains("api_key")
        || l.contains("apikey")
        || l.contains("password")
        || l.contains("secret")
        || l.contains("token")
        || l.contains("nvapi-")
        || l.contains("sk-")
}

pub fn remember(kind: &str, text: &str) -> Result<String, String> {
    let t = text.trim();
    if t.is_empty() {
        return Err("Nota vacia".into());
    }
    if looks_sensitive(t) {
        return Err("No se guardan secretos ni credenciales en memoria".into());
    }
    let mut m = load();
    if !m.enabled {
        return Err("Memoria desactivada".into());
    }
    let clipped: String = t.chars().take(MAX_NOTE_LEN).collect();
    let list = match kind {
        "preference" | "preferencia" => &mut m.preferences,
        "project" | "proyecto" => &mut m.project_notes,
        _ => &mut m.session_facts,
    };
    list.retain(|x| x != &clipped);
    list.insert(0, clipped);
    if list.len() > MAX_NOTES {
        list.truncate(MAX_NOTES);
    }
    save(&m)?;
    Ok(format!("Guardado en memoria ({})", kind))
}

pub fn clear(kind: Option<&str>) -> Result<String, String> {
    let mut m = load();
    match kind {
        Some("preference") | Some("preferencia") => m.preferences.clear(),
        Some("project") | Some("proyecto") => m.project_notes.clear(),
        Some("session") => m.session_facts.clear(),
        _ => {
            m.preferences.clear();
            m.project_notes.clear();
            m.session_facts.clear();
        }
    }
    save(&m)?;
    Ok("Memoria limpiada".into())
}

pub fn set_enabled(enabled: bool) -> Result<String, String> {
    let mut m = load();
    m.enabled = enabled;
    save(&m)?;
    Ok(if enabled {
        "Memoria activada".into()
    } else {
        "Memoria desactivada".into()
    })
}

pub fn summary_for_prompt() -> String {
    let m = load();
    if !m.enabled {
        return String::new();
    }
    let mut parts = Vec::new();
    if !m.preferences.is_empty() {
        parts.push(format!(
            "Preferencias: {}",
            m.preferences.iter().take(8).cloned().collect::<Vec<_>>().join(" | ")
        ));
    }
    if !m.project_notes.is_empty() {
        parts.push(format!(
            "Proyectos: {}",
            m.project_notes.iter().take(8).cloned().collect::<Vec<_>>().join(" | ")
        ));
    }
    if !m.session_facts.is_empty() {
        parts.push(format!(
            "Notas: {}",
            m.session_facts.iter().take(5).cloned().collect::<Vec<_>>().join(" | ")
        ));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("\n\n[Memoria local Neox G]\n{}", parts.join("\n"))
    }
}

pub fn export_json() -> String {
    serde_json::to_string_pretty(&load()).unwrap_or_else(|_| "{}".into())
}
