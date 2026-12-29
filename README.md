# tokengate Studio

Interfaz web ligera y *offline-first* (sin backend) para iterar con **Gemini** en modo BYOK (*Bring Your Own Key*), con selector de idioma independiente en la cabecera (7 idiomas + soporte `rtl` automático para árabe), compresión de logs, diario rápido y apoyo para QA en el navegador.

## Qué puedes hacer con esta IA

* **Chat directo con Gemini (BYOK):** envía prompts y recibe respuestas en el navegador sin pasar por un servidor intermedio.
* **Compresión de logs y errores:** pega trazas o fallos largos para resumir/comprimir contexto y reducir el gasto de tokens al iterar.
* **Diario técnico en 3 líneas:** anota decisiones rápidas (problema, cambio aplicado y cómo comprobarlo).
* **Apoyo de QA en navegador:** valida estados visibles (por ejemplo, indicadores verde/rojo) y cambios de interfaz.
* **Internacionalización en cabecera (`#tg-lang-select`):** cambia entre `ES`, `EN`, `FR`, `DE`, `JA`, `ZH` y `AR` (con `dir="rtl"` automático en árabe) fuera del modal.
* **Modal de ayuda (`#tg-modal`):** consulta rápida de instrucciones de API key y guía del panel.

## Cómo activarla

1. Abre el Studio en tu navegador (localmente o desde el despliegue público).
2. Entra en [Google AI Studio](https://aistudio.google.com/apikey), inicia sesión y crea una API key de Gemini.
3. Pega la clave en el campo de API key de la barra superior.
4. Elige si la quieres solo en memoria o marcada para recordar en el navegador (si el flujo de tu copia lo incluye).
5. Selecciona el idioma en el desplegable de la cabecera (`#tg-lang-select`); si no hay preferencia guardada, se detecta desde el navegador y se persiste en `localStorage` bajo `tokengate_lang_v1`.

## Requisitos

* **Navegador moderno** (por ejemplo, Brave, Chrome, Edge o Firefox) con JavaScript habilitado y soporte para `localStorage`.
* **API key válida de Gemini** (conexión directa desde el cliente a la API).
* **Para desarrollar o desplegar en GitHub:** Git y acceso a los repositorios (`22ssergio/tokengate` como principal y, si usas espejo público, `tokengate-ai/tokengate-ai.github.io`).

## Cómo está hecha

* **Zero-framework / HTML + CSS + JS puro:** pensada para cargarse sin pasos de build pesados ni dependencias externas obligatorias en la UI.
* **Arquitectura BYOK sin backend:** las peticiones salen desde el navegador hacia Gemini; la clave no pasa por un servidor propio.
* **I18N autocontenido:** diccionario de 7 idiomas (`es`, `en`, `fr`, `de`, `ja`, `zh`, `ar`), detección inicial con `navigator.languages` / `navigator.language`, persistencia en `localStorage` (`tokengate_lang_v1`) y ajuste de `document.documentElement.dir` (`rtl`/`ltr`).
* **Flujo de dos repositorios:** desarrollo en `web/index.html` dentro del repo principal y sincronización hacia `index.html` del espejo de GitHub Pages.

