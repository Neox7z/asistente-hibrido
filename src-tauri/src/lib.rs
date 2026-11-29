mod config;
mod security;
mod llm;
mod tools;
mod agent;
mod app_settings;

use llm::ChatMessage;
use serde::{Deserialize, Serialize};
use app_settings::AppSettings;

#[derive(Debug, Serialize, Deserialize)]
struct ChatRequest {
    message: String,
    history: Vec<ChatMessage>,
}

#[tauri::command]
async fn send_message(
    app: tauri::AppHandle,
    request: ChatRequest,
) -> Result<String, String> {
    agent::run_agent(app, request.message, request.history).await
}

#[tauri::command]
fn confirm_organize(ruta: String) -> Result<String, String> {
    Ok(tools::files::organizar_carpeta(&ruta, true))
}

#[tauri::command]
fn get_status() -> String {
    "ready".to_string()
}

#[tauri::command]
fn get_settings() -> Result<AppSettings, String> {
    let mut s = app_settings::load_settings();
    if s.openai_api_key.is_none() {
        if let Some(k) = app_settings::resolve_api_key() {
            s.openai_api_key = Some(k);
        }
    }
    if s.openai_base_url.is_none() {
        s.openai_base_url = Some(app_settings::resolve_base_url());
    }
    if s.openai_model.is_none() {
        s.openai_model = Some(app_settings::resolve_model());
    }
    Ok(s)
}

#[tauri::command]
fn save_api_settings(settings: AppSettings) -> Result<String, String> {
    app_settings::save_settings(&settings)?;
    if let Some(ref key) = settings.openai_api_key {
        if !key.trim().is_empty() {
            std::env::set_var("OPENAI_API_KEY", key.trim());
        }
    }
    if let Some(ref url) = settings.openai_base_url {
        if !url.trim().is_empty() {
            std::env::set_var("OPENAI_BASE_URL", url.trim());
        }
    }
    if let Some(ref model) = settings.openai_model {
        if !model.trim().is_empty() {
            std::env::set_var("OPENAI_MODEL", model.trim());
        }
    }
    Ok("Configuracion guardada correctamente.".to_string())
}

#[tauri::command]
fn has_api_key() -> bool {
    app_settings::resolve_api_key().is_some()
}

fn load_dotenv() {
    let _ = dotenvy::dotenv();
    if let Ok(cwd) = std::env::current_dir() {
        let parent_env = cwd.join("..").join(".env");
        if parent_env.is_file() {
            let _ = dotenvy::from_path(&parent_env);
        }
        let grand_env = cwd.join("..").join("..").join(".env");
        if grand_env.is_file() {
            let _ = dotenvy::from_path(&grand_env);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for candidate in [
                dir.join(".env"),
                dir.join("..").join(".env"),
                dir.join("..").join("..").join(".env"),
            ] {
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
            has_api_key
        ])
        .setup(|_app| {
            let _ = std::fs::create_dir_all(config::WORKSPACE.as_path());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
