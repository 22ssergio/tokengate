tokengate

Repository combining a Rust workspace for streaming log compression and policy-based LLM routing (crates/) with a standalone browser UI (tokengate Studio in web/index.html) mirrored to GitHub Pages.

What Is Actually Here

Rust workspace (Cargo.toml, crates/):

tokengate-compressor: streaming log filtering and deduplication (BufRead) while keeping critical lines (ERROR, PANIC, FATAL, Exception).

tokengate-router: cheap/strong model selection with fallback based on token budget and complexity heuristics.

tokengate-cli: CLI entry point reading files or stdin with JSON output.

Benchmarks & notes: BENCHMARKS.md (initial --release run on fixtures/bench_20k.log), DECISIONS.md, and ESTADO.md (handoff log).

CI (.github/workflows/): automated cargo test, fmt, and clippy checks.

Browser UI (web/index.html): zero-framework BYOK interface for Gemini (localStorage persistence, streaming responses, 3-line engineering journal, client-side log compression/translator, browser QA checks, help modal #tg-modal, and 7-language I18N with rtl support for Arabic).

Rust CLI — Quick Start

cargo test --workspace --lib
cargo run -p tokengate-cli -- --input fixtures/sample_error.log --max-tokens 1000

Note: token savings reported in the CLI/benchmarks are a heuristic estimate (chars / 4), not an exact tokenizer count. See BENCHMARKS.md for the initial fixtures/bench_20k.log measurement.

tokengate Studio (Web BYOK)

Open web/index.html locally or via the public GitHub Pages mirror (tokengate-ai/tokengate-ai.github.io).

Get a Gemini API key from Google AI Studio and paste it in the header (kept in memory or browser storage if enabled; no backend proxy).

Switch language from the header selector (es, en, fr, de, ja, zh, ar, persisted in tokengate_lang_v1 with automatic dir="rtl" for Arabic).

Use Notas, compresor y pruebas for the 3-line journal (Markdown export), log compression, and QA checks.

Repository Workflow

Primary repo: 22ssergio/tokengate (web/index.html is the source of truth for the web UI).

Public mirror: tokengate-ai/tokengate-ai.github.io (index.html synced from web/index.html).

Current Status & Caveats

CLI / Rust core: workspace tests and initial benchmarks exist; provider flags in older notes may not match the Gemini-focused web UI.

Web UI: Gemini is active; non-Gemini/media options in the selector are marked as upcoming/disabled. Storing API keys in localStorage is convenient for BYOK, not hardened secret storage.
