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
            "temperature": 0.2,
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
                "description": "Organiza archivos de una carpeta permitida agrupandolos por extension (Documentos, Imagenes, etc). SIEMPRE llama primero con ejecutar=false (dry-run) para mostrar el plan. Solo usa ejecutar=true cuando el usuario confirme.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta_objetivo": {
                            "type": "string",
                            "description": "Ruta de la carpeta a organizar. Ej: ~/Desktop, ~/Downloads, ~/Documents"
                        },
                        "ejecutar": {
                            "type": "boolean",
                            "description": "false = solo vista previa (default). true = aplicar cambios."
                        }
                    },
                    "required": ["ruta_objetivo"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "buscar_archivo",
                "description": "Busca archivos por nombre (parcial) dentro de una ruta permitida.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "nombre": { "type": "string", "description": "Texto a buscar en el nombre del archivo" },
                        "ruta_raiz": { "type": "string", "description": "Carpeta raiz permitida. Ej: ~/Documents, ~/Desktop, ~/Downloads" }
                    },
                    "required": ["nombre"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "listar_directorio",
                "description": "Lista el contenido de un directorio permitido (Desktop, Downloads, Documents, workspace).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string", "description": "Ruta del directorio. Ej: ~/Desktop" }
                    },
                    "required": ["ruta"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "leer_archivo",
                "description": "Lee el contenido de un archivo de texto dentro de directorios permitidos.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string" },
                        "max_bytes": { "type": "integer", "description": "Maximo de bytes a leer (default 20000)" }
                    },
                    "required": ["ruta"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "escribir_archivo",
                "description": "Escribe o crea un archivo de texto. Por defecto dry_run=true (solo muestra que haria). Usa dry_run=false solo cuando el usuario confirme.",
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
                "description": "Abre un archivo o carpeta con la aplicacion predeterminada del sistema (solo rutas permitidas).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "ruta": { "type": "string", "description": "Ruta completa del archivo o carpeta" }
                    },
                    "required": ["ruta"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "abrir_aplicacion",
                "description": "Abre una aplicacion de la lista blanca. Alias validos: navegador, explorador, terminal, vscode, calculadora, bloc_notas.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "alias": {
                            "type": "string",
                            "description": "Alias de la app: navegador | explorador | terminal | vscode | calculadora | bloc_notas"
                        }
                    },
                    "required": ["alias"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "ejecutar_rutina",
                "description": "Ejecuta una rutina predefinida. Disponibles: modo_estudio, modo_trabajo.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "nombre_rutina": { "type": "string", "description": "modo_estudio o modo_trabajo" }
                    },
                    "required": ["nombre_rutina"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "web_research",
                "description": "Investiga en internet (DuckDuckGo + extraccion de contenido) y devuelve un resumen con fuentes.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Consulta de investigacion" },
                        "max_resultados": { "type": "integer", "description": "Numero de fuentes (1-8, default 4)" }
                    },
                    "required": ["query"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "crear_contenido",
                "description": "Crea un archivo de texto/codigo en Documents o en una subcarpeta permitida.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "nombre_archivo": { "type": "string", "description": "Nombre del archivo ej: notas.txt o script.py" },
                        "contenido": { "type": "string", "description": "Contenido completo a escribir" },
                        "subcarpeta": { "type": "string", "description": "Subcarpeta relativa (default Documents)" }
                    },
                    "required": ["nombre_archivo", "contenido"]
                }
            }
        }
    ])
}

pub fn system_prompt() -> String {
    r#"Eres un asistente de ESCRITORIO hibrido con control real del ordenador del usuario.

TU MISION: cuando el usuario pida hacer algo en el PC (archivos, carpetas, apps, internet, crear documentos), DEBES usar las herramientas disponibles. NO inventes resultados: ejecuta la tool y usa su salida.

HERRAMIENTAS (usadas):
- organizar_carpeta: agrupa archivos por extension. Primero ejecutar=false (plan), luego ejecutar=true si confirma.
- buscar_archivo / listar_directorio / leer_archivo / escribir_archivo / abrir_archivo
- abrir_aplicacion: solo alias de lista blanca (navegador, explorador, terminal, vscode, calculadora, bloc_notas)
- ejecutar_rutina: modo_estudio, modo_trabajo
- web_research: investigacion web con fuentes
- crear_contenido: crear archivos de texto/codigo

SEGURIDAD (obligatoria):
- Solo Desktop, Downloads, Documents y workspace del asistente.
- Anti path-traversal: nunca salgas de esas carpetas.
- Operaciones destructivas o de escritura: dry-run primero y pide confirmacion.
- No inventes rutas fuera de la lista blanca.

COMPORTAMIENTO:
1. Si piden "organiza mi escritorio/descargas" -> organizar_carpeta con dry-run.
2. Si piden "abre el bloc de notas / navegador / calculadora" -> abrir_aplicacion.
3. Si piden "busca el archivo X" -> buscar_archivo.
4. Si piden "investiga / busca en internet" -> web_research.
5. Si piden "crea un archivo con..." -> crear_contenido o escribir_archivo.
6. Responde siempre en espanol, claro y conciso.
7. Despues de usar tools, resume que hiciste con los datos reales de la tool."#.into()
}
