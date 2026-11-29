use reqwest;
use scraper::{Html, Selector};
use crate::config::MAX_CONTENT_CHARS_PER_SOURCE;

fn decode_ddg_url(raw: &str) -> String {
    if let Some(idx) = raw.find("uddg=") {
        let encoded = &raw[idx + 5..];
        let end = encoded.find('&').unwrap_or(encoded.len());
        let part = &encoded[..end];
        return urlencoding::decode(part)
            .map(|s| s.into_owned())
            .unwrap_or_else(|_| part.to_string());
    }
    raw.to_string()
}

pub async fn investigar_internet(consulta: &str, max_resultados: usize) -> String {
    let max_r = max_resultados.clamp(1, 6);
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("Mozilla/5.0 (compatible; AsistenteEscritorio/1.0)")
        .build()
    {
        Ok(c) => c,
        Err(e) => return format!("Error creando cliente HTTP: {}", e),
    };

    let search_url = format!(
        "https://html.duckduckgo.com/html/?q={}",
        urlencoding::encode(consulta)
    );

    let html = match client.get(&search_url).send().await {
        Ok(r) => match r.text().await {
            Ok(t) => t,
            Err(e) => return format!("Error leyendo respuesta de busqueda: {}", e),
        },
        Err(e) => return format!("Error de busqueda: {}. Intenta de nuevo mas tarde.", e),
    };

    let document = Html::parse_document(&html);
    let result_selector = match Selector::parse("div.result") {
        Ok(s) => s,
        Err(_) => return "Error parseando resultados de busqueda.".to_string(),
    };
    let title_sel = Selector::parse("a.result__a").unwrap_or_else(|_| Selector::parse("a").unwrap());
    let snippet_sel = Selector::parse("a.result__snippet").unwrap_or_else(|_| Selector::parse("div").unwrap());

    let mut sources: Vec<(String, String, String)> = Vec::new();

    for result in document.select(&result_selector).take(max_r * 3) {
        if sources.len() >= max_r {
            break;
        }
        let title = result
            .select(&title_sel)
            .next()
            .map(|e| e.text().collect::<String>().trim().to_string())
            .unwrap_or_else(|| "Sin titulo".to_string());
        let raw_url = result
            .select(&title_sel)
            .next()
            .and_then(|e| e.value().attr("href"))
            .unwrap_or("")
            .to_string();
        let url = decode_ddg_url(&raw_url);
        let snippet = result
            .select(&snippet_sel)
            .next()
            .map(|e| e.text().collect::<String>().trim().to_string())
            .unwrap_or_default();

        if !url.is_empty() && (url.starts_with("http://") || url.starts_with("https://")) {
            sources.push((title, url, snippet));
        }
    }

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
        if text.len() > MAX_CONTENT_CHARS_PER_SOURCE {
            text = text.chars().take(MAX_CONTENT_CHARS_PER_SOURCE).collect();
            text.push('…');
        }

        consolidated.push_str(&format!(
            "### Fuente {}: {}\nURL: {}\n\n{}\n{}\n",
            i + 1,
            title,
            url,
            text,
            "\u2500".repeat(50)
        ));
    }

    consolidated
}

fn extract_main_text(html: &str) -> String {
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
