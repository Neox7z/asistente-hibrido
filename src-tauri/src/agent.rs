use crate::config::MAX_TOOL_ITERATIONS;
use crate::llm::{self, ChatMessage, LlmClient};
use crate::memory;
use crate::tools;
use crate::verify;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentEvent {
    pub kind: String,
    pub content: String,
    pub extra: Option<serde_json::Value>,
}

fn emit(app: &AppHandle, kind: &str, content: &str, extra: Option<serde_json::Value>) {
    let _ = app.emit(
        "agent-event",
        AgentEvent {
            kind: kind.into(),
            content: content.into(),
            extra,
        },
    );
}

pub async fn run_agent(
    app: AppHandle,
    user_input: String,
    history: Vec<ChatMessage>,
) -> Result<String, String> {
    let llm = LlmClient::from_env().map_err(|e| e.to_string())?;

    let mut system = llm::system_prompt();
    system.push_str(&memory::summary_for_prompt());

    let mut messages: Vec<ChatMessage> = Vec::new();
    messages.push(ChatMessage {
        role: "system".into(),
        content: Some(system),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    });
    messages.extend(history);
    messages.push(ChatMessage {
        role: "user".into(),
        content: Some(user_input.clone()),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    });

    let tools_def = llm::tool_definitions();
    emit(&app, "status", "thinking", None);

    // Heuristica: tareas multi-paso -> estado planning
    let complex = user_input.len() > 80
        || user_input.to_lowercase().contains(" y ")
        || user_input.to_lowercase().contains("investiga")
        || user_input.to_lowercase().contains("organiza")
        || user_input.to_lowercase().contains("despues")
        || user_input.to_lowercase().contains("luego");
    if complex {
        emit(&app, "status", "planning", None);
    }

    let mut used_tools: Vec<String> = Vec::new();

    for iter in 0..MAX_TOOL_ITERATIONS {
        let (content, tool_calls) = llm
            .chat(&messages, Some(&tools_def))
            .await
            .map_err(|e| e.to_string())?;

        if let Some(calls) = tool_calls {
            if !calls.is_empty() {
                messages.push(ChatMessage {
                    role: "assistant".into(),
                    content: content.clone(),
                    tool_calls: Some(calls.clone()),
                    tool_call_id: None,
                    name: None,
                });

                for tc in calls {
                    let name = tc.function.name.clone();
                    let args = tc.function.arguments.clone();

                    // Evitar repeticion exacta tool+args en la misma corrida
                    let sig = format!("{}:{}", name, args);
                    if used_tools.iter().filter(|x| *x == &sig).count() >= 2 {
                        let skip = format!(
                            "Omitido: la herramienta {} ya se ejecuto dos veces con los mismos argumentos.",
                            name
                        );
                        messages.push(ChatMessage {
                            role: "tool".into(),
                            content: Some(skip),
                            tool_calls: None,
                            tool_call_id: Some(tc.id),
                            name: Some(name),
                        });
                        continue;
                    }
                    used_tools.push(sig);

                    emit(
                        &app,
                        "tool",
                        &name,
                        Some(serde_json::json!({ "arguments": args, "iteration": iter })),
                    );
                    emit(&app, "status", "executing", None);

                    let result = tools::dispatch(&name, &args).await;

                    emit(&app, "status", "verifying", None);
                    let (status, vmsg) = verify::verify_tool_result(&name, &args, &result);
                    let combined = format!("{}\n{}", result, vmsg);

                    let preview: String = combined.chars().take(500).collect();
                    emit(
                        &app,
                        "tool_result",
                        &preview,
                        Some(serde_json::json!({
                            "tool": name,
                            "verify": status.label()
                        })),
                    );

                    messages.push(ChatMessage {
                        role: "tool".into(),
                        content: Some(combined),
                        tool_calls: None,
                        tool_call_id: Some(tc.id),
                        name: Some(name),
                    });
                }
                emit(&app, "status", "thinking", None);
                continue;
            }
        }

        let final_text = content.unwrap_or_else(|| "(sin respuesta)".to_string());
        emit(&app, "message", &final_text, None);
        emit(&app, "status", "idle", None);
        return Ok(final_text);
    }

    emit(
        &app,
        "error",
        "Se alcanzo el limite de iteraciones de herramientas.",
        None,
    );
    Err("Se alcanzo el limite de iteraciones de herramientas.".into())
}
