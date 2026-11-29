use reqwest::Client;
use scraper::{Html, Selector};
use std::time::Duration;

const MAX_CONTENT_CHARS_PER_SOURCE: usize = 2500;
const USER_AGENT: &str =
    "Mozilla/5.0 (compatible; AsistenteHibrido/0.1; +https://github.com/Neox7z/asistente-hibrido)";

pub async fn investigar_internet(consulta: &str, max_resultados: usize) -> String {
    let max = max_resultados.clamp(1, 8);
    let client = match Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent(USER_AGENT)
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
    {
        Ok(c) => c,
        Err(e) => return format!("No se pudo crear cliente HTTP: {}", e),
    };

    let q = urlencoding::encode(consulta);
    let search_url = format!("https://html.duckduckgo.com/html/?q={}", q);

    let html = match client.get(&search_url).send().await {
        Ok(resp) => match resp.text().await {
            Ok(t) => t,
            Err(e) => return format!("Error leyendo resultados: {}", e),
        },
        Err(e) => return format!("Error de red al buscar: {}", e),
    };

    // Parse synchronously and drop Html before any further awaits (Html is !Send).
    let sources: Vec<(String, String, String)> = {
        let document = Html::parse_document(&html);
        let result_sel = match Selector::parse("div.result") {
            Ok(s) => s,
            Err(_) => return "No se pudo parsear resultados de busqueda.".to_string(),
        };
        let title_sel = Selector::parse("a.result__a").ok();
        let snippet_sel = Selector::parse("a.result__snippet, div.result__snippet").ok();

        let mut sources = Vec::new();
        for result in document.select(&result_sel).take(max) {
            let title = title_sel
                .as_ref()
                .and_then(|s| result.select(s).next())
                .map(|e| e.text().collect::<String>().trim().to_string())
                .unwrap_or_else(|| "(sin titulo)".to_string());
            let raw_url = title_sel
                .as_ref()
                .and_then(|s| result.select(s).next())
                .and_then(|e| e.value().attr("href"))
                .unwrap_or("")
                .to_string();
            let url = decode_ddg_url(&raw_url);
            let snippet = snippet_sel
                .as_ref()
                .and_then(|s| result.select(s).next())
                .map(|e| e.text().collect::<String>().trim().to_string())
                .unwrap_or_default();

            if !url.is_empty() && (url.starts_with("http://") || url.starts_with("https://")) {
                sources.push((title, url, snippet));
            }
        }
        sources
    };

    if sources.is_empty() {
        return "No se encontraron resultados en DuckDuckGo.".to_string();
    }

    let mut consolidated = format!("Resultados de investigacion para: **{}**\n\n", consulta);

    for (i, (title, url, snippet)) in sources.iter().enumerate() {
        let mut text = String::new();
        if let Ok(resp) = client.get(url).send().await {
            if let Ok(page_html) = resp.text().await {
                text = extract_main_text(&page_html);
            }
        }
        if text.is_empty() {
            text = snippet.clone();
        }
        if text.chars().count() > MAX_CONTENT_CHARS_PER_SOURCE {
            text = text.chars().take(MAX_CONTENT_CHARS_PER_SOURCE).collect();
            text.push('\u{2026}');
        }

        consolidated.push_str(&format!(
            "### Fuente {}: {}\nURL: {}\n\n{}\n{}\n",
            i + 1,
            title,
            url,
            text,
            "-".repeat(40)
        ));
    }

    consolidated
}

fn decode_ddg_url(raw: &str) -> String {
    if let Some(idx) = raw.find("uddg=") {
        let rest = &raw[idx + 5..];
        let end = rest.find('&').unwrap_or(rest.len());
        let encoded = &rest[..end];
        return urlencoding::decode(encoded)
            .map(|s| s.into_owned())
            .unwrap_or_else(|_| encoded.to_string());
    }
    if raw.starts_with("http://") || raw.starts_with("https://") {
        return raw.to_string();
    }
    raw.to_string()
}

fn extract_main_text(html: &str) -> String {
    // Html is used only inside this sync function — never held across await.
    let mut cleaned = html.to_string();
    for tag in &["script", "style", "nav", "footer", "noscript", "header", "aside"] {
        let open = format!("<{}", tag);
        let close = format!("</{}>", tag);
        while let Some(start) = cleaned.to_lowercase().find(&open) {
            if let Some(rel_end) = cleaned[start..].to_lowercase().find(&close) {
                let end = start + rel_end + close.len();
                cleaned.replace_range(start..end, " ");
            } else {
                break;
            }
        }
    }

    let document = Html::parse_document(&cleaned);
    let mut text_parts = Vec::new();
    if let Ok(sel) = Selector::parse("p, h1, h2, h3, li, article, main") {
        for el in document.select(&sel).take(80) {
            let t: String = el.text().collect::<Vec<_>>().join(" ").trim().to_string();
            if t.len() > 40 {
                text_parts.push(t);
            }
        }
    }
    text_parts.join("\n\n")
}
