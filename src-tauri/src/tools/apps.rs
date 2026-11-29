use std::process::Command;
use crate::config::{allowed_apps, routines};

pub fn abrir_aplicacion(alias: &str) -> String {
    let alias_owned = alias.to_lowercase();
    let alias = alias_owned.trim();

    // Normalizar variantes de voz/texto
    let alias = match alias {
        "visual studio code" | "vs code" | "visual studio" => "vscode",
        "navegador web" | "browser" | "chrome" | "google chrome" => {
            if alias == "chrome" || alias == "google chrome" {
                "chrome"
            } else {
                "navegador"
            }
        }
        "explorador de archivos" | "file explorer" | "explorer" => "explorador",
        "bloc de notas" | "notepad" => "bloc_notas",
        "github desktop" | "github" => "github_desktop",
        "calc" | "calculator" => "calculadora",
        other => other,
    };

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
            "navegador" => Command::new("cmd")
                .args(["/C", "start", "", "https://"])
                .spawn(),
            "chrome" => Command::new("cmd")
                .args(["/C", "start", "", "chrome"])
                .spawn()
                .or_else(|_| Command::new("chrome").spawn()),
            "edge" => Command::new("msedge").spawn().or_else(|_| {
                Command::new("cmd")
                    .args(["/C", "start", "", "msedge"])
                    .spawn()
            }),
            "firefox" => Command::new("firefox").spawn(),
            "explorador" => Command::new("explorer").arg(".").spawn(),
            "terminal" => Command::new("wt")
                .spawn()
                .or_else(|_| Command::new("cmd").spawn()),
            "vscode" | "code" => Command::new("code").spawn().or_else(|_| {
                Command::new("cmd")
                    .args(["/C", "start", "", "code"])
                    .spawn()
            }),
            "calculadora" => Command::new("calc").spawn(),
            "bloc_notas" | "notepad" => Command::new("notepad").spawn(),
            "github" | "github_desktop" => Command::new("cmd")
                .args(["/C", "start", "", "github"])
                .spawn()
                .or_else(|_| {
                    Command::new(r"C:\Users\Public\Desktop\GitHub Desktop.lnk")
                        .spawn()
                        .or_else(|_| Command::new("github-desktop").spawn())
                }),
            _ => return format!("Alias no implementado en Windows: {}", alias),
        };
        return match result {
            Ok(_) => format!("Aplicacion '{}' lanzada.", alias),
            Err(e) => format!("No se pudo lanzar '{}': {}", alias, e),
        };
    }

    #[cfg(target_os = "macos")]
    {
        let result = match alias {
            "navegador" | "chrome" => Command::new("open")
                .arg("-a")
                .arg("Google Chrome")
                .spawn()
                .or_else(|_| Command::new("open").arg("-a").arg("Safari").spawn()),
            "explorador" => Command::new("open").arg(".").spawn(),
            "terminal" => Command::new("open").arg("-a").arg("Terminal").spawn(),
            "vscode" | "code" => Command::new("code").spawn().or_else(|_| {
                Command::new("open")
                    .arg("-a")
                    .arg("Visual Studio Code")
                    .spawn()
            }),
            "calculadora" => Command::new("open").arg("-a").arg("Calculator").spawn(),
            "bloc_notas" | "notepad" => Command::new("open").arg("-a").arg("TextEdit").spawn(),
            "github" | "github_desktop" => Command::new("open")
                .arg("-a")
                .arg("GitHub Desktop")
                .spawn(),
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
            "navegador" | "chrome" => Command::new("xdg-open").arg("https://").spawn(),
            "explorador" => Command::new("xdg-open").arg(".").spawn(),
            "terminal" => Command::new("x-terminal-emulator")
                .spawn()
                .or_else(|_| Command::new("gnome-terminal").spawn()),
            "vscode" | "code" => Command::new("code").spawn(),
            "calculadora" => Command::new("gnome-calculator")
                .spawn()
                .or_else(|_| Command::new("kcalc").spawn()),
            "bloc_notas" | "notepad" => Command::new("gedit")
                .spawn()
                .or_else(|_| Command::new("kate").spawn()),
            "github" | "github_desktop" => Command::new("github-desktop").spawn(),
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
