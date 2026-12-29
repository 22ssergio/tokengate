# ESTADO (relevo OpenCode ↔ Claude)

> Mantener corto. Borrar pasos viejos/repetidos y agrupar.

## Proyectos
- `tokengate-update` (Windows): toolbox externo -> Diario, Traductor, QA (`lanzar_*.bat`).
- `tokengate.lnk` -> `\\wsl.localhost\Ubuntu\home\sergo\proyectos\tokengate`. Rust (compressor/router/cli) + Studio web BYOK (single HTML, `localStorage`, SSE con fetch). `origin` = `22ssergio/tokengate` (`main` en `0d686d1` con modal `#tg-modal`).
- `tokengate-ai.github.io`: repo de GitHub Pages (`tokengate-ai/tokengate-ai.github.io`, `main`, desde raíz, sin workflow); base `e053d3f` — verificar/sincronizar espejo con `0d686d1`.
- `frametune` (WSL): limpio (`6250a16`), NO tocar.

## Decisiones
- Toolbox de Windows sigue como **apoyo externo**; QA incluye `cargo test --workspace --lib` de tokengate como check opcional.
- Panel `<details id="tb-panel">` renombrado a **"Notas, compresor y pruebas"** + `<script>` IIFE aislado en el Studio: Diario 3 líneas (`tokengate_byok_diario_v1`, exporta MD), Traductor con compresión >20 líneas en cliente, QA de navegador (`tokengate_byok_qa_v1`). Sin rutas locales.
- Ambos selectores (`#provider-select` y `#quick-model-select`): solo **Gemini** activo y por defecto; `<optgroup label="Próximamente" disabled>` con "Sin restricción", "Crear imágenes" y "Crear videos" deshabilitados y grises; opción "Local" eliminada en ambos. Guard JS mínimo fuerza `gemini` al cargar/cambiar. SSE, `handleSend`, BYOK, inyección y `tb-*` intactos.
- Mejora 1 aplicada en `tb-*`: checkbox «Inyectar notas relevantes» (`tokengate_byok_diario_inyectar_v1`), `pinned` + tope 3, inyección por captura antes de Enviar/Enter y restauración posterior.
- UX del modal (`#tg-modal`): eliminadas la franja fija bajo `<header>` y el aviso/script `tokengate_tb_help_dismissed_v1` de dentro de `tb-panel`. Ventana centrada con `backdrop-filter: blur(8px)`, cierre con `×`, clic fuera o `Escape`, pestañas **API key** y **Guía del panel**.
- Backups fuera del repo: `/tmp/tokengate-index-backup-*.html`.
- Publicación web: la fuente oficial es `web/index.html`; espejo a `tokengate-ai/tokengate-ai.github.io` copiando `web/index.html` a `index.html` en clon temporal en `/tmp`.

## Util WSL (solo si hace falta)
- `cd /home/sergo/proyectos/tokengate && cargo build --release -p tokengate-cli`

## Como usar
- Doble clic en Windows: `lanzar_diario.bat`, `lanzar_traductor.bat`, `lanzar_qa.bat`.
- En la web: abrir "Notas, compresor y pruebas" (abajo de Ajustes BYOK). Ajustes BYOK > Proveedor = Gemini. Botones `¿API key?` y `Guía del panel` para abrir el modal.

## Ultimo cambio
- 2026-12-29: modal `#tg-modal` subido en `22ssergio/tokengate` (`0d686d1`), revisado en navegador; `frametune` intacto.

## Siguiente paso
- Verificar/publicar `index.html` en `tokengate-ai/tokengate-ai.github.io` y comprobar en Brave con `Ctrl+Shift+R`.
