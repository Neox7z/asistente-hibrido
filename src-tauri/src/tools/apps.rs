use std::process::Command;
use crate::config::{allowed_apps, routines};

pub fn abrir_aplicacion(alias: &str) -> String {
    let alias_owned = alias.to_lowercase();
    let alias = alias_owned.trim();
    let apps = allowed_apps();
    if !apps.contains_key(alias) {
        return format!(
            "Aplicacion '{}' no permitida.\nAlias disponibles: {}",
            alias,
            apps.keys().cloned().collect::<Vec<_>>().join(", ")
        );
    }

    #[cfg(target_os = "windows")]
    {
        let result = match alias {
            "navegador" => Command::new("cmd").args(["/C", "start", ""]).spawn(),
            "explorador" => Command::new("explorer").arg(".").spawn(),
            "terminal" => Command::new("wt").spawn().or_else(|_| Command::new("cmd").spawn()),
            "vscode" => Command::new("code").spawn(),
            "calculadora" => Command::new("calc").spawn(),
            "bloc_notas" => Command::new("notepad").spawn(),
            _ => return format!("Alias no implementado: {}", alias),
        };
        return match result {
            Ok(_) => format!("Aplicacion '{}' lanzada.", alias),
            Err(e) => format!("No se pudo lanzar '{}': {}", alias, e),
        };
    }

    #[cfg(target_os = "macos")]
    {
        let result = match alias {
            "navegador" => Command::new("open").arg("-a").arg("Safari").spawn()
                .or_else(|_| Command::new("open").arg("https://").spawn()),
            "explorador" => Command::new("open").arg(".").spawn(),
            "terminal" => Command::new("open").arg("-a").arg("Terminal").spawn(),
            "vscode" => Command::new("code").spawn()
                .or_else(|_| Command::new("open").arg("-a").arg("Visual Studio Code").spawn()),
            "calculadora" => Command::new("open").arg("-a").arg("Calculator").spawn(),
            "bloc_notas" => Command::new("open").arg("-a").arg("TextEdit").spawn(),
            _ => return format!("Alias no implementado: {}", alias),
        };
        return match result {
            Ok(_) => format!("Aplicacion '{}' lanzada.", alias),
            Err(e) => format!("No se pudo lanzar '{}': {}", alias, e),
        };
    }

    #[cfg(target_os = "linux")]
    {
        let result = match alias {
            "navegador" => Command::new("xdg-open").arg("about:blank").spawn()
                .or_else(|_| Command::new("xdg-open").arg("https://").spawn()),
            "explorador" => Command::new("xdg-open").arg(".").spawn(),
            "terminal" => Command::new("x-terminal-emulator").spawn()
                .or_else(|_| Command::new("gnome-terminal").spawn())
                .or_else(|_| Command::new("konsole").spawn()),
            "vscode" => Command::new("code").spawn(),
            "calculadora" => Command::new("gnome-calculator").spawn()
                .or_else(|_| Command::new("kcalc").spawn()),
            "bloc_notas" => Command::new("gedit").spawn()
                .or_else(|_| Command::new("kate").spawn())
                .or_else(|_| Command::new("nano").spawn()),
            _ => return format!("Alias no implementado: {}", alias),
        };
        return match result {
            Ok(_) => format!("Aplicacion '{}' lanzada.", alias),
            Err(e) => format!("No se pudo lanzar '{}': {}", alias, e),
        };
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        format!("Plataforma no soportada.")
    }
}

pub fn ejecutar_rutina(nombre: &str) -> String {
    let nombre_owned = nombre.to_lowercase();
    let nombre = nombre_owned.trim();
    let rts = routines();
    if let Some(steps) = rts.get(nombre) {
        let mut results = Vec::new();
        for (tool, alias) in steps {
            if *tool == "abrir_aplicacion" {
                results.push(abrir_aplicacion(alias));
            }
        }
        format!("Rutina '{}' ejecutada:\n{}", nombre, results.join("\n"))
    } else {
        format!(
            "Rutina '{}' no existe.\nRutinas disponibles: {}",
            nombre,
            rts.keys().cloned().collect::<Vec<_>>().join(", ")
        )
    }
}
