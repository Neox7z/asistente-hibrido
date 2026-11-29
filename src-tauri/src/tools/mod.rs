pub mod files;
pub mod apps;
pub mod web;
pub mod creator;

#[cfg(test)]
mod tests_dispatch;

use serde_json::Value;
use crate::memory;

fn s<'a>(args: &'a Value, keys: &[&str]) -> &'a str {
    for k in keys {
        if let Some(v) = args.get(*k).and_then(|v| v.as_str()) {
            return v;
        }
    }
    ""
}

fn b(args: &Value, keys: &[&str], default: bool) -> bool {
    for k in keys {
        if let Some(v) = args.get(*k).and_then(|v| v.as_bool()) {
            return v;
        }
    }
    default
}

pub async fn dispatch(name: &str, arguments: &str) -> String {
    let args: Value = match serde_json::from_str(arguments) {
        Ok(v) => v,
        Err(e) => return format!("JSON de argumentos invalido: {}", e),
    };

    match name {
        "organizar_carpeta" | "file_organize" => {
            let ruta = s(&args, &["ruta_objetivo", "ruta", "path"]);
            let ejecutar = b(&args, &["ejecutar", "execute"], false);
            files::organizar_carpeta(ruta, ejecutar)
        }
        "buscar_archivo" | "file_search" => {
            let nombre = s(&args, &["nombre", "consulta", "query", "name"]);
            let raiz = s(&args, &["ruta_raiz", "raiz", "path", "ubicacion"]);
            let raiz = if raiz.is_empty() { "documents" } else { raiz };
            files::buscar_archivo(nombre, raiz)
        }
        "abrir_archivo" | "file_open" | "folder_open" => {
            let ruta = s(&args, &["ruta", "path"]);
            files::abrir_archivo(ruta)
        }
        "listar_directorio" => {
            let ruta = s(&args, &["ruta", "path"]);
            files::listar_directorio(ruta)
        }
        "leer_archivo" => {
            let ruta = s(&args, &["ruta", "path"]);
            let max = args.get("max_bytes").and_then(|v| v.as_u64()).unwrap_or(20000) as usize;
            files::leer_archivo(ruta, max)
        }
        "escribir_archivo" | "file_create" => {
            let ruta = s(&args, &["ruta", "path"]);
            let contenido = s(&args, &["contenido", "content"]);
            let dry = b(&args, &["dry_run"], true);
            files::escribir_archivo(ruta, contenido, dry)
        }
        "crear_carpeta" | "folder_create" => {
            let ruta = s(&args, &["ruta", "path"]);
            files::crear_carpeta(ruta)
        }
        "mover_archivo" | "file_move" => {
            let origen = s(&args, &["origen", "from", "src"]);
            let destino = s(&args, &["destino", "to", "dest"]);
            let dry = b(&args, &["dry_run"], true);
            files::mover_archivo(origen, destino, dry)
        }
        "renombrar_archivo" | "file_rename" => {
            let ruta = s(&args, &["ruta", "path"]);
            let nuevo = s(&args, &["nuevo_nombre", "new_name", "nombre"]);
            files::renombrar_archivo(ruta, nuevo)
        }
        "info_archivo" => {
            let ruta = s(&args, &["ruta", "path"]);
            files::info_archivo(ruta)
        }
        "abrir_aplicacion" | "app_launch" => {
            let alias = s(&args, &["alias", "nombre", "name", "app"]);
            apps::abrir_aplicacion(alias)
        }
        "ejecutar_rutina" => {
            let nombre = s(&args, &["nombre_rutina", "nombre", "name"]);
            apps::ejecutar_rutina(nombre)
        }
        "investigar_internet" | "web_research" | "web_search" => {
            let consulta = s(&args, &["consulta", "query", "tema"]);
            let max = args
                .get("max_resultados")
                .or_else(|| args.get("max_results"))
                .and_then(|v| v.as_u64())
                .unwrap_or(4) as usize;
            web::investigar_internet(consulta, max).await
        }
        "crear_archivo" | "crear_contenido" | "document_create" => {
            let nombre = s(&args, &["nombre_archivo", "tipo", "filename", "nombre"]);
            let nombre = if nombre.is_empty() { "nota.txt" } else { nombre };
            let contenido = s(&args, &["contenido", "instruccion", "content"]);
            let sub = s(&args, &["subcarpeta", "ruta_destino", "path"]);
            let sub = if sub.is_empty() { "Documents" } else { sub };
            creator::crear_archivo(nombre, contenido, sub)
        }
        "memory_remember" => {
            let kind = s(&args, &["kind", "tipo"]);
            let text = s(&args, &["text", "nota", "content"]);
            match memory::remember(kind, text) {
                Ok(m) => m,
                Err(e) => format!("Memoria: {}", e),
            }
        }
        "memory_clear" => {
            let kind = s(&args, &["kind", "tipo"]);
            let k = if kind.is_empty() { None } else { Some(kind) };
            match memory::clear(k) {
                Ok(m) => m,
                Err(e) => format!("Memoria: {}", e),
            }
        }
        _ => format!(
            "Herramienta desconocida: {}. Disponibles: organizar_carpeta, buscar_archivo, listar_directorio, leer_archivo, escribir_archivo, abrir_archivo, crear_carpeta, mover_archivo, renombrar_archivo, info_archivo, abrir_aplicacion, ejecutar_rutina, web_research, crear_contenido, memory_remember, memory_clear",
            name
        ),
    }
}
