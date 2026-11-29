use std::collections::HashMap;
use std::path::PathBuf;
use once_cell::sync::Lazy;

pub static HOME: Lazy<PathBuf> = Lazy::new(|| dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")));

/// Workspace del asistente dentro de Documentos (ruta real del usuario, no Program Files).
pub static WORKSPACE: Lazy<PathBuf> = Lazy::new(|| {
    let base = dirs::document_dir()
        .or_else(|| dirs::home_dir())
        .unwrap_or_else(|| PathBuf::from("."));
    let p = base.join("AsistenteHibrido_Workspace");
    let _ = std::fs::create_dir_all(&p);
    p
});

/// Directorios permitidos usando known folders del SO (funciona en ES/EN Windows).
pub fn allowed_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();

    if let Some(d) = dirs::desktop_dir() {
        dirs.push(d);
    }
    if let Some(d) = dirs::download_dir() {
        dirs.push(d);
    }
    if let Some(d) = dirs::document_dir() {
        dirs.push(d);
    }
    dirs.push(WORKSPACE.clone());

    for name in [
        "Desktop",
        "Escritorio",
        "Downloads",
        "Descargas",
        "Documents",
        "Documentos",
        "My Documents",
    ] {
        let p = HOME.join(name);
        if p.is_dir() && !dirs.iter().any(|d| d == &p) {
            dirs.push(p);
        }
    }

    #[cfg(target_os = "windows")]
    {
        for name in ["Desktop", "Documents", "Downloads", "Escritorio", "Documentos", "Descargas"] {
            let p = HOME.join("OneDrive").join(name);
            if p.is_dir() && !dirs.iter().any(|d| d == &p) {
                dirs.push(p);
            }
        }
    }

    dirs
}

fn alias_root(name: &str) -> Option<PathBuf> {
    match name.to_lowercase().as_str() {
        "desktop" | "escritorio" => dirs::desktop_dir(),
        "downloads" | "descargas" => dirs::download_dir(),
        "documents" | "documentos" => dirs::document_dir(),
        "workspace" => Some(WORKSPACE.clone()),
        "home" => Some(HOME.clone()),
        _ => None,
    }
}

/// Resuelve alias amigables y prefijos:
/// - escritorio, descargas, documentos, workspace
/// - documentos/Proyecto -> <Documentos>/Proyecto
/// - ~/Desktop/foo
pub fn resolve_user_alias(ruta: &str) -> String {
    let t = ruta.trim().replace('\\', "/");
    if t.is_empty() || t == "~" {
        return HOME.display().to_string();
    }

    // ~/rest
    if let Some(rest) = t.strip_prefix("~/") {
        let rest = rest.trim_start_matches('/');
        if rest.is_empty() {
            return HOME.display().to_string();
        }
        // ~/documentos/x or ~/Desktop/x
        let mut parts = rest.splitn(2, '/');
        let first = parts.next().unwrap_or("");
        let tail = parts.next();
        if let Some(root) = alias_root(first) {
            return match tail {
                Some(tail) if !tail.is_empty() => root.join(tail).display().to_string(),
                _ => root.display().to_string(),
            };
        }
        return HOME.join(rest).display().to_string();
    }

    // absolute windows/unix paths left as-is
    if t.starts_with('/') || (t.len() > 2 && t.as_bytes()[1] == b':') {
        return t.replace('/', std::path::MAIN_SEPARATOR_STR);
    }

    // alias or alias/subpath
    let mut parts = t.splitn(2, '/');
    let first = parts.next().unwrap_or("");
    let tail = parts.next();
    if let Some(root) = alias_root(first) {
        return match tail {
            Some(tail) if !tail.is_empty() => root.join(tail).display().to_string(),
            _ => root.display().to_string(),
        };
    }

    t.replace('/', std::path::MAIN_SEPARATOR_STR)
}

