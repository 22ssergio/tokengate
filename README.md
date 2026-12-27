# tokengate

Workspace en Rust para optimizar pipelines de IA mediante compresión de logs en streaming (`BufRead`) y enrutamiento de modelos basado en políticas.

## Estructura del workspace
- `crates/compressor`: filtrado y deduplicación en streaming preservando líneas críticas (`ERROR`, `PANIC`, `FATAL`, `Exception`).
- `crates/router`: selección de modelo barato/fuerte con fallback según presupuesto de tokens y complejidad.
- `crates/cli`: orquestación por archivo o `stdin` con salida JSON y flags configurables.

## Uso rápido
cargo test --workspace --lib
cargo run -p tokengate-cli -- --input fixtures/sample_error.log --cheap-model gpt-4o-mini --strong-model gpt-4o --max-tokens 1000

> Nota: el ahorro de tokens reportado es una estimación heurística (`chars / 4`), no un conteo exacto de tokenizador.

## Benchmarks
Ver BENCHMARKS.md (medición inicial en `--release` sobre `fixtures/bench_20k.log`).
