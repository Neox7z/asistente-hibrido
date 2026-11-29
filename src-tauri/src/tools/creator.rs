use std::fs;
use crate::config::{resolve_user_alias, WORKSPACE};
use crate::security::{resolve_safe_path, sanitize_filename, ensure_parent_allowed, default_workspace};

pub fn crear_archivo(nombre_archivo: &str, contenido: &str, subcarpeta: &str) -> String {
    let safe_name = match sanitize_filename(nombre_archivo) {
        Ok(n) => n,
        Err(e) => return format!("Nombre invalido: {}", e),
    };

    let sub = subcarpeta.trim();
    let base_str = if sub.is_empty() {
        "documents".to_string()
    } else {
        resolve_user_alias(sub)
    };

    let base = match resolve_safe_path(&base_str) {
        Ok(p) => p,
        Err(_) => {
            // ultimo recurso: workspace
            WORKSPACE.clone()
        }
    };

    if let Err(e) = fs::create_dir_all(&base) {
        return format!("No se pudo crear el directorio: {}", e);
    }

    let target_path = base.join(&safe_name);

    if let Err(e) = ensure_parent_allowed(&target_path) {
        return format!("{}", e);
    }

    // Si resolve fallo parcialmente, forzar workspace
    let target_path = if resolve_safe_path(&target_path.to_string_lossy()).is_err() {
        let wp = default_workspace();
        let _ = fs::create_dir_all(&wp);
        wp.join(&safe_name)
    } else {
        target_path
    };

    match fs::write(&target_path, contenido) {
        Ok(_) => format!("Archivo creado: {}", target_path.display()),
        Err(e) => format!("No se pudo crear el archivo: {}", e),
    }
}
