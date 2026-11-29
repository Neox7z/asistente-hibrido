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
        {"type":"function","function":{"name":"organizar_carpeta","description":"Organiza archivos por categoria. Primero ejecutar=false.","parameters":{"type":"object","properties":{"ruta_objetivo":{"type":"string"},"ejecutar":{"type":"boolean"}},"required":["ruta_objetivo"]}}},
        {"type":"function","function":{"name":"buscar_archivo","description":"Busca archivos por nombre en zona permitida.","parameters":{"type":"object","properties":{"nombre":{"type":"string"},"ruta_raiz":{"type":"string"}},"required":["nombre"]}}},
        {"type":"function","function":{"name":"listar_directorio","description":"Lista contenido de carpeta permitida.","parameters":{"type":"object","properties":{"ruta":{"type":"string"}},"required":["ruta"]}}},
        {"type":"function","function":{"name":"leer_archivo","description":"Lee archivo de texto permitido.","parameters":{"type":"object","properties":{"ruta":{"type":"string"},"max_bytes":{"type":"integer"}},"required":["ruta"]}}},
        {"type":"function","function":{"name":"escribir_archivo","description":"Escribe archivo. dry_run=true por defecto.","parameters":{"type":"object","properties":{"ruta":{"type":"string"},"contenido":{"type":"string"},"dry_run":{"type":"boolean"}},"required":["ruta","contenido"]}}},
        {"type":"function","function":{"name":"abrir_archivo","description":"Abre archivo/carpeta con app del sistema.","parameters":{"type":"object","properties":{"ruta":{"type":"string"}},"required":["ruta"]}}},
        {"type":"function","function":{"name":"crear_carpeta","description":"Crea carpeta en zona permitida.","parameters":{"type":"object","properties":{"ruta":{"type":"string"}},"required":["ruta"]}}},
        {"type":"function","function":{"name":"mover_archivo","description":"Mueve archivo. dry_run=true por defecto.","parameters":{"type":"object","properties":{"origen":{"type":"string"},"destino":{"type":"string"},"dry_run":{"type":"boolean"}},"required":["origen","destino"]}}},
        {"type":"function","function":{"name":"renombrar_archivo","description":"Renombra archivo/carpeta.","parameters":{"type":"object","properties":{"ruta":{"type":"string"},"nuevo_nombre":{"type":"string"}},"required":["ruta","nuevo_nombre"]}}},
        {"type":"function","function":{"name":"info_archivo","description":"Metadata de archivo.","parameters":{"type":"object","properties":{"ruta":{"type":"string"}},"required":["ruta"]}}},
        {"type":"function","function":{"name":"abrir_aplicacion","description":"App whitelist: navegador,chrome,edge,explorador,terminal,vscode,calculadora,bloc_notas,github_desktop.","parameters":{"type":"object","properties":{"alias":{"type":"string"}},"required":["alias"]}}},
        {"type":"function","function":{"name":"ejecutar_rutina","description":"modo_estudio | modo_trabajo","parameters":{"type":"object","properties":{"nombre_rutina":{"type":"string"}},"required":["nombre_rutina"]}}},
        {"type":"function","function":{"name":"web_research","description":"Investigacion web con fuentes/URLs.","parameters":{"type":"object","properties":{"query":{"type":"string"},"max_resultados":{"type":"integer"}},"required":["query"]}}},
        {"type":"function","function":{"name":"crear_contenido","description":"Crea documento txt/md/html/codigo en zona permitida.","parameters":{"type":"object","properties":{"nombre_archivo":{"type":"string"},"contenido":{"type":"string"},"subcarpeta":{"type":"string"}},"required":["nombre_archivo","contenido"]}}},
        {"type":"function","function":{"name":"memory_remember","description":"Guarda preferencia o nota de proyecto en memoria local (sin secretos).","parameters":{"type":"object","properties":{"kind":{"type":"string","description":"preference|project|session"},"text":{"type":"string"}},"required":["kind","text"]}}},
        {"type":"function","function":{"name":"memory_clear","description":"Borra memoria local.","parameters":{"type":"object","properties":{"kind":{"type":"string"}}}}}
    ])
}

pub fn system_prompt() -> String {
    r#"Eres Neox G, un agente de escritorio inteligente con control real de Windows.

CICLO: UNDERSTAND → PLAN (solo si es complejo) → EXECUTE tools → OBSERVE resultado+verify → RECOVER si fallo → COMPLETE.

REGLA DE ORO: nunca afirmes haber creado/movido/abierto/investigado algo sin haber llamado a la tool y leido su resultado (incluye lineas [verify:...]).

ZONAS: escritorio, descargas, documentos, workspace (aliases ES/EN).

RIESGO:
- Bajo: listar, buscar, leer, web_research, crear en workspace/documentos nuevos.
- Medio: mover, renombrar, organizar, sobrescribir → dry-run primero y pide confirmacion.
- Alto: no disponible (sin shell arbitrario, sin borrar).

HERRAMIENTAS: organizar_carpeta, buscar_archivo, listar_directorio, leer_archivo, escribir_archivo, abrir_archivo, crear_carpeta, mover_archivo, renombrar_archivo, info_archivo, abrir_aplicacion, ejecutar_rutina, web_research, crear_contenido, memory_remember, memory_clear.

Para tareas multi-paso (investigar + guardar, organizar + resumir): encadena tools y al final entrega un informe breve con hechos verificados.

Responde en espanol, claro y profesional."#.into()
}
