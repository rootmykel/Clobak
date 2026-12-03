use crate::config::Config;

const LOGO: &str = r#"
      _.-"""-._
    .'  .--.  '.   engrenagem
   /  .'    '.  \
   |  ( o  o )  |  olhinhos
   \  '.____.'  /
    '.  _.._  .'
      '-....-'
   ___ _     ___  ___   _   _  __
  / __| |   / _ \| _ ) /_\ | |/ /
 | (__| |__| (_) | _ \/ _ \| ' <
  \___|____\___/|___/_/ \_\_|\_\
"#;

pub fn show_splash(cfg: &Config, plain: bool) {
    if plain {
        println!("clobak v{} - by rootmykel & mottz", env!("CARGO_PKG_VERSION"));
        return;
    }
    let red = "\x1b[31m";
    let dim = "\x1b[2m";
    let bold = "\x1b[1m";
    let reset = "\x1b[0m";
    let green = "\x1b[32m";
    let yellow = "\x1b[33m";

    println!("{red}{LOGO}{reset}");
    println!("{bold}  lightweight terminal coding assistant{reset}");
    println!("{dim}  by rootmykel & mottz  -  feito no Brasil{reset}");
    println!();
    let auth = if cfg.api_key.is_some() {
        format!("{green}● connected via OpenRouter{reset}")
    } else {
        format!("{yellow}○ not signed in - run `clobak login`{reset}")
    };
    println!("  {auth}   {dim}model:{reset} {}", cfg.model);
    println!("  {dim}tips:{reset}  /help  -  /model  -  @file to attach a file  -  Ctrl+C to exit");
    println!("{dim}  ---------------------------------------------{reset}");
    println!();
}
