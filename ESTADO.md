# ESTADO (relevo OpenCode ↔ Claude)

> Mantener corto. Borrar pasos viejos/repetidos y agrupar.

## Proyectos
- `tokengate-update` (Windows): toolbox externo -> Diario, Traductor, QA (`lanzar_*.bat`).
- `tokengate.lnk` -> `\\wsl.localhost\Ubuntu\home\sergo\proyectos\tokengate`. Rust (compressor/router/cli) + Studio web BYOK (single HTML, `localStorage`, SSE con fetch). `origin` = `22ssergio/tokengate` (`main` sincronizado con mejora 1).
- `tokengate-ai.github.io`: repo de GitHub Pages (`tokengate-ai/tokengate-ai.github.io`, `main`, desde raíz, sin workflow); sincronizado en `e053d3f` con `web/index.html`.
- `frametune` (WSL): limpio (`6250a16`), NO tocar.

## Decisiones
- Toolbox de Windows sigue como **apoyo externo**; QA incluye `cargo test --workspace --lib` de tokengate como check opcional.
- Panel `<details id="tb-panel">` + `<script>` IIFE aislado en el Studio (348+, 0-): Diario 3 líneas (`tokengate_byok_diario_v1`, exporta MD), Traductor con compresión >20 líneas en cliente, QA de navegador (`tokengate_byok_qa_v1`). Sin rutas locales.
- Ambos selectores (`#provider-select` y `#quick-model-select`): solo **Gemini** activo y por defecto; `<optgroup label="Próximamente" disabled>` con "Sin restricción", "Crear imágenes" y "Crear videos" deshabilitados y grises; opción "Local" eliminada en ambos. Guard JS mínimo fuerza `gemini` al cargar/cambiar. SSE, BYOK y `tb-*` intactos.
- Mejora 1 aplicada en `tb-*`: checkbox «Inyectar notas relevantes» (`tokengate_byok_diario_inyectar_v1`), `pinned` + tope 3, inyección por captura antes de Enviar/Enter y restauración posterior (sin tocar `handleSend`/SSE/BYOK).
- Backups fuera del repo: `/tmp/tokengate-index-backup-.html` (panel), `/tmp/tokengate-index-backup-select.html` (`#provider-select`), `/tmp/tokengate-index-backup-quick.html` (`#quick-model-select`), `/tmp/tokengate-index-backup-inyectar.html` (mejora 1).
- Publicación web: la fuente oficial de la web es `web/index.html` (no `web/tokengate-demo.html`). La sincronización con `tokengate-ai/tokengate-ai.github.io` se hizo copiando `web/index.html` a `index.html` en un clon temporal (`/tmp/tokengate-pages-1798503658`, borrable).

## Util WSL (solo si hace falta)
- `cd /home/sergo/proyectos/tokengate && cargo build --release -p tokengate-cli`

## Como usar
- Doble clic en Windows: `lanzar_diario.bat`, `lanzar_traductor.bat`, `lanzar_qa.bat`.
- En la web: abrir "Herramientas de relevo: Diario, Traductor y QA" (abajo de Ajustes BYOK). Ajustes BYOK > Proveedor = Gemini.

## Ultimo cambio
- 2026-12-29: publicado Studio en `tokengate-ai.github.io` (`7cf7352..e053d3f`, +921/-388 en `index.html`), tras verificar `main` de `22ssergio/tokengate` al día con la mejora 1 en `tb-*` (QA VERDE 6 OK / 1 salta, `frametune` intacto).

## Siguiente paso
- Verificar en Brave (`Ctrl+Shift+R`) que `https://tokengate-ai.github.io` sirva el nuevo `index.html` y borrar `/tmp/tokengate-pages-1798503658`. Uso diario: no tocar Rust/CLI ni `frametune` salvo petición expresa; antes de otro cambio en `web/index.html`, reproducir backup en `/tmp`.
