# Neox G

**Your intelligent desktop agent.**

Neox G is a **Windows desktop AI agent** built with **Rust + Tauri v2**. It reasons with cloud (or local) LLMs, executes **real tools** on your PC under a strict security model, verifies important results, and keeps a small **local memory** of preferences and project notes.

> Not a chatbot wrapper. Tool calls hit a real dispatcher that creates folders, moves files, opens whitelisted apps, and researches the web — then returns verified outcomes to the agent loop.

---

## What it can do (implemented)

- **Secure file tools** — search, list, read, write (dry-run), open, create folders, move, rename, organize by category, file info
- **Whitelisted apps** — browser, Explorer, terminal, VS Code, calculator, Notepad, GitHub Desktop (and related aliases)
- **Web research** — DuckDuckGo HTML + page text extraction with source URLs
- **Multi-tool agent loop** — understand → plan (complex tasks) → execute → observe → verify → recover
- **Local memory** — preferences / project notes stored on device (no secrets; user-clearable)
- **Multi-provider LLM config** — NVIDIA NIM, OpenAI, OpenRouter, Ollama, or custom OpenAI-compatible base URL
- **Voice** — optional TTS; STT via Web Speech when the WebView supports it (often limited on Windows WebView2)
- **Reactive particle sphere** — states driven by real agent events (thinking, planning, executing, verifying, speaking…)
- **Windows installers** — MSI + NSIS via GitHub Actions

---

## Architecture

```mermaid
flowchart TD
  User[User] --> UI[Neox G UI]
  UI --> Agent[Agent loop]
  Agent --> LLM[LLM provider OpenAI-compatible]
  Agent --> Dispatch[Tool dispatcher]
  Dispatch --> Files[File tools + security]
  Dispatch --> Apps[App whitelist]
  Dispatch --> Web[Web research]
  Dispatch --> Memory[Local memory]
  Dispatch --> Verify[Post-action verify]
  Verify --> Agent
  Agent --> UI
```

---

## Stack

| Layer | Tech |
|-------|------|
| Shell | Tauri 2 |
| Backend | Rust |
| Frontend | HTML / CSS / JS / Canvas |
| LLM | OpenAI-compatible HTTP APIs |
| CI | GitHub Actions (`windows-latest`) |

---

## Install (no terminal required for end users)

1. Open the latest successful workflow:  
   [Actions → Build Windows Installer](https://github.com/Neox7z/asistente-hibrido/actions/workflows/build-windows.yml)
2. Download the **`windows-installers`** artifact
3. Run the `.msi` or NSIS `.exe`
4. Open **Neox G** → **⚙** → paste API key → choose provider → **Guardar**

> Official GitHub **Releases** may not be published yet; Actions artifacts are the supported download path.

---

## Configure providers

| Provider | Base URL (typical) | Notes |
|----------|-------------------|--------|
| NVIDIA NIM | `https://integrate.api.nvidia.com/v1` | Free key from [build.nvidia.com](https://build.nvidia.com) |
| OpenAI | `https://api.openai.com/v1` | Your OpenAI key |
| OpenRouter | `https://openrouter.ai/api/v1` | Unified router |
| Ollama | `http://127.0.0.1:11434/v1` | Local models; no cloud key |
| Custom | any OpenAI-compatible `/v1` | Advanced |

Keys are stored only in the local app config directory (`neox_g/settings.json`). **Never commit keys.**

---

## Example prompts

- `Busca un PDF en mis descargas`
- `Crea la carpeta documentos/ProyectoNeox`
- `Abre la calculadora`
- `Organiza mis descargas y primero muéstrame el plan`
- `Investiga PostgreSQL vs SQLite y guarda un resumen en documentos`

---

## Security

- **Allowlisted roots only**: Desktop / Downloads / Documents (OS known folders, ES+EN) + Neox workspace
- **Path traversal blocked** in the Rust security layer
- **No arbitrary shell**
- **No silent deletes**
- Medium-risk ops (move / organize / overwrite) default to **dry-run** until confirmed
- Memory refuses to store strings that look like secrets

---

## Develop

```bash
git clone https://github.com/Neox7z/asistente-hibrido.git
cd asistente-hibrido
npm install
npm run dev
```

Tests (Rust):

```bash
cd src-tauri && cargo test --lib
```

Windows package:

```bash
npm run tauri build
```

---

## Roadmap

**Implemented**
- Secure Windows tools + verification hooks
- Agent multi-tool loop with iteration limits
- Local memory + multi-provider settings
- CI installers + automated tests

**In progress / limited**
- Reliable STT inside Tauri WebView on Windows
- Richer planner UI (plan is internal + status events today)

**Planned**
- Optional stronger local STT backend
- GitHub Releases automation
- Deeper project memory UX

---

## License

MIT (see repository if a LICENSE file is present).
