use crate::api::{ChatMessage, Client, ToolCall};
use crate::tools;
use anyhow::Result;

pub fn system_prompt() -> String {
    r#"You are clobak, a fast terminal coding assistant by rootmykel & mottz.
Be concise, give working code first, explain after. Prefer local files: use read_file / list_files / search_code before guessing.
Never invent file contents. If you need to run a command, show it and ask for approval first.
Keep answers short unless the user asks for detail. Use markdown code blocks."#.to_string()
}

pub async fn run_tool_call(call: &ToolCall) -> String {
    let args: serde_json::Value = serde_json::from_str(&call.function.arguments)
        .unwrap_or(serde_json::json!({}));
    let get = |k: &str| args[k].as_str().unwrap_or("").to_string();
    match call.function.name.as_str() {
        "read_file" => tools::read_file(&get("path")).unwrap_or_else(|e| format!("Error: {e}")),
        "list_files" => tools::list_files(&get("path")).unwrap_or_else(|e| format!("Error: {e}")),
        "search_code" => {
            let query = get("query");
            let path_owned = get("path");
            let path: &str = if path_owned.is_empty() { "." } else { &path_owned };
            tools::search_code(&query, path).unwrap_or_else(|e| format!("Error: {e}"))
        }
        other => format!("Unknown tool: {other}"),
    }
}

pub async fn ask(client: &Client, user_text: &str) -> Result<String> {
    let mut messages = vec![
        ChatMessage { role: "system".to_string(), content: system_prompt() },
        ChatMessage { role: "user".to_string(), content: user_text.to_string() },
    ];
    for _ in 0..4 {
        let (text, tool_calls) = client.chat_once(messages.clone()).await?;
        if tool_calls.is_empty() {
            return Ok(text);
        }
        messages.push(ChatMessage { role: "assistant".to_string(), content: text });
        for call in &tool_calls {
            let out = run_tool_call(call).await;
            messages.push(ChatMessage {
                role: "tool".to_string(),
                content: format!("Tool {} result:\n{out}", call.function.name),
            });
        }
    }
    let (text, _) = client.chat_once(messages).await?;
    Ok(text)
}