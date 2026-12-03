# clobak — terminal coding assistant

![Clobak logo](assets/logo.png)

 ## Install — 1 command

### macOS / Linux
```bash
curl -fsSL https://raw.githubusercontent.com/rootmykel/clobak/main/install.sh | sh
```

### macOS — Homebrew
```bash
brew tap rootmykel/clobak
brew install clobak
```

### npm (works on macOS, Windows, Linux)
```bash
npm install -g clobak
# or
npx clobak
```

### Windows — PowerShell
```powershell
irm https://raw.githubusercontent.com/rootmykel/clobak/main/install.ps1 | iex
```

### Android — Termux
```bash
pkg update && pkg install -y curl
curl -fsSL https://raw.githubusercontent.com/rootmykel/clobak/main/install.sh | sh
# Termux uses $PREFIX/bin, the installer detects it automatically
```

### From source
```bash
cargo install --git https://github.com/rootmykel/clobak
```

## First run

```bash
clobak
```

You will see the splash screen, then:

```bash
clobak login
```

That is the **default auth**. It opens your browser, you sign in with **OpenRouter**, you authorize `clobak`, and clobak gets a key tied to *your* OpenRouter account. Billing stays on your account / credits / workspace. clobak never sees your password.

No API key copy-paste. No key in the default flow.

Headless / SSH / Termux without a browser:
```bash
clobak login --no-browser
# paste the code shown on the page
```

Fallback (not default): `CLOBAK_API_KEY=sk-or-... clobak`

## Use it

```bash
clobak "explain this function @src/main.rs"
clobak ask "refactor this to use async"
clobak --model openrouter/auto "what does this repo do?"
clobak              # interactive chat
clobak whoami
clobak logout
```

In chat:
- `@src/api.rs` — attach a file
- `/model <id>` — switch model
- `/clear`, `/help`, `/exit`

## How it works

- **Rust, single binary** — `cargo build --release` → one portable binary. No runtime.
- **Local-first tools** — `read_file`, `list_files`, `search_code` run on your machine. Only prompts go to OpenRouter.
- **OpenRouter PKCE** — `code_verifier` → `code_challenge = base64url(sha256(verifier))` → `https://openrouter.ai/auth?callback_url=http://localhost:<port>/callback&code_challenge=...` → exchange `code` at `POST /api/v1/auth/keys`. Key stored at `~/.config/clobak/config.toml` with `0600` perms.
- **Fast REPL** — streaming via `reqwest`, `rustyline` history, no TUI framework on startup. Splash is one ANSI print.

## Project structure

```
Cargo.toml
src/
  main.rs      CLI entry, splash gating, subcommands
  cli.rs       clap definitions
  splash.rs    splash screen (ANSI, instant)
  auth.rs      OpenRouter PKCE login / logout / require_key
  config.rs    ~/.config/clobak/config.toml (0600)
  api.rs       OpenRouter chat completions + streaming + tools schema
  agent.rs     tool loop (max 4 rounds) + system prompt
  repl.rs      interactive loop, @file expansion
  tools.rs     local file tools
Formula/clobak.rb        Homebrew formula
package.json + scripts/npm-install.js   npm global wrapper
install.sh / install.ps1                curl installers
.github/workflows/release.yml           cross-platform releases
```

## Dev

```bash
cargo run -- --help
cargo run -- login
cargo run -- "hello @Cargo.toml"
```

## Roadmap

- [ ] `clobak edit` — apply diffs with approval
- [ ] Shell command approval (`/allow`)
- [ ] Keychain storage (macOS Keychain, Windows Credential Manager, Secret Service)
- [ ] Offline mode: local model via Ollama / llama.cpp when no network
- [ ] `clobak init` — repo-aware system prompt

MIT — rootmykel & mottz
