//! Verificacion post-accion independiente del LLM.
use crate::config::resolve_user_alias;
use crate::security::resolve_safe_path;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub enum VerifyStatus {
    Verified,
    ExecutedUnverified,
    Failed,
    NeedsAuth,
    Partial,
}

impl VerifyStatus {
    pub fn label(&self) -> &'static str {
        match self {
            VerifyStatus::Verified => "verificado",
            VerifyStatus::ExecutedUnverified => "ejecutado_no_verificable",
            VerifyStatus::Failed => "fallido",
            VerifyStatus::NeedsAuth => "pendiente_autorizacion",
            VerifyStatus::Partial => "parcial",
        }
    }
}

pub fn path_exists_allowed(ruta: &str) -> bool {
    let aliased = resolve_user_alias(ruta);
    match resolve_safe_path(&aliased) {
        Ok(p) => p.exists(),
        Err(_) => false,
    }
}

pub fn file_contains(ruta: &str, needle: &str) -> bool {
    let aliased = resolve_user_alias(ruta);
    let path = match resolve_safe_path(&aliased) {
        Ok(p) => p,
        Err(_) => return false,
    };
    match fs::read_to_string(&path) {
        Ok(s) => s.contains(needle),
        Err(_) => false,
    }
}

/// Analiza el resultado de una tool y, si aplica, verifica en disco.
pub fn verify_tool_result(tool: &str, args_json: &str, result: &str) -> (VerifyStatus, String) {
    let lower = result.to_lowercase();
    if lower.contains("no permitida")
        || lower.contains("denegado")
        || lower.contains("error")
        || lower.contains("fall")
        || lower.contains("invalido")
        || lower.contains("no existe")
        || lower.contains("desconocida")
    {
        // dry-run no es fallo
        if lower.contains("dry-run") || lower.contains("vista previa") {
            return (
                VerifyStatus::NeedsAuth,
                format!("[verify:{}] requiere confirmacion del usuario", tool),
            );
        }
        return (
            VerifyStatus::Failed,
            format!("[verify:{}] resultado indica fallo", tool),
        );
    }

    let args: serde_json::Value =
        serde_json::from_str(args_json).unwrap_or(serde_json::json!({}));

    match tool {
        "crear_carpeta" | "folder_create" => {
            let ruta = args
                .get("ruta")
                .or_else(|| args.get("path"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if path_exists_allowed(ruta) {
                (
                    VerifyStatus::Verified,
                    format!("[verify] carpeta existe: {}", ruta),
                )
            } else {
                (
                    VerifyStatus::Failed,
                    format!("[verify] carpeta NO encontrada tras crear: {}", ruta),
                )
            }
        }
        "escribir_archivo" | "file_create" | "crear_contenido" | "crear_archivo"
        | "document_create" => {
            if lower.contains("dry-run") {
                return (
                    VerifyStatus::NeedsAuth,
                    "[verify] escritura en dry-run".into(),
                );
            }
            let ruta = args
                .get("ruta")
                .or_else(|| args.get("path"))
                .or_else(|| args.get("nombre_archivo"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            // crear_contenido guarda en subcarpeta; parse result path if present
            if let Some(idx) = result.find(':') {
                let maybe = result[idx + 1..].trim();
                if Path::new(maybe).exists() {
                    return (
                        VerifyStatus::Verified,
                        format!("[verify] archivo existe: {}", maybe),
                    );
                }
            }
            if !ruta.is_empty() && path_exists_allowed(ruta) {
                (
                    VerifyStatus::Verified,
                    format!("[verify] archivo existe: {}", ruta),
                )
            } else if lower.contains("creado") || lower.contains("escrito") {
                (
                    VerifyStatus::ExecutedUnverified,
                    "[verify] backend reporto exito; ruta no revalidada".into(),
                )
            } else {
                (VerifyStatus::Partial, "[verify] no se pudo confirmar".into())
            }
        }
        "mover_archivo" | "file_move" | "renombrar_archivo" | "file_rename" => {
            if lower.contains("dry-run") {
                return (
                    VerifyStatus::NeedsAuth,
                    "[verify] operacion en dry-run".into(),
                );
            }
            if lower.contains("movido") || lower.contains("renombrado") {
                (
                    VerifyStatus::ExecutedUnverified,
                    "[verify] operacion reportada; revisar rutas en mensaje".into(),
                )
            } else {
                (VerifyStatus::Partial, "[verify] estado ambiguo".into())
            }
        }
        "web_research" | "web_search" | "investigar_internet" => {
            if lower.contains("http://") || lower.contains("https://") || lower.contains("fuente")
            {
                (
                    VerifyStatus::Verified,
                    "[verify] investigacion con fuentes/URLs".into(),
                )
            } else if lower.contains("no se encontraron") {
                (VerifyStatus::Failed, "[verify] sin resultados web".into())
            } else {
                (
                    VerifyStatus::ExecutedUnverified,
                    "[verify] respuesta web sin URLs claras".into(),
                )
            }
        }
        "abrir_aplicacion" | "app_launch" => {
            if lower.contains("lanzada") {
                (
                    VerifyStatus::ExecutedUnverified,
                    "[verify] launch solicitado (OS no confirma foco de ventana)".into(),
                )
            } else {
                (VerifyStatus::Failed, "[verify] app no lanzada".into())
            }
        }
        "organizar_carpeta" | "file_organize" => {
            if lower.contains("dry-run") || lower.contains("vista previa") {
                (
                    VerifyStatus::NeedsAuth,
                    "[verify] organizacion pendiente de confirmacion".into(),
                )
            } else if lower.contains("terminada") || lower.contains("ok") {
                (
                    VerifyStatus::ExecutedUnverified,
                    "[verify] organizacion reportada".into(),
                )
            } else {
                (VerifyStatus::Partial, "[verify] organizar: estado mixto".into())
            }
        }
        _ => (
            VerifyStatus::ExecutedUnverified,
            format!("[verify:{}] sin verificador especifico", tool),
        ),
    }
}
