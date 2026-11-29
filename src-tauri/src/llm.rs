use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use std::time::Duration;
use crate::app_settings;

#[derive(Error, Debug)]
pub enum LlmError {
    #[error("Falta OPENAI_API_KEY. Configurala desde Ajustes o .env")]
    MissingApiKey,
    #[error("Error de red/API: {0}")]
    Network(String),
    #[error("Rate limit (429)")]
    RateLimit,
    #[error("Respuesta invalida: {0}")]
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
struct ApiResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Choice {
    message: ChatMessage,
}

pub struct LlmClient {
    api_key: String,
    base_url: String,
    model: String,
    client: reqwest::Client,
}

impl LlmClient {
    pub fn from_env() -> Result<Self, LlmError> {
        let api_key = app_settings::resolve_api_key().ok_or(LlmError::MissingApiKey)?;
        let base_url = app_settings::resolve_base_url()
            .trim_end_matches('/')
            .to_string();
        let model = app_settings::resolve_model();
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| LlmError::Network(e.to_string()))?;
        Ok(Self {
            api_key,
            base_url,
            model,
            client,
        })
    }

    pub async fn chat(
        &self,
        messages: &[ChatMessage],
        tools: Option<&Value>,
    ) -> Result<(Option<String>, Option<Vec<ToolCall>>), LlmError> {
        let url = format!("{}/chat/completions", self.base_url);
        let mut body = json!({
            "model": self.model,
            "messages": messages,
            "temperature": 0.3,
        });
        if let Some(t) = tools {
            body["tools"] = t.clone();
            body["tool_choice"] = json!("auto");
        }

        let mut attempt = 0u32;
        loop {
            attempt += 1;
            let resp = self
                .client
                .post(&url)
                .bearer_auth(&self.api_key)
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

            let parsed: ApiResponse = serde_json::from_str(&text)
                .map_err(|e| LlmError::InvalidResponse(format!("{} | {}", e, text)))?;
            let msg = parsed
                .choices
                .into_iter()
                .next()
                .map(|c| c.message)
                .ok_or_else(|| LlmError::InvalidResponse("sin choices".into()))?;
            return Ok((msg.content, msg.tool_calls));
        }
    }
}

pub fn tool_definitions() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "organizar_carpeta",
                "description": "Organiza archivos de una carpeta por extension. Dry-run por defecto.",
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
                "description": "Busca archivos por nombre.",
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
                "description": "Lista contenido de un directorio permitido.",
                "parameters": {
                    "type": "object",
                    "properties": { "ruta": { "type": "string" } },
                    "required": ["ruta"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "leer_archivo",
                "description": "Lee archivo de texto permitido.",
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
                "description": "Escribe archivo. dry_run=true por defecto.",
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
                    "properties": { "nombre": { "type": "string" } },
                    "required": ["nombre"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "web_research",
                "description": "Investiga en la web.",
                "parameters": {
                    "type": "object",
                    "properties": { "query": { "type": "string" } },
                    "required": ["query"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "crear_contenido",
                "description": "Crea contenido de texto/codigo.",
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

pub fn system_prompt() -> String {
    "Eres un asistente de escritorio hibrido seguro. Usas herramientas solo en directorios permitidos. Para cambios, usa dry-run primero. Responde en espanol, claro y conciso.".into()
}
