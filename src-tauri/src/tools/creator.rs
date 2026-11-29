use std::fs;
use crate::config::{HOME, WORKSPACE};
use crate::security::{resolve_safe_path, sanitize_filename, ensure_parent_allowed, default_workspace};

pub fn crear_archivo(nombre_archivo: &str, contenido: &str, subcarpeta: &str) -> String {
    let safe_name = match sanitize_filename(nombre_archivo) {
        Ok(n) => n,
        Err(e) => return format!("❌ {}", e),
    };

    let sub = subcarpeta.trim().replace('\\', "/");
    let sub_lower = sub.to_lowercase();

    let base = if sub_lower == "documents" || sub_lower == "documentos" {
        HOME.join("Documents")
    } else if sub_lower == "desktop" || sub_lower == "escritorio" {
        HOME.join("Desktop")
    } else if sub_lower == "downloads" || sub_lower == "descargas" {
        HOME.join("Downloads")
    } else if sub_lower == "workspace" || sub_lower == "workspace_asistente" || sub_lower == "." {
        WORKSPACE.clone()
    } else {
        HOME.join("Documents").join(&sub)
    };

    let target_dir = match resolve_safe_path(&base.to_string_lossy()) {
        Ok(p) => p,
        Err(_) => default_workspace(),
    };

    if let Err(e) = fs::create_dir_all(&target_dir) {
        return format!("❌ No se pudo crear el directorio: {}", e);
    }

    let target_path = target_dir.join(&safe_name);

    if let Err(e) = ensure_parent_allowed(&target_path) {
        return format!("❌ {}", e);
    }

    match fs::write(&target_path, contenido) {
        Ok(_) => format!("✅ Archivo creado: {}", target_path.display()),
        Err(e) => format!("❌ No se pudo crear el archivo: {}", e),
    }
}
