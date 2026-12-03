use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "clobak",
    version,
    about = "Lightweight, local-first terminal coding assistant - by rootmykel & mottz"
)]
pub struct Cli {
    /// Prompt to send in one shot. If empty, opens interactive chat.
    #[arg(value_name = "PROMPT")]
    pub prompt: Option<String>,

    /// Model to use, e.g. openrouter/auto, anthropic/claude-sonnet-4.5
    #[arg(short, long, global = true, env = "CLOBAK_MODEL", value_name = "MODEL")]
    pub model: Option<String>,

    /// Don't show the splash screen
    #[arg(long, global = true)]
    pub no_splash: bool,

    /// Print with no color / no fancy UI (great for CI, Termux, piping)
    #[arg(long, global = true)]
    pub plain: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Start interactive chat (default when no prompt is given)
    Chat,
    /// Ask a single question and exit
    Ask {
        /// Question / task
        #[arg(value_name = "PROMPT")]
        prompt: String,
    },
    /// Sign in with your OpenRouter account (PKCE, browser flow). No API key copy-paste needed.
    Login {
        /// Don't open the browser, print the URL and paste the code back
        #[arg(long)]
        no_browser: bool,
        /// Localhost callback port. 0 = pick a free port
        #[arg(long, default_value_t = 0)]
        port: u16,
    },
    /// Sign out and delete the stored OpenRouter key
    Logout,
    /// Show auth status, current model and config path
    Whoami,
    /// Set a default model: clobak config model <model-id>
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Print version + install info
    Version,
}

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// Set default model
    Model {
        #[arg(value_name = "MODEL")]
        model: String,
    },
    /// Show config file path
    Path,
}