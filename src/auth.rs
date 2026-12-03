use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::config::{load, save};

const AUTH_URL: &str = "https://openrouter.ai/auth";
const EXCHANGE_URL: &str = "https://openrouter.ai/api/v1/auth/keys";

/// PKCE: verifier is 64 random bytes, base64url encoded. Challenge is SHA256(verifier).
fn pkce_pair() -> (String, String) {
    let mut bytes = [0u8; 64];
    rand::thread_rng().fill_bytes(&mut bytes);
    let verifier = URL_SAFE_NO_PAD.encode(bytes);
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(hasher.finalize());
    (verifier, challenge)
}

#[derive(Deserialize)]
struct KeyResponse {
    key: String,
}

async fn exchange_code(code: &str, verifier: &str) -> Result<String> {
    let client = reqwest::Client::new();
    let body = serde_json::json!({
        "code": code,
        "code_verifier": verifier,
        "code_challenge_method": "S256",
    });
    let res = client.post(EXCHANGE_URL).json(&body).send().await?;
    if !res.status().is_success() {
        let txt = res.text().await.unwrap_or_default();
        bail!("OpenRouter rejected the code: {txt}. Codes expire after 10 minutes, try `clobak login` again.");
    }
    let parsed: KeyResponse = res.json().await?;
    Ok(parsed.key)
}

/// Start localhost listener, open browser, wait for ?code=, exchange it.
/// If no_browser is true, print URL and ask user to paste the code (Termux / SSH / headless).
pub async fn login(no_browser: bool, port: u16) -> Result<()> {
    let (verifier, challenge) = pkce_pair();

    if no_browser {
        let url = format!("{AUTH_URL}?code_challenge={challenge}&code_challenge_method=S256&key_label=clobak");
        println!("\n1. Open this URL and sign in with OpenRouter:");
        println!("   {url}");
        println!("\n2. Copy the code shown on the page and paste it here.");
        print!("Code: ");
        use std::io::Write;
        std::io::stdout().flush()?;
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        let code = line.trim();
        if code.is_empty() { bail!("No code pasted."); }
        let key = exchange_code(code, &verifier).await?;
        persist(key)?;
        return Ok(());
    }

    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).await
        .context("Could not bind localhost callback. Try `clobak login --no-browser` on SSH / Termux.")?;
    let local_port = listener.local_addr()?.port();
    let callback = format!("http://localhost:{local_port}/callback");
    let encoded_cb = url::form_urlencoded::byte_serialize(callback.as_bytes()).collect::<String>();
    let url = format!("{AUTH_URL}?callback_url={encoded_cb}&code_challenge={challenge}&code_challenge_method=S256&key_label=clobak");

    println!("\nOpening browser to sign in with OpenRouter...");
    println!("If it does not open, visit:\n  {url}\n");
    let _ = open::that(&url);

    let (mut socket, _) = listener.accept().await?;
    let mut buf = [0u8; 4096];
    let n = socket.read(&mut buf).await?;
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next().unwrap_or("");
    let path = first_line.split_whitespace().nth(1).unwrap_or("");
    let query: HashMap<String, String> = url::form_urlencoded::parse(path.split('?').nth(1).unwrap_or("").as_bytes())
        .into_owned().collect();

    let html = if let Some(code) = query.get("code") {
        let key = exchange_code(code, &verifier).await?;
        persist(key)?;
        "<h1>Connected! You can close this tab and return to the terminal.</h1><p>clobak is signed in with OpenRouter.</p>"
    } else {
        "<h1>Login cancelled</h1><p>No code received. Run `clobak login` again.</p>"
    };
    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}", html.len(), html);
    let _ = socket.write_all(resp.as_bytes()).await;
    Ok(())
}

fn persist(key: String) -> Result<()> {
    let mut cfg = load();
    cfg.api_key = Some(key);
    save(&cfg)?;
    println!("\nSigned in with OpenRouter. Your key is stored locally in ~/.config/clobak/config.toml (0600).");
    println!("Billing stays on your own OpenRouter account / credits / workspace. clobak never sees your password.");
    Ok(())
}

pub fn require_key() -> Result<String> {
    let cfg = load();
    match cfg.api_key {
        Some(k) if !k.trim().is_empty() => Ok(k),
        _ => {
            println!("You are not signed in yet.");
            println!("Run `clobak login` to sign in with OpenRouter. It opens your browser, no API key to copy.");
            println!("Fallback (not default): set CLOBAK_API_KEY or use `clobak login` then paste a key if you prefer.");
            bail!("not authenticated")
        }
    }
}
