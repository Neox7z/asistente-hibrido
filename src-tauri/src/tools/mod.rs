pub mod files;
pub mod apps;
pub mod web;
pub mod creator;

use serde_json::Value;

pub async fn dispatch(name: &str, arguments: &str) -> String {
    let args: Value = match serde_json::from_str(arguments) {
        Ok(v) => v,
        Err(e) => return format!("JSON de argumentos invalido: {}", e),
    };

    match name {
        "organizar_carpeta" => {
            let ruta = args
                .get("ruta_objetivo")
                .or_else(|| args.get("ruta"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let ejecutar = args.get("ejecutar").and_then(|v| v.as_bool()).unwrap_or(false);
            files::organizar_carpeta(ruta, ejecutar)
        }
        "buscar_archivo" => {
            let nombre = args
                .get("nombre")
                .or_else(|| args.get("consulta"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let raiz = args
                .get("ruta_raiz")
                .or_else(|| args.get("raiz"))
                .and_then(|v| v.as_str())
                .unwrap_or("~");
            files::buscar_archivo(nombre, raiz)
        }
        "abrir_archivo" => {
            let ruta = args.get("ruta").and_then(|v| v.as_str()).unwrap_or("");
            files::abrir_archivo(ruta)
        }
        "listar_directorio" => {
            let ruta = args.get("ruta").and_then(|v| v.as_str()).unwrap_or("");
            files::listar_directorio(ruta)
        }
        "leer_archivo" => {
            let ruta = args.get("ruta").and_then(|v| v.as_str()).unwrap_or("");
            let max = args.get("max_bytes").and_then(|v| v.as_u64()).unwrap_or(20000) as usize;
            files::leer_archivo(ruta, max)
        }
        "escribir_archivo" => {
            let ruta = args.get("ruta").and_then(|v| v.as_str()).unwrap_or("");
            let contenido = args.get("contenido").and_then(|v| v.as_str()).unwrap_or("");
            let dry = args.get("dry_run").and_then(|v| v.as_bool()).unwrap_or(true);
            files::escribir_archivo(ruta, contenido, dry)
        }
        "abrir_aplicacion" => {
            let alias = args
                .get("alias")
                .or_else(|| args.get("nombre"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            apps::abrir_aplicacion(alias)
        }
        "ejecutar_rutina" => {
            let nombre = args
                .get("nombre_rutina")
                .or_else(|| args.get("nombre"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            apps::ejecutar_rutina(nombre)
        }
        "investigar_internet" | "web_research" => {
            let consulta = args
                .get("consulta")
                .or_else(|| args.get("query"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let max = args.get("max_resultados").and_then(|v| v.as_u64()).unwrap_or(4) as usize;
            web::investigar_internet(consulta, max).await
        }
        "crear_archivo" | "crear_contenido" => {
            let nombre = args
                .get("nombre_archivo")
                .or_else(|| args.get("tipo"))
                .and_then(|v| v.as_str())
                .unwrap_or("nota.txt");
            let contenido = args
                .get("contenido")
                .or_else(|| args.get("instruccion"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let sub = args
                .get("subcarpeta")
                .or_else(|| args.get("ruta_destino"))
                .and_then(|v| v.as_str())
                .unwrap_or("Documents");
            creator::crear_archivo(nombre, contenido, sub)
        }
        _ => format!("Herramienta desconocida: {}", name),
    }
}
