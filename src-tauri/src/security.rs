use std::path::{Path, PathBuf, Component};
use std::fs;
use thiserror::Error;
use crate::config::{allowed_dirs, WORKSPACE};

#[derive(Error, Debug)]
pub enum SecurityError {
    #[error("Ruta vacía no permitida")]
    EmptyPath,
    #[error("Path traversal detectado: {0}")]
    PathTraversal(String),
    #[error("Acceso denegado. La ruta '{0}' está fuera de los directorios autorizados")]
    OutsideAllowed(String),
    #[error("Nombre de archivo inválido")]
    InvalidFilename,
}

/// Resuelve una ruta de forma segura incluso si el destino aún no existe.
pub fn resolve_safe_path(user_path: &str) -> Result<PathBuf, SecurityError> {
    let trimmed = user_path.trim();
    if trimmed.is_empty() {
        return Err(SecurityError::EmptyPath);
    }

    let expanded: PathBuf = if trimmed.starts_with('~') {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let rest = trimmed.trim_start_matches('~').trim_start_matches('/').trim_start_matches('\\');
        if rest.is_empty() {
            home
        } else {
            home.join(rest)
        }
    } else {
        PathBuf::from(trimmed)
    };

    for component in expanded.components() {
        if matches!(component, Component::ParentDir) {
            return Err(SecurityError::PathTraversal(trimmed.to_string()));
        }
    }

    let mut existing = expanded.clone();
    let mut missing_parts: Vec<PathBuf> = Vec::new();

    while !existing.exists() {
        if let Some(name) = existing.file_name() {
            missing_parts.push(name.into());
        }
        match existing.parent() {
            Some(parent) if parent != existing.as_path() => {
                existing = parent.to_path_buf();
            }
            _ => break,
        }
    }

    let canonical_base = if existing.exists() {
        existing.canonicalize().unwrap_or(existing)
    } else {
        existing
    };

    let mut full = canonical_base.clone();
    for part in missing_parts.into_iter().rev() {
        full = full.join(part);
    }

    for allowed in allowed_dirs() {
        let allowed_can = if allowed.exists() {
            allowed.canonicalize().unwrap_or(allowed.clone())
        } else {
            allowed.clone()
        };

        if full.starts_with(&allowed_can) || canonical_base.starts_with(&allowed_can) {
            return Ok(full);
        }
    }

    Err(SecurityError::OutsideAllowed(full.display().to_string()))
}

pub fn is_path_allowed(path: &Path) -> bool {
    resolve_safe_path(&path.to_string_lossy()).is_ok()
}

/// Move that works across filesystems (copy + remove fallback).
pub fn safe_move(src: &Path, dest: &Path) -> Result<(), String> {
    match fs::rename(src, dest) {
        Ok(()) => Ok(()),
        Err(_) => {
            fs::copy(src, dest).map_err(|e| format!("copy failed: {}", e))?;
            fs::remove_file(src).map_err(|e| format!("remove after copy failed: {}", e))?;
            Ok(())
        }
    }
}

pub fn sanitize_filename(name: &str) -> Result<String, SecurityError> {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(name);

    let cleaned: String = base
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\0' | '\\' | '/' => '_',
            _ => c,
        })
        .collect();

    let cleaned = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace()).to_string();

    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return Err(SecurityError::InvalidFilename);
    }
    Ok(cleaned)
}

pub fn ensure_parent_allowed(path: &Path) -> Result<(), SecurityError> {
    if let Some(parent) = path.parent() {
        resolve_safe_path(&parent.to_string_lossy())?;
    }
    Ok(())
}

pub fn default_workspace() -> PathBuf {
    WORKSPACE.clone()
}
