use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use std::time::Duration;
use crate::app_settings;

#[derive(Error, Debug)]
pub enum LlmError {
    #[error("Falta OPENAI_API_KEY. Configurala desde el menu de ajustes de la aplicacion o en un archivo .env local.")]
    MissingApiKey,
    #[error("Error de red/API: {0}")]
    Network(String),
    #[error("Rate limit (429)")]
    RateLimit,
    #[error("Respuesta invalida del modelo: {0}")]
    InvalidResponse(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolFunction {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<Choice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Choice {
    pub message: ChatMessage,
    pub finish_reason: Option<String>,
}

fn client() -> Result<reqwest::Client, LlmError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| LlmError::Network(e.to_string()))
}

fn api_config() -> Result<(String, String, String), LlmError> {
    let settings = app_settings::load_settings();
    let key = settings
        .api_key
        .filter(|k| !k.trim().is_empty())
        .or_else(|| std::env::var("OPENAI_API_KEY").ok().filter(|k| !k.trim().is_empty()))
        .ok_or(LlmError::MissingApiKey)?;
    let base = settings
        .base_url
        .filter(|u| !u.trim().is_empty())
        .or_else(|| std::env::var("OPENAI_BASE_URL").ok())
        .unwrap_or_else(|| "https://integrate.api.nvidia.com/v1".to_string());
    let model = settings
        .model
        .filter(|m| !m.trim().is_empty())
        .or_else(|| std::env::var("OPENAI_MODEL").ok())
        .unwrap_or_else(|| "nvidia/nemotron-3.5-super-vl-120b-a12b".to_string());
    Ok((key, base.trim_end_matches('/').to_string(), model))
}

pub fn tool_definitions() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "organizar_carpeta",
                "description": "Organiza archivos de una carpeta por extension. Por defecto dry-run.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta_objetivo": { "type": "string" },
                        "ejecutar": { "type": "boolean", "default": false }
                    },
                    "required": ["ruta_objetivo"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "buscar_archivo",
                "description": "Busca archivos por nombre dentro de una ruta permitida.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "nombre": { "type": "string" },
                        "ruta_raiz": { "type": "string" }
                    },
                    "required": ["nombre", "ruta_raiz"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "listar_directorio",
                "description": "Lista el contenido de un directorio permitido.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string" }
                    },
                    "required": ["ruta"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "leer_archivo",
                "description": "Lee un archivo de texto dentro de rutas permitidas.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string" },
                        "max_bytes": { "type": "integer", "default": 20000 }
                    },
                    "required": ["ruta"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "escribir_archivo",
                "description": "Escribe un archivo de texto. dry_run=true por defecto.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string" },
                        "contenido": { "type": "string" },
                        "dry_run": { "type": "boolean", "default": true }
                    },
                    "required": ["ruta", "contenido"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "abrir_aplicacion",
                "description": "Abre una aplicacion permitida.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "nombre": { "type": "string" }
                    },
                    "required": ["nombre"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "web_research",
                "description": "Busca informacion en la web y resume resultados.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" }
                    },
                    "required": ["query"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "crear_contenido",
                "description": "Genera un borrador de contenido (texto/codigo) y lo guarda si se indica ruta.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "tipo": { "type": "string" },
                        "instruccion": { "type": "string" },
                        "ruta_destino": { "type": "string" }
                    },
                    "required": ["tipo", "instruccion"]
                }
            }
        }
    ])
}

pub async fn chat_completion(
    messages: &[ChatMessage],
    use_tools: bool,
) -> Result<ChatMessage, LlmError> {
    let (api_key, base_url, model) = api_config()?;
    let url = format!("{}/chat/completions", base_url);

    let mut body = json!({
        "model": model,
        "messages": messages,
        "temperature": 0.3,
    });
    if use_tools {
        body["tools"] = tool_definitions();
        body["tool_choice"] = json!("auto");
    }

    let client = client()?;
    let mut attempt = 0;
    loop {
        attempt += 1;
        let resp = client
            .post(&url)
            .bearer_auth(&api_key)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| LlmError::Network(e.to_string()))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| LlmError::Network(e.to_string()))?;

        if status.as_u16() == 429 {
            if attempt >= 4 {
                return Err(LlmError::RateLimit);
            }
            tokio::time::sleep(Duration::from_secs(2u64.pow(attempt))).await;
            continue;
        }
        if !status.is_success() {
            return Err(LlmError::Network(format!("HTTP {}: {}", status, text)));
        }

        let parsed: ChatResponse = serde_json::from_str(&text)
            .map_err(|e| LlmError::InvalidResponse(format!("{} | body={}", e, text)))?;
        let msg = parsed
            .choices
            .into_iter()
            .next()
            .map(|c| c.message)
            .ok_or_else(|| LlmError::InvalidResponse("sin choices".into()))?;
        return Ok(msg);
    }
}

pub fn system_prompt() -> String {
    "Eres un asistente de escritorio hibrido seguro. Usas herramientas locales solo dentro de directorios permitidos. No inventes rutas. Para cambios destructivos o escritura, usa dry-run primero y pide confirmacion. Responde en espanol de forma clara y concisa.".to_string()
}
