use crate::llm::{self, ChatMessage, LlmClient};
use crate::tools;
use crate::config::MAX_TOOL_ITERATIONS;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentEvent {
    pub kind: String,
    pub content: String,
    pub extra: Option<serde_json::Value>,
}

pub async fn run_agent(
    app: AppHandle,
    user_input: String,
    history: Vec<ChatMessage>,
) -> Result<String, String> {
    let llm = LlmClient::from_env().map_err(|e| e.to_string())?;

    let mut messages: Vec<ChatMessage> = Vec::new();
    messages.push(ChatMessage {
        role: "system".into(),
        content: Some(llm::system_prompt()),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    });
    messages.extend(history);
    messages.push(ChatMessage {
        role: "user".into(),
        content: Some(user_input),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    });

    let tools_def = llm::tool_definitions();

    let _ = app.emit("agent-event", AgentEvent {
        kind: "status".into(),
        content: "thinking".into(),
        extra: None,
    });

    for _ in 0..MAX_TOOL_ITERATIONS {
        let (content, tool_calls) = llm
            .chat(&messages, Some(&tools_def))
            .await
            .map_err(|e| e.to_string())?;

        if let Some(calls) = tool_calls {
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

                let _ = app.emit("agent-event", AgentEvent {
                    kind: "tool".into(),
                    content: name.clone(),
                    extra: Some(serde_json::json!({ "arguments": args })),
                });

                let result = tools::dispatch(&name, &args).await;

                if result.starts_with("PLAN_ORGANIZACION|") {
                    let _ = app.emit("agent-event", AgentEvent {
                        kind: "plan".into(),
                        content: result.clone(),
                        extra: None,
                    });
                }

                messages.push(ChatMessage {
                    role: "tool".into(),
                    content: Some(result),
                    tool_calls: None,
                    tool_call_id: Some(tc.id),
                    name: Some(name),
                });
            }
            continue;
        }

        let final_text = content.unwrap_or_else(|| "(sin respuesta)".to_string());
        let _ = app.emit("agent-event", AgentEvent {
            kind: "message".into(),
            content: final_text.clone(),
            extra: None,
        });
        let _ = app.emit("agent-event", AgentEvent {
            kind: "status".into(),
            content: "idle".into(),
            extra: None,
        });
        return Ok(final_text);
    }

    let _ = app.emit("agent-event", AgentEvent {
        kind: "error".into(),
        content: "Se alcanzo el limite de iteraciones de herramientas.".into(),
        extra: None,
    });
    Err("Se alcanzo el limite de iteraciones de herramientas.".into())
}
