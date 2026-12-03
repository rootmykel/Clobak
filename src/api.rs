use anyhow::{Context, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

const BASE: &str = "https://openrouter.ai/api/v1";

#[derive(Debug, Clone, Serialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ChoiceMessage,
}

#[derive(Debug, Deserialize)]
struct ChoiceMessage {
    content: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ToolCall {
    pub id: String,
    pub function: ToolFunction,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ToolFunction {
    pub name: String,
    pub arguments: String,
}

pub struct Client {
    http: reqwest::Client,
    key: String,
    pub model: String,
}

impl Client {
    pub fn new(key: String, model: String) -> Self {
        Self {
            http: reqwest::Client::builder()
                .user_agent("clobak/0.1.0")
                .build()
                .expect("http client"),
            key,
            model,
        }
    }

    fn tools_schema() -> Vec<serde_json::Value> {
        vec![
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": "read_file",
                    "description": "Read a local file. Use for code, configs, docs.",
                    "parameters": { "type": "object", "properties": { "path": { "type": "string" } }, "required": ["path"] }
                }
            }),
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": "list_files",
                    "description": "List files in a directory, respecting .gitignore style skips.",
                    "parameters": { "type": "object", "properties": { "path": { "type": "string" } }, "required": ["path"] }
                }
            }),
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": "search_code",
                    "description": "Search for text in files under a directory.",
                    "parameters": { "type": "object", "properties": { "query": { "type": "string" }, "path": { "type": "string" } }, "required": ["query"] }
                }
            }),
        ]
    }

    pub async fn chat_once(&self, messages: Vec<ChatMessage>) -> Result<(String, Vec<ToolCall>)> {
        let req = ChatRequest {
            model: self.model.clone(),
            messages,
            stream: false,
            tools: Some(Self::tools_schema()),
        };
        let res = self.http.post(format!("{BASE}/chat/completions"))
            .header("Authorization", format!("Bearer {}", self.key))
            .header("HTTP-Referer", "https://github.com/rootmykel/clobak")
            .header("X-Title", "clobak")
            .json(&req)
            .send()
            .await
            .context("Could not reach OpenRouter. Check your connection.")?;
        if !res.status().is_success() {
            let txt = res.text().await.unwrap_or_default();
            anyhow::bail!("OpenRouter error: {txt}");
        }
        let parsed: ChatResponse = res.json().await?;
        let msg = parsed.choices.into_iter().next().context("Empty response from model")?.message;
        Ok((msg.content.unwrap_or_default(), msg.tool_calls.unwrap_or_default()))
    }

    pub async fn chat_stream(&self, messages: Vec<ChatMessage>) -> Result<String> {
        let req = ChatRequest { model: self.model.clone(), messages, stream: true, tools: None };
        let mut stream = self.http.post(format!("{BASE}/chat/completions"))
            .header("Authorization", format!("Bearer {}", self.key))
            .header("HTTP-Referer", "https://github.com/rootmykel/clobak")
            .header("X-Title", "clobak")
            .json(&req)
            .send()
            .await?
            .bytes_stream();

        let mut full = String::new();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            let text = String::from_utf8_lossy(&chunk);
            for line in text.lines() {
                let Some(data) = line.strip_prefix("data: ") else { continue };
                if data.trim() == "[DONE]" { break; }
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(data) {
                    if let Some(delta) = v["choices"][0]["delta"]["content"].as_str() {
                        print!("{delta}");
                        use std::io::Write;
                        let _ = std::io::stdout().flush();
                        full.push_str(delta);
                    }
                }
            }
        }
        println!();
        Ok(full)
    }
}