pub fn file_categories() -> HashMap<&'static str, Vec<&'static str>> {
    HashMap::from([
        (
            "Documentos",
            vec![
                ".pdf", ".doc", ".docx", ".txt", ".md", ".rtf", ".odt", ".xls", ".xlsx", ".ppt",
                ".pptx", ".csv",
            ],
        ),
        (
            "Imagenes",
            vec![".jpg", ".jpeg", ".png", ".gif", ".bmp", ".webp", ".svg", ".tiff", ".ico"],
        ),
        (
            "Videos",
            vec![".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm", ".m4v"],
        ),
        (
            "Audio",
            vec![".mp3", ".wav", ".flac", ".aac", ".ogg", ".m4a", ".wma"],
        ),
        (
            "Comprimidos",
            vec![".zip", ".rar", ".7z", ".tar", ".gz", ".bz2", ".xz"],
        ),
        (
            "Instaladores",
            vec![".exe", ".msi", ".dmg", ".pkg", ".deb", ".rpm", ".appimage"],
        ),
        (
            "Codigo",
            vec![
                ".py", ".js", ".ts", ".html", ".css", ".java", ".cpp", ".c", ".h", ".go", ".rs",
                ".php", ".rb", ".sh", ".json", ".xml", ".yaml", ".yml", ".toml", ".sql",
            ],
        ),
        ("Otros", vec![]),
    ])
}

pub fn category_for_ext(ext: &str) -> &'static str {
    let e = if ext.starts_with('.') {
        ext.to_lowercase()
    } else {
        format!(".{}", ext.to_lowercase())
    };
    for (cat, exts) in file_categories() {
        if cat == "Otros" {
            continue;
        }
        if exts.iter().any(|x| *x == e) {
            return cat;
        }
    }
    "Otros"
}

pub fn allowed_apps() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("navegador", "browser"),
        ("chrome", "chrome"),
        ("edge", "msedge"),
        ("firefox", "firefox"),
        ("vscode", "code"),
        ("code", "code"),
        ("terminal", "terminal"),
        ("explorador", "explorer"),
        ("calculadora", "calc"),
        ("bloc_notas", "notepad"),
        ("notepad", "notepad"),
        ("github", "github"),
        ("github_desktop", "github"),
    ])
}

pub fn routines() -> HashMap<&'static str, Vec<(&'static str, &'static str)>> {
    HashMap::from([
        (
            "modo_estudio",
            vec![("abrir_aplicacion", "vscode"), ("abrir_aplicacion", "navegador")],
        ),
        (
            "modo_trabajo",
            vec![
                ("abrir_aplicacion", "vscode"),
                ("abrir_aplicacion", "navegador"),
                ("abrir_aplicacion", "terminal"),
            ],
        ),
    ])
}

pub const MAX_TOOL_ITERATIONS: usize = 10;
pub const MAX_CONTENT_CHARS_PER_SOURCE: usize = 3500;
pub const MAX_SEARCH_RESULTS: usize = 40;
pub const IGNORED_DIRS: &[&str] = &[
    "target",
    "node_modules",
    ".git",
    ".venv",
    "venv",
    "__pycache__",
    ".cargo",
    "$RECYCLE.BIN",
    "System Volume Information",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_pdf_and_py() {
        assert_eq!(category_for_ext("pdf"), "Documentos");
        assert_eq!(category_for_ext(".PDF"), "Documentos");
        assert_eq!(category_for_ext("py"), "Codigo");
        assert_eq!(category_for_ext("xyz"), "Otros");
    }

    #[test]
    fn alias_exact_and_nested() {
        let a = resolve_user_alias("workspace");
        assert!(a.contains("AsistenteHibrido_Workspace") || a.contains("workspace"));
        let nested = resolve_user_alias("workspace/sub/demo.txt");
        assert!(nested.contains("demo.txt"));
        assert!(nested.contains("sub") || nested.contains("AsistenteHibrido_Workspace"));
    }

    #[test]
    fn allowed_apps_whitelist() {
        assert!(allowed_apps().contains_key("calculadora"));
        assert!(!allowed_apps().contains_key("powershell"));
        assert!(!allowed_apps().contains_key("cmd"));
    }
}
