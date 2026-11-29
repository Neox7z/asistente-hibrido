mod agent;
mod app_settings;
mod config;
mod llm;
mod memory;
mod security;
mod tools;
mod verify;

use agent::run_agent;
use app_settings::AppSettings;
use llm::ChatMessage;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

#[derive(Debug, Deserialize)]
pub struct SendRequest {
    pub message: String,
    pub history: Vec<ChatMessage>,
}

#[tauri::command]
async fn send_message(app: AppHandle, request: SendRequest) -> Result<String, String> {
    run_agent(app, request.message, request.history).await
}

#[tauri::command]
fn confirm_organize(ruta: String) -> String {
    tools::files::organizar_carpeta(&ruta, true)
}

#[tauri::command]
fn get_status() -> String {
    "ready".into()
}

#[tauri::command]
fn get_settings() -> Result<AppSettings, String> {
    let mut s = app_settings::load_settings();
    // no devolver key completa si quieres enmascarar — por ahora se muestra para edicion local
    if s.openai_base_url.is_none() {
        s.openai_base_url = Some(app_settings::resolve_base_url());
    }
    if s.openai_model.is_none() {
        s.openai_model = Some(app_settings::resolve_model());
    }
    if s.provider.is_none() {
        s.provider = Some("nvidia".into());
    }
    Ok(s)
}

#[tauri::command]
fn save_api_settings(settings: AppSettings) -> Result<String, String> {
    let mut s = settings;
    // Si elige provider y no URL, aplicar defaults
    if let Some(ref p) = s.provider {
        if s.openai_base_url.as_ref().map(|u| u.trim().is_empty()).unwrap_or(true) {
            let (url, model) = app_settings::apply_provider_defaults(p);
            s.openai_base_url = Some(url);
            if s.openai_model.as_ref().map(|m| m.trim().is_empty()).unwrap_or(true) {
                s.openai_model = Some(model);
            }
        }
    }
    app_settings::save_settings(&s)?;
    if let Some(ref key) = s.openai_api_key {
        if !key.trim().is_empty() {
            std::env::set_var("OPENAI_API_KEY", key.trim());
        }
    }
    if let Some(ref url) = s.openai_base_url {
        if !url.trim().is_empty() {
            std::env::set_var("OPENAI_BASE_URL", url.trim());
        }
    }
    if let Some(ref model) = s.openai_model {
        if !model.trim().is_empty() {
            std::env::set_var("OPENAI_MODEL", model.trim());
        }
    }
    if let Some(en) = s.memory_enabled {
        let _ = memory::set_enabled(en);
    }
    Ok("Configuracion guardada.".into())
}

#[tauri::command]
fn has_api_key() -> bool {
    app_settings::resolve_api_key().is_some()
}

#[tauri::command]
fn get_memory() -> String {
    memory::export_json()
}

#[tauri::command]
fn clear_memory(kind: Option<String>) -> Result<String, String> {
    memory::clear(kind.as_deref())
}

fn load_dotenv() {
    let _ = dotenvy::dotenv();
    if let Ok(cwd) = std::env::current_dir() {
        for candidate in [
            cwd.join(".env"),
            cwd.join("..").join(".env"),
            cwd.join("..").join("..").join(".env"),
        ] {
            if candidate.is_file() {
                let _ = dotenvy::from_path(&candidate);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for candidate in [dir.join(".env"), dir.join("..").join(".env")] {
                if candidate.is_file() {
                    let _ = dotenvy::from_path(&candidate);
                }
            }
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    load_dotenv();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            send_message,
            confirm_organize,
            get_status,
            get_settings,
            save_api_settings,
            has_api_key,
            get_memory,
            clear_memory
        ])
        .setup(|_app| {
            let _ = std::fs::create_dir_all(config::WORKSPACE.as_path());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Neox G");
}
