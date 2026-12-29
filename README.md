# tokengate

Studio web de un solo archivo con enfoque **BYOK (Bring Your Own Key)**, sin servidor ni telemetría, orientado a trabajar con Gemini desde el navegador e incluir herramientas offline (Traductor, Diario y QA).

## Estado actual (`v1.1.0`)

- **PR 1 — Hardening y seguridad:** cabecera `x-goog-api-key` (en lugar de `?key=` en la URL), allowlist para `Base URL`, sincronización entre pestañas para «Olvidar», bloqueo de importaciones hostiles (SVG / hosts externos) y sincronización con el espejo de GitHub Pages.
- **PR 2 — UX, i18n/RTL e identidad:** errores accionables y localizados (`400`/`401`/`403`/`429`/`5xx` y `TypeError: Failed to fetch` con pista de CORS/preflight) filtrados por `redactSecrets`; flujo sin clave con acceso directo offline; i18n `7×41` con soporte `dir="rtl"`; bloque visible de identidad y alcance.
- **Publicación y espejo:** `tokengate` en `10d28e3` y espejo `tokengate-ai.github.io` en `5a3928a` (`web/index.html` y `web/tokengate-demo.html` sincronizados, ~98,3 KB, QA del Studio en verde: 15 checks, 14 OK / 1 salta).

## Verificación

```bash
cd /home/sergo/proyectos/tokengate
wc -c web/index.html web/tokengate-demo.html
sha256sum web/index.html web/tokengate-demo.html
cargo test --workspace --lib
curl -sSL [https://tokengate-ai.github.io/](https://tokengate-ai.github.io/) | sha256sum

