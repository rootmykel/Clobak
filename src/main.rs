mod agent;
mod api;
mod auth;
mod cli;
mod config;
mod repl;
mod splash;
mod tools;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, ConfigAction};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut cfg = config::load();

    if cfg.api_key.is_none() {
        if let Ok(k) = std::env::var("CLOBAK_API_KEY") {
            if !k.trim().is_empty() { cfg.api_key = Some(k); }
        }
    }
    if let Some(m) = &cli.model { cfg.model = m.clone(); }

    match &cli.command {
        Some(Commands::Login { no_browser, port }) => {
            auth::login(*no_browser, *port).await?;
            return Ok(());
        }
        Some(Commands::Logout) => {
            config::clear_key()?;
            println!("Signed out. Key deleted locally.");
            return Ok(());
        }
        Some(Commands::Whoami) => {
            println!("clobak v{}", env!("CARGO_PKG_VERSION"));
            println!("config: {}", config::config_path()?.display());
            println!("model: {}", cfg.model);
            println!("auth: {}", if cfg.api_key.is_some() { "signed in via OpenRouter" } else { "not signed in - run `clobak login`" });
            return Ok(());
        }
        Some(Commands::Config { action }) => match action {
            ConfigAction::Model { model } => {
                cfg.model = model.clone();
                config::save(&cfg)?;
                println!("Default model set to {model}");
            }
            ConfigAction::Path => println!("{}", config::config_path()?.display()),
        },
        Some(Commands::Version) => {
            println!("clobak {} - by rootmykel & mottz", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        _ => {}
    }
    if let Some(Commands::Config { .. }) = &cli.command { return Ok(()); }

    if !cli.no_splash && cfg.splash {
        splash::show_splash(&cfg, cli.plain);
    }

    let prompt = if let Some(Commands::Ask { prompt }) = &cli.command {
        Some(prompt.clone())
    } else {
        cli.prompt.clone()
    };

    if let Some(p) = prompt {
        let key = auth::require_key()?;
        let client = api::Client::new(key, cfg.model.clone());
        let answer = agent::ask(&client, &p).await?;
        println!("{answer}");
        return Ok(());
    }

    let key = auth::require_key()?;
    let client = api::Client::new(key, cfg.model.clone());
    repl::run(&client).await?;
    Ok(())
}
