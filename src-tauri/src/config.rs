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

    // Fallbacks en ingles y espanol por si known folders fallan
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

/// Resuelve alias amigables (~/Desktop, escritorio, descargas, documentos, workspace).
pub fn resolve_user_alias(ruta: &str) -> String {
    let t = ruta.trim();
    let lower = t.to_lowercase();
    if t.is_empty() || t == "~" || lower == "home" {
        return HOME.display().to_string();
    }
    let mapped = match lower.as_str() {
        "desktop" | "escritorio" | "~/desktop" | "~/escritorio" => dirs::desktop_dir(),
        "downloads" | "descargas" | "~/downloads" | "~/descargas" => dirs::download_dir(),
        "documents" | "documentos" | "~/documents" | "~/documentos" => dirs::document_dir(),
        "workspace" | "~/workspace" => Some(WORKSPACE.clone()),
        _ => None,
    };
    if let Some(p) = mapped {
        return p.display().to_string();
    }
    if let Some(rest) = t.strip_prefix("~/") .or_else(|| t.strip_prefix("~/")) {
        return HOME.join(rest).display().to_string();
    }
    if let Some(rest) = t.strip_prefix("~") {
        if rest.starts_with('/') || rest.starts_with('\\') {
            return HOME.join(&rest[1..]).display().to_string();
        }
    }
    t.to_string()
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

/// Apps en lista blanca. Valor = comando o ruta relativa resoluble.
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
