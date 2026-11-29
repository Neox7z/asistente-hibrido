//! Pruebas de registro de tools y operaciones reales en workspace temporal.
#![cfg(test)]

use crate::config::{category_for_ext, WORKSPACE};
use crate::tools::{self, apps, files};
use std::fs;

fn ws_path(name: &str) -> String {
    let _ = fs::create_dir_all(WORKSPACE.as_path());
    WORKSPACE.join(name).display().to_string()
}

#[tokio::test]
async fn dispatch_malformed_json() {
    let r = tools::dispatch("buscar_archivo", "{not-json").await;
    assert!(r.contains("JSON") || r.contains("invalido") || r.contains("invalid"));
}

#[tokio::test]
async fn dispatch_unknown_tool() {
    let r = tools::dispatch("hack_system", "{}").await;
    assert!(r.contains("desconocida") || r.contains("Disponibles"));
}

#[tokio::test]
async fn dispatch_app_not_whitelisted() {
    let r = tools::dispatch(
        "abrir_aplicacion",
        r#"{"alias":"powershell"}"#,
    )
    .await;
    assert!(
        r.contains("no permitida") || r.contains("no permit"),
        "got: {}",
        r
    );
}

#[test]
fn app_whitelist_direct() {
    let r = apps::abrir_aplicacion("powershell.exe");
    assert!(r.contains("no permitida") || r.contains("no permit"));
}

#[test]
fn create_folder_write_read_rename_move_in_workspace() {
    let _ = fs::create_dir_all(WORKSPACE.as_path());
    let folder = ws_path("audit_test_dir");
    let _ = fs::remove_dir_all(&folder);

    let created = files::crear_carpeta(&format!("workspace/audit_test_dir"));
    assert!(
        created.contains("creada") || created.contains("ya existe"),
        "create folder: {}",
        created
    );
    assert!(std::path::Path::new(&folder).is_dir() || created.contains("ya existe"));

    let file_rel = "workspace/audit_test_dir/hello.txt";
    let dry = files::escribir_archivo(file_rel, "hola jarvis", true);
    assert!(dry.contains("Dry-run") || dry.contains("dry"), "dry: {}", dry);

    let written = files::escribir_archivo(file_rel, "hola jarvis", false);
    assert!(written.contains("Escrito") || written.contains("bytes"), "write: {}", written);

    let read = files::leer_archivo(file_rel, 1000);
    assert!(read.contains("hola jarvis"), "read: {}", read);

    let info = files::info_archivo(file_rel);
    assert!(info.contains("archivo") || info.contains("bytes"), "info: {}", info);

    let renamed = files::renombrar_archivo(file_rel, "hello_renamed.txt");
    assert!(renamed.contains("Renombrado") || renamed.contains("->"), "rename: {}", renamed);

    let new_path = "workspace/audit_test_dir/hello_renamed.txt";
    let dest_dir = "workspace/audit_test_dir/sub";
    let _ = files::crear_carpeta(dest_dir);
    let moved = files::mover_archivo(new_path, dest_dir, false);
    assert!(moved.contains("Movido") || moved.contains("->"), "move: {}", moved);

    let final_path = WORKSPACE
        .join("audit_test_dir")
        .join("sub")
        .join("hello_renamed.txt");
    assert!(final_path.is_file(), "final missing: {}", final_path.display());

    // cleanup
    let _ = fs::remove_dir_all(WORKSPACE.join("audit_test_dir"));
}

#[test]
fn organize_categories() {
    assert_eq!(category_for_ext("png"), "Imagenes");
    assert_eq!(category_for_ext("mp4"), "Videos");
    assert_eq!(category_for_ext("zip"), "Comprimidos");
}

#[test]
fn list_and_search_workspace() {
    let _ = fs::create_dir_all(WORKSPACE.as_path());
    let marker = WORKSPACE.join("audit_marker_search_xyz.txt");
    let _ = fs::write(&marker, "x");
    let listed = files::listar_directorio("workspace");
    assert!(
        listed.contains("audit_marker_search_xyz") || listed.contains("Contenido"),
        "list: {}",
        listed
    );
    let found = files::buscar_archivo("audit_marker_search_xyz", "workspace");
    assert!(found.contains("audit_marker_search_xyz"), "search: {}", found);
    let _ = fs::remove_file(&marker);
}

#[test]
fn block_write_outside() {
    let r = files::escribir_archivo("/tmp/should_not_work_jarvis.txt", "x", false);
    // On Windows path differs; either way must not claim success on system paths
    let r2 = files::escribir_archivo(r"C:\Windows\Temp\jarvis_blocked.txt", "x", false);
    assert!(
        r.contains("no permitida")
            || r.contains("denegado")
            || r.contains("Outside")
            || r.contains("Error")
            || r2.contains("no permitida")
            || r2.contains("denegado"),
        "r={} r2={}",
        r,
        r2
    );
}
