use crate::api::{ChatMessage, Client};
use crate::agent;
use anyhow::Result;
use rustyline::DefaultEditor;

pub async fn run(client: &Client) -> Result<()> {
    println!("Type /help for commands. Attach a file with @path/to/file. Ctrl+C or /exit to quit.\n");
    let mut rl = DefaultEditor::new()?;
    let mut history: Vec<ChatMessage> = vec![
        ChatMessage { role: "system".to_string(), content: agent::system_prompt() },
    ];

    loop {
        let line = rl.readline("clobak > ");
        let Ok(input) = line else { break; };
        let input = input.trim().to_string();
        if input.is_empty() { continue; }
        let _ = rl.add_history_entry(&input);

        match input.as_str() {
            "/exit" | "/quit" => break,
            "/help" => {
                println!("/help  show this\n/model <id>  switch model\n/clear  clear history\n/exit  quit\n@file  include file contents in your next question");
                continue;
            }
            "/clear" => { history.truncate(1); println!("History cleared."); continue; }
            _ => {}
        }
        if let Some(m) = input.strip_prefix("/model ") {
            println!("Model switch is per-session in this build. Restart with: clobak --model {m}");
            continue;
        }

        let mut prompt = input.clone();
        for part in input.split_whitespace() {
            if let Some(path) = part.strip_prefix('@') {
                if let Ok(content) = crate::tools::read_file(path) {
                    prompt = prompt.replace(part, &format!("\n--- File: {path} ---\n{content}\n--- end ---\n"));
                }
            }
        }

        history.push(ChatMessage { role: "user".to_string(), content: prompt });
        match client.chat_stream(history.clone()).await {
            Ok(reply) => history.push(ChatMessage { role: "assistant".to_string(), content: reply }),
            Err(e) => eprintln!("Error: {e}"),
        }
    }
    println!("Ate mais!");
    Ok(())
}
