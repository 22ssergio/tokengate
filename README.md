# TOKENGATE

A lightweight, offline-first web interface (no backend) for iterating with **Gemini** in BYOK (*Bring Your Own Key*) mode, featuring a standalone header language selector (7 languages + automatic `rtl` support for Arabic), log compression, a quick engineering journal, and browser QA helpers.

> **v1.1.0 update (2 PRs):** Se han cerrado **PR 1** (hardening: cabecera `x-goog-api-key`, allowlist de `Base URL`, sync de «Olvidar» entre pestañas, bloqueo de importaciones hostiles y espejo de Pages) y **PR 2** (UX/identidad: errores `400–5xx`/`Failed to fetch` localizados y redactados, flujo sin clave offline, i18n `7×41` con RTL y bloque de identidad; `tokengate` `10d28e3`, Pages `5a3928a`, QA 15 checks en verde).

## What You Can Do With This AI

* **Direct Gemini chat (BYOK):** Send prompts and receive responses straight from the browser with no intermediate server.
* **Log and error compression:** Paste long stack traces or logs to condense context and cut token burn while iterating.
* **3-line engineering journal:** Record quick decisions (problem, change applied, and how to test it).
* **Browser QA support:** Verify visible states (such as green/red indicators) and UI changes.
* **Header internationalization (`#tg-lang-select`):** Switch between `ES`, `EN`, `FR`, `DE`, `JA`, `ZH`, and `AR` (with automatic `dir="rtl"` for Arabic) outside the modal.
* **Help modal (`#tg-modal`):** Quick reference for API key setup and the panel guide.

## How to Activate It

1. Open Studio in your browser (locally or from the public deployment).
2. Go to [Google AI Studio](https://aistudio.google.com/apikey), sign in, and create a Gemini API key.
3. Paste the key into the API key field in the top bar.
4. Choose whether to keep it in memory only or remember it in the browser (if your build includes that toggle).
5. Pick your language in the header dropdown (`#tg-lang-select`); if nothing is saved yet, it auto-detects from the browser and persists in `localStorage` under `tokengate_lang_v1`.

## Requirements

* **Modern browser** (such as Brave, Chrome, Edge, or Firefox) with JavaScript enabled and `localStorage` support.
* **Valid Gemini API key** (direct client-to-API requests).
* **For development or GitHub deployment:** Git and access to the repositories (`22ssergio/tokengate` as primary and, if using a public mirror, `tokengate-ai/tokengate-ai.github.io`).

## How It Is Built

* **Zero-framework / vanilla HTML + CSS + JS:** Designed to run without heavy build steps or mandatory external UI frameworks.
* **Backendless BYOK architecture:** Requests go directly from the browser to Gemini; your key is not routed through a custom backend.
* **Self-contained I18N:** Dictionary for 7 languages (`es`, `en`, `fr`, `de`, `ja`, `zh`, `ar`), initial detection via `navigator.languages` / `navigator.language`, persistence in `localStorage` (`tokengate_lang_v1`), and automatic `document.documentElement.dir` (`rtl`/`ltr`) switching.
* **Two-repository workflow:** Active edits in `web/index.html` (mirrored by `web/tokengate-demo.html`) inside the main repo, synced to `index.html` in the GitHub Pages mirror via `.github/workflows/sync-pages.yml` (requires a `PAGES_SYNC_TOKEN` secret with push access to `tokengate-ai/tokengate-ai.github.io`; otherwise the job is skipped).
* **BYOK endpoint safety:** The key is sent in the `x-goog-api-key` header (never in the query string). Only the official Gemini host is allowed by default; any custom Base URL requires explicit confirmation in *Ajustes BYOK*. Remote images in imported chats are blocked unless the user opts in.

## Verificación

```bash
cd /home/sergo/proyectos/tokengate
wc -c web/index.html web/tokengate-demo.html
sha256sum web/index.html web/tokengate-demo.html
cargo test --workspace --lib
curl -sSL [https://tokengate-ai.github.io/](https://tokengate-ai.github.io/) | sha256sum
