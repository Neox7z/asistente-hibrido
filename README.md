# Asistente Híbrido

**Asistente de Escritorio** en **Rust + Tauri v2**: razonamiento en la nube (NVIDIA NIM / Groq / OpenRouter), herramientas locales seguras, voz y esfera de partículas.

> Tema oscuro, chat, esfera de partículas reactiva, micrófono, toggle de voz y configuración de API Key desde la UI (sin terminal).

## Características

- **LLM en la nube** (sin modelos pesados en local) — API compatible OpenAI
- **Herramientas seguras**: organizar carpetas, buscar/abrir archivos, apps en lista blanca, investigación web, crear archivos
- **Lista blanca de directorios** (Desktop, Downloads, Documents, workspace) + anti path-traversal
- **Voz**: entrada por micrófono (Web Speech) + respuesta opcional TTS
- **Esfera de partículas** reactiva a estados y al volumen del micrófono (Web Audio)
- **API Key por usuario** desde el botón ⚙ (no se incluye ninguna clave en el repo)
- **Instaladores Windows** (MSI + NSIS) vía GitHub Actions

## Requisitos de desarrollo

- [Rust](https://rustup.rs/)
- [Node.js 20+](https://nodejs.org/)
- [Prerrequisitos Tauri](https://v2.tauri.app/start/prerequisites/)

## Uso rápido (desarrollo)

```bash
git clone https://github.com/Neox7z/asistente-hibrido.git
cd asistente-hibrido
npm install
npm run dev
```

Al abrir la app, pulsa **⚙**, pega tu API key de [build.nvidia.com](https://build.nvidia.com) y Guarda.

## Build instalador Windows

```bash
npm install
npm run tauri build
# Salida: src-tauri/target/release/bundle/msi/ y nsis/
```

El workflow `.github/workflows/build-windows.yml` genera los instaladores en cada push a `main`.

## Seguridad

- `.env` y secretos quedan en `.gitignore`
- Prioridad de API key: variable de entorno → `.env` local → `settings.json` del usuario
- Sin borrado permanente de archivos; confirmación modal antes de reorganizar

## Licencia

MIT
