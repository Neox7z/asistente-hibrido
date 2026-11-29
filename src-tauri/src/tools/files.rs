use crate::security::{resolve_safe_path, safe_move, is_path_allowed};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub fn organizar_carpeta(ruta: &str, ejecutar: bool) -> String {
    let path = match resolve_safe_path(ruta) {
        Ok(p) => p,
        Err(e) => return format!("Ruta no permitida: {}", e),
    };
    if !path.is_dir() {
        return format!("No es una carpeta: {}", path.display());
    }

    let entries = match fs::read_dir(&path) {
        Ok(e) => e,
        Err(e) => return format!("No se pudo leer la carpeta: {}", e),
    };

    let mut moves: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut skipped = 0usize;

    for entry in entries.flatten() {
        let src = entry.path();
        if src.is_dir() {
            skipped += 1;
            continue;
        }
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("sin_extension")
            .to_lowercase();
        let dest_dir = path.join(&ext);
        let file_name = match src.file_name() {
            Some(n) => n,
            None => {
                skipped += 1;
                continue;
            }
        };
        let dest = dest_dir.join(file_name);
        if src == dest {
            continue;
        }
        moves.push((src, dest));
    }

    if moves.is_empty() {
        return format!(
            "No hay archivos para organizar en {} (omitidos: {})",
            path.display(),
            skipped
        );
    }

    if !ejecutar {
        let mut preview = String::from(format!(
            "Vista previa (dry-run) — {} movimientos:\n",
            moves.len()
        ));
        for (s, d) in moves.iter().take(30) {
            preview.push_str(&format!("  {} -> {}\n", s.display(), d.display()));
        }
        if moves.len() > 30 {
            preview.push_str(&format!("  ... y {} mas\n", moves.len() - 30));
        }
        preview.push_str("\nConfirma con ejecutar=true para aplicar.");
        return preview;
    }

    let mut ok = 0usize;
    let mut err = 0usize;
    let mut log = String::new();
    for (src, dest) in &moves {
        if let Some(parent) = dest.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                err += 1;
                log.push_str(&format!("mkdir {}: {}\n", parent.display(), e));
                continue;
            }
        }
        match safe_move(src, dest) {
            Ok(()) => {
                ok += 1;
                log.push_str(&format!("OK {} -> {}\n", src.display(), dest.display()));
            }
            Err(e) => {
                err += 1;
                log.push_str(&format!("ERR {} -> {}: {}\n", src.display(), dest.display(), e));
            }
        }
    }
    format!(
        "Organizacion terminada: {} ok, {} error, {} omitidos\n{}",
        ok, err, skipped, log
    )
}

pub fn buscar_archivo(nombre: &str, raiz: &str) -> String {
    let root = match resolve_safe_path(raiz) {
        Ok(p) => p,
        Err(e) => return format!("Ruta no permitida: {}", e),
    };
    let needle = nombre.to_lowercase();
    let mut found: Vec<String> = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        let rd = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                if is_path_allowed(&p) {
                    stack.push(p);
                }
            } else if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if name.to_lowercase().contains(&needle) {
                    found.push(p.display().to_string());
                    if found.len() >= 50 {
                        break;
                    }
                }
            }
        }
        if found.len() >= 50 {
            break;
        }
    }
    if found.is_empty() {
        format!("No se encontraron archivos con '{}'", nombre)
    } else {
        format!(
            "{} resultados para '{}':\n{}",
            found.len(),
            nombre,
            found.join("\n")
        )
    }
}

pub fn listar_directorio(ruta: &str) -> String {
    let path = match resolve_safe_path(ruta) {
        Ok(p) => p,
        Err(e) => return format!("Ruta no permitida: {}", e),
    };
    if !path.is_dir() {
        return format!("No es una carpeta: {}", path.display());
    }
    let mut lines = Vec::new();
    match fs::read_dir(&path) {
        Ok(rd) => {
            for entry in rd.flatten() {
                let p = entry.path();
                let kind = if p.is_dir() { "[DIR]" } else { "[FILE]" };
                lines.push(format!("{} {}", kind, p.display()));
            }
        }
        Err(e) => return format!("Error: {}", e),
    }
    if lines.is_empty() {
        format!("Carpeta vacia: {}", path.display())
    } else {
        format!("Contenido de {}:\n{}", path.display(), lines.join("\n"))
    }
}

pub fn leer_archivo(ruta: &str, max_bytes: usize) -> String {
    let path = match resolve_safe_path(ruta) {
        Ok(p) => p,
        Err(e) => return format!("Ruta no permitida: {}", e),
    };
    if !path.is_file() {
        return format!("No es un archivo: {}", path.display());
    }
    match fs::read(&path) {
        Ok(bytes) => {
            let take = max_bytes.min(bytes.len()).min(100_000);
            match String::from_utf8(bytes[..take].to_vec()) {
                Ok(s) => {
                    if take < bytes.len() {
                        format!("{}\n\n... (truncado, {} de {} bytes)", s, take, bytes.len())
                    } else {
                        s
                    }
                }
                Err(_) => format!("El archivo no es texto UTF-8 valido"),
            }
        }
        Err(e) => format!("No se pudo leer: {}", e),
    }
}

pub fn escribir_archivo(ruta: &str, contenido: &str, dry_run: bool) -> String {
    let path = match resolve_safe_path(ruta) {
        Ok(p) => p,
        Err(e) => return format!("Ruta no permitida: {}", e),
    };
    if dry_run {
        return format!(
            "Dry-run: se escribirian {} bytes en {}",
            contenido.len(),
            path.display()
        );
    }
    if let Some(parent) = path.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            return format!("No se pudo crear carpeta padre: {}", e);
        }
    }
    match fs::write(&path, contenido) {
        Ok(()) => format!("Escrito {} bytes en {}", contenido.len(), path.display()),
        Err(e) => format!("Error al escribir: {}", e),
    }
}

/// Abre un archivo con la app predeterminada del sistema (solo rutas permitidas).
pub fn abrir_archivo(ruta: &str) -> String {
    let path = match resolve_safe_path(ruta) {
        Ok(p) => p,
        Err(e) => return format!("Ruta no permitida: {}", e),
    };
    if !path.exists() {
        return format!("No existe: {}", path.display());
    }

    #[cfg(target_os = "windows")]
    {
        return match Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn()
        {
            Ok(_) => format!("Abierto: {}", path.display()),
            Err(e) => format!("No se pudo abrir: {}", e),
        };
    }

    #[cfg(target_os = "macos")]
    {
        return match Command::new("open").arg(&path).spawn() {
            Ok(_) => format!("Abierto: {}", path.display()),
            Err(e) => format!("No se pudo abrir: {}", e),
        };
    }

    #[cfg(target_os = "linux")]
    {
        return match Command::new("xdg-open").arg(&path).spawn() {
            Ok(_) => format!("Abierto: {}", path.display()),
            Err(e) => format!("No se pudo abrir: {}", e),
        };
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        format!("Plataforma no soportada para abrir archivos")
    }
}
