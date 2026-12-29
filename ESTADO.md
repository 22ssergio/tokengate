# ESTADO (relevo OpenCode ↔ Claude)

> Mantener corto. Borrar pasos viejos/repetidos y agrupar.

## Proyectos
- `tokengate-update` (Windows): toolbox externo → Diario, Traductor, QA (`lanzar_*.bat`).
- `tokengate` (WSL): Rust (compressor/router/cli) + Studio web BYOK (single HTML, `localStorage`, SSE con fetch). `origin` = `22ssergio/tokengate` (`main` en `b907fb7`, v1.1.0 PR1+PR2).
- `tokengate-ai.github.io`: espejo de GitHub Pages (`tokengate-ai/tokengate-ai.github.io`, `main` en `80c2525`, Pages desde raíz). `index.html` = `web/index.html`; demo obsoleta eliminada.
- `frametune` (WSL): limpio (`6250a16`), NO tocar.

## Decisiones
- Toolbox de Windows sigue como **apoyo externo**; QA incluye `cargo test --workspace --lib` de tokengate como check opcional.
- Panel `<details id="tb-panel">` con IIFE aislado: Diario 3 líneas (`tokengate_byok_diario_v1`), Traductor con compresión >20 líneas, QA de navegador (`tokengate_byok_qa_v1`, 15 checks). Inyección selectiva de notas `pinned` (tope 3, restaura `systemPrompt`, `tokengate_byok_diario_inyectar_v1`).
- Ambos selectores: solo **Gemini** activo + `<optgroup label="Próximamente" disabled>`; guard `forzarGemini()`.
- Modal `#tg-modal` centrado con blur, pestañas API key / Guía, cierre × / clic fuera / Escape; selector de 7 idiomas (41 cadenas: hero, modal y errores) + RTL en header/sidebar/modal (`tokengate_lang_v1`).
- **PR1 v1.1.0 (seguridad BYOK):** clave en `x-goog-api-key` (nunca en query string), allowlist de host para endpoints + confirmación visible para Base URL personalizada (`tokengate_byok_custom_endpoint_v1`); «Olvidar» propagado entre pestañas por `storage` + `BroadcastChannel`; `redactSecrets` ampliado (`sk-`, `Bearer`, `x-goog-api-key`) y aplicado a `thread.summary`; imágenes importadas solo raster `data:` o hosts permitidos/consentimiento (`tokengate_byok_remote_media_v1`).
- Publicación: fuente oficial `web/index.html`, copia `web/tokengate-demo.html`, espejo `index.html`; `.github/workflows/sync-pages.yml` sincroniza si existe el secreto `PAGES_SYNC_TOKEN` (si no, se salta). Backups fuera del repo: `/tmp/tokengate-index-backup-*.html`.

## Util WSL (solo si hace falta)
- `cd /home/sergo/proyectos/tokengate && cargo build --release -p tokengate-cli`

## Como usar
- Doble clic en Windows: `lanzar_diario.bat`, `lanzar_traductor.bat`, `lanzar_qa.bat`.
- En la web: "Notas y QA" (abajo de Ajustes BYOK) → "Ejecutar QA del Studio"; "Olvidar" borra la clave en todas las pestañas.

- **PR2 v1.1.0 (producto/identidad):** errores accionables 400/401/403/429/5xx y `Failed to fetch` (pista CORS/preflight `x-goog-api-key`, todo filtrado por `redactSecrets`); hero sin clave con acceso directo a Traductor/Diario/QA offline y botón al campo `#api-key-input`; identidad «1 archivo · sin servidor · sin telemetría · QA en 1 clic» y «solo Gemini por seguridad · Próximamente»; i18n 7 idiomas × 41 cadenas + RTL; HTML compactado a 100679 bytes (< ~100 KB).

## Ultimo cambio
- 2026-12-30: PR2 de v1.1.0 aplicado y pusheado, QA VERDE (14 OK / 1 salta, 15 checks), `cargo test --workspace --lib` OK, verificado en navegador (errores simulados, RTL, hardening PR1 intacto).

## Siguiente paso
- Ninguno pendiente de v1.1.0; mantener espejo `index.html` sincronizado y PR1/PR2 intactos.
