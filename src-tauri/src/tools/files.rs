use crate::config::{category_for_ext, resolve_user_alias, IGNORED_DIRS};
use crate::security::{is_path_allowed, resolve_safe_path, safe_move, sanitize_filename};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

fn resolve_input(ruta: &str) -> Result<PathBuf, String> {
    let aliased = resolve_user_alias(ruta);
    resolve_safe_path(&aliased).map_err(|e| format!("Ruta no permitida: {}", e))
}

pub fn organizar_carpeta(ruta: &str, ejecutar: bool) -> String {
    let path = match resolve_input(ruta) {
        Ok(p) => p,
        Err(e) => return e,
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
            .unwrap_or("")
            .to_lowercase();
        let cat = category_for_ext(&ext);
        let dest_dir = path.join(cat);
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
        let mut preview = format!("Vista previa (dry-run) — {} movimientos:\n", moves.len());
        for (s, d) in moves.iter().take(40) {
            preview.push_str(&format!("  {} -> {}\n", s.display(), d.display()));
        }
        if moves.len() > 40 {
            preview.push_str(&format!("  ... y {} mas\n", moves.len() - 40));
        }
        preview.push_str("\nDi 'confirma organizacion' o pide ejecutar=true para aplicar.");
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
    let root = match resolve_input(if raiz.is_empty() { "~" } else { raiz }) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let needle = nombre.to_lowercase();
    let mut found: Vec<String> = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        if let Some(name) = dir.file_name().and_then(|n| n.to_str()) {
            if IGNORED_DIRS.iter().any(|d| *d == name) {
                continue;
            }
        }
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
        format!("No se encontraron archivos con '{}' en {}", nombre, root.display())
    } else {
        format!(
            "{} resultados para '{}' en {}:\n{}",
            found.len(),
            nombre,
            root.display(),
            found.join("\n")
        )
    }
}

pub fn listar_directorio(ruta: &str) -> String {
    let path = match resolve_input(ruta) {
        Ok(p) => p,
        Err(e) => return e,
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
        format!("Contenido de {} ({} items):\n{}", path.display(), lines.len(), lines.join("\n"))
    }
}

pub fn leer_archivo(ruta: &str, max_bytes: usize) -> String {
    let path = match resolve_input(ruta) {
        Ok(p) => p,
        Err(e) => return e,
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
    let path = match resolve_input(ruta) {
        Ok(p) => p,
        Err(e) => return e,
    };
    if path.exists() && path.is_file() && !dry_run {
        // overwrite explicit — caller already confirmed via dry_run cycle ideally
    }
    if dry_run {
        return format!(
            "Dry-run: se escribirian {} bytes en {}{}",
            contenido.len(),
            path.display(),
            if path.exists() { " (SOBRESCRIBIRA archivo existente)" } else { "" }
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

pub fn abrir_archivo(ruta: &str) -> String {
    let path = match resolve_input(ruta) {
        Ok(p) => p,
        Err(e) => return e,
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

pub fn crear_carpeta(ruta: &str) -> String {
    let path = match resolve_input(ruta) {
        Ok(p) => p,
        Err(e) => return e,
    };
    if path.exists() {
        if path.is_dir() {
            return format!("La carpeta ya existe: {}", path.display());
        }
        return format!("Ya existe un archivo con ese nombre: {}", path.display());
    }
    match fs::create_dir_all(&path) {
        Ok(()) => format!("Carpeta creada: {}", path.display()),
        Err(e) => format!("No se pudo crear carpeta: {}", e),
    }
}

pub fn mover_archivo(origen: &str, destino: &str, dry_run: bool) -> String {
    let src = match resolve_input(origen) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let dest = match resolve_input(destino) {
        Ok(p) => p,
        Err(e) => return e,
    };
    if !src.exists() {
        return format!("Origen no existe: {}", src.display());
    }
    let final_dest = if dest.is_dir() {
        match src.file_name() {
            Some(n) => dest.join(n),
            None => return "Nombre de origen invalido".into(),
        }
    } else {
        dest
    };
    if dry_run {
        return format!(
            "Dry-run: se moveria\n  {}\n  -> {}{}",
            src.display(),
            final_dest.display(),
            if final_dest.exists() {
                " (destino existe)"
            } else {
                ""
            }
        );
    }
    if let Some(parent) = final_dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match safe_move(&src, &final_dest) {
        Ok(()) => format!("Movido: {} -> {}", src.display(), final_dest.display()),
        Err(e) => format!("Error al mover: {}", e),
    }
}

pub fn renombrar_archivo(ruta: &str, nuevo_nombre: &str) -> String {
    let src = match resolve_input(ruta) {
        Ok(p) => p,
        Err(e) => return e,
    };
    if !src.exists() {
        return format!("No existe: {}", src.display());
    }
    let clean = match sanitize_filename(nuevo_nombre) {
        Ok(n) => n,
        Err(e) => return format!("Nombre invalido: {}", e),
    };
    let parent = match src.parent() {
        Some(p) => p.to_path_buf(),
        None => return "Sin carpeta padre".into(),
    };
    let dest = parent.join(&clean);
    if !is_path_allowed(&dest) {
        return "Destino fuera de zonas permitidas".into();
    }
    if dest.exists() {
        return format!("Ya existe: {}", dest.display());
    }
    match fs::rename(&src, &dest) {
        Ok(()) => format!("Renombrado: {} -> {}", src.display(), dest.display()),
        Err(e) => match safe_move(&src, &dest) {
            Ok(()) => format!("Renombrado: {} -> {}", src.display(), dest.display()),
            Err(e2) => format!("Error al renombrar: {} / {}", e, e2),
        },
    }
}

pub fn info_archivo(ruta: &str) -> String {
    let path = match resolve_input(ruta) {
        Ok(p) => p,
        Err(e) => return e,
    };
    if !path.exists() {
        return format!("No existe: {}", path.display());
    }
    let meta = match fs::metadata(&path) {
        Ok(m) => m,
        Err(e) => return format!("No se pudo leer metadata: {}", e),
    };
    let kind = if meta.is_dir() {
        "carpeta"
    } else if meta.is_file() {
        "archivo"
    } else {
        "otro"
    };
    let size = meta.len();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("-")
        .to_string();
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| format!("{}s epoch", d.as_secs()))
        .unwrap_or_else(|| "?".into());
    format!(
        "Ruta: {}\nTipo: {}\nTamano: {} bytes\nExtension: {}\nModificado: {}\nCategoria: {}",
        path.display(),
        kind,
        size,
        ext,
        modified,
        if meta.is_file() {
            category_for_ext(&ext)
        } else {
            "-"
        }
    )
}

pub fn crear_estructura_proyecto(ruta_base: &str, nombre: &str, archivos: &[(&str, &str)]) -> String {
    let base = match resolve_input(ruta_base) {
        Ok(p) => p.join(nombre),
        Err(e) => return e,
    };
    if let Err(e) = fs::create_dir_all(&base) {
        return format!("No se pudo crear proyecto: {}", e);
    }
    let mut log = format!("Proyecto en {}\n", base.display());
    for (rel, content) in archivos {
        let dest = base.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match fs::write(&dest, content) {
            Ok(()) => log.push_str(&format!("  + {}\n", dest.display())),
            Err(e) => log.push_str(&format!("  ERR {}: {}\n", dest.display(), e)),
        }
    }
    log
}

#[allow(dead_code)]
fn _path_str(p: &Path) -> String {
    p.display().to_string()
}
