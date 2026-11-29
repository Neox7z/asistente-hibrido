use std::collections::HashMap;
use std::path::PathBuf;
use once_cell::sync::Lazy;

pub static HOME: Lazy<PathBuf> = Lazy::new(|| dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")));

pub static WORKSPACE: Lazy<PathBuf> = Lazy::new(|| {
    let p = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("workspace_asistente");
    let _ = std::fs::create_dir_all(&p);
    p
});

pub fn allowed_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        HOME.join("Desktop"),
        HOME.join("Downloads"),
        HOME.join("Documents"),
        WORKSPACE.clone(),
    ];

    #[cfg(target_os = "windows")]
    {
        dirs.push(HOME.join("OneDrive").join("Desktop"));
        dirs.push(HOME.join("OneDrive").join("Documents"));
        dirs.push(HOME.join("OneDrive").join("Downloads"));
    }

    dirs
}

pub fn file_categories() -> HashMap<&'static str, Vec<&'static str>> {
    HashMap::from([
        ("Documentos", vec![".pdf", ".doc", ".docx", ".txt", ".md", ".rtf", ".odt", ".xls", ".xlsx", ".ppt", ".pptx", ".csv"]),
        ("Imagenes", vec![".jpg", ".jpeg", ".png", ".gif", ".bmp", ".webp", ".svg", ".tiff", ".ico"]),
        ("Videos", vec![".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm", ".m4v"]),
        ("Audio", vec![".mp3", ".wav", ".flac", ".aac", ".ogg", ".m4a", ".wma"]),
        ("Comprimidos", vec![".zip", ".rar", ".7z", ".tar", ".gz", ".bz2", ".xz"]),
        ("Instaladores", vec![".exe", ".msi", ".dmg", ".pkg", ".deb", ".rpm", ".appimage"]),
        ("Codigo", vec![".py", ".js", ".ts", ".html", ".css", ".java", ".cpp", ".c", ".h", ".go", ".rs", ".php", ".rb", ".sh", ".json", ".xml", ".yaml", ".yml", ".toml", ".sql"]),
        ("Otros", vec![]),
    ])
}

pub fn allowed_apps() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("navegador", "browser"),
        ("vscode", "code"),
        ("terminal", "terminal"),
        ("explorador", "explorer"),
        ("calculadora", "calc"),
        ("bloc_notas", "notepad"),
    ])
}

pub fn routines() -> HashMap<&'static str, Vec<(&'static str, &'static str)>> {
    HashMap::from([
        ("modo_estudio", vec![("abrir_aplicacion", "vscode"), ("abrir_aplicacion", "navegador")]),
        ("modo_trabajo", vec![("abrir_aplicacion", "vscode"), ("abrir_aplicacion", "navegador"), ("abrir_aplicacion", "terminal")]),
    ])
}

pub const MAX_TOOL_ITERATIONS: usize = 8;
pub const MAX_CONTENT_CHARS_PER_SOURCE: usize = 3500;
pub const MAX_SEARCH_RESULTS: usize = 25;
pub const IGNORED_DIRS: &[&str] = &["target", "node_modules", ".git", ".venv", "venv", "__pycache__", ".cargo"];
