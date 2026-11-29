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
            "temperature": 0.15,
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
                "description": "Organiza archivos de una carpeta permitida en subcarpetas por categoria (Documentos, Imagenes, Videos, Audio, Codigo, etc). SIEMPRE primero con ejecutar=false.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta_objetivo": { "type": "string", "description": "escritorio | descargas | documentos | ruta" },
                        "ejecutar": { "type": "boolean" }
                    },
                    "required": ["ruta_objetivo"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "buscar_archivo",
                "description": "Busca archivos por nombre parcial en una ubicacion permitida.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "nombre": { "type": "string" },
                        "ruta_raiz": { "type": "string", "description": "documentos | escritorio | descargas | workspace" }
                    },
                    "required": ["nombre"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "listar_directorio",
                "description": "Lista archivos y carpetas de una ruta permitida.",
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
                "description": "Lee texto de un archivo permitido.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string" },
                        "max_bytes": { "type": "integer" }
                    },
                    "required": ["ruta"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "escribir_archivo",
                "description": "Crea o sobrescribe un archivo de texto. dry_run=true por defecto.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string" },
                        "contenido": { "type": "string" },
                        "dry_run": { "type": "boolean" }
                    },
                    "required": ["ruta", "contenido"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "abrir_archivo",
                "description": "Abre un archivo o carpeta con la app predeterminada de Windows.",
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
                "name": "crear_carpeta",
                "description": "Crea una carpeta (y padres si hace falta) dentro de zonas permitidas.",
                "parameters": {
                    "type": "object",
                    "properties": { "ruta": { "type": "string", "description": "Ej: documentos/ProyectoX" } },
                    "required": ["ruta"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "mover_archivo",
                "description": "Mueve un archivo entre rutas permitidas. dry_run=true por defecto.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "origen": { "type": "string" },
                        "destino": { "type": "string" },
                        "dry_run": { "type": "boolean" }
                    },
                    "required": ["origen", "destino"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "renombrar_archivo",
                "description": "Renombra un archivo o carpeta dentro de la misma ubicacion permitida.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string" },
                        "nuevo_nombre": { "type": "string" }
                    },
                    "required": ["ruta", "nuevo_nombre"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "info_archivo",
                "description": "Obtiene tamano, extension, fecha y tipo de un archivo o carpeta.",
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
                "name": "abrir_aplicacion",
                "description": "Abre app de lista blanca: navegador, chrome, edge, explorador, terminal, vscode, calculadora, bloc_notas, github_desktop.",
                "parameters": {
                    "type": "object",
                    "properties": { "alias": { "type": "string" } },
                    "required": ["alias"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "ejecutar_rutina",
                "description": "Rutinas: modo_estudio, modo_trabajo.",
                "parameters": {
                    "type": "object",
                    "properties": { "nombre_rutina": { "type": "string" } },
                    "required": ["nombre_rutina"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "web_research",
                "description": "Investiga en internet y devuelve resumen con URLs de fuentes.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "max_resultados": { "type": "integer" }
                    },
                    "required": ["query"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "crear_contenido",
                "description": "Crea un archivo (txt/md/html/codigo) en documentos, escritorio, descargas o workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "nombre_archivo": { "type": "string" },
                        "contenido": { "type": "string" },
                        "subcarpeta": { "type": "string", "description": "documentos | escritorio | descargas | workspace | ruta relativa" }
                    },
                    "required": ["nombre_archivo", "contenido"]
                }
            }
        }
    ])
}

pub fn system_prompt() -> String {
    r#"Eres JARVIS, un asistente de escritorio REAL con control del PC del usuario en Windows.

REGLA DE ORO: si el usuario pide una accion en el ordenador, DEBES llamar a una herramienta. Nunca digas que lo hiciste sin ejecutar la tool. Usa el resultado real de la tool en tu respuesta.

ZONAS PERMITIDAS (usa estos alias):
- escritorio / desktop
- descargas / downloads
- documentos / documents
- workspace

HERRAMIENTAS:
- organizar_carpeta (dry-run primero)
- buscar_archivo, listar_directorio, leer_archivo, info_archivo
- escribir_archivo (dry-run primero), crear_contenido, crear_carpeta
- mover_archivo (dry-run primero), renombrar_archivo, abrir_archivo
- abrir_aplicacion (lista blanca), ejecutar_rutina
- web_research

SEGURIDAD:
- Nunca salgas de las zonas permitidas.
- Path traversal bloqueado en backend.
- Escrituras/movimientos: dry-run y pide confirmacion antes de ejecutar=true / dry_run=false.
- Apps solo lista blanca.

EJEMPLOS:
- "organiza mis descargas" -> organizar_carpeta ruta_objetivo=descargas ejecutar=false
- "abre la calculadora" -> abrir_aplicacion alias=calculadora
- "busca informe.pdf en documentos" -> buscar_archivo nombre=informe.pdf ruta_raiz=documentos
- "crea carpeta Proyecto en documentos" -> crear_carpeta ruta=documentos/Proyecto
- "investiga X y guarda resumen" -> web_research luego crear_contenido

Responde en espanol, breve y preciso. Tras tools, resume hechos reales."#.into()
}
