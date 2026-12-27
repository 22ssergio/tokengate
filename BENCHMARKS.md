# Benchmarks iniciales — tokengate

- **Entorno:** WSL2 / Ubuntu, compilación `--release` (`tokengate-cli`)
- **Dataset:** `fixtures/bench_20k.log` (19.208 líneas, 346.781 bytes, ~86.695 tokens estimados)
- **Salida comprimida:** 1.216 líneas (~79.776 tokens estimados ahorrados)
- **Decisión del router:** `strong-main` (fallback: `fast-small`, motivo: `high complexity or token budget exceeded`)
- **Latencia:** `0.00s` (sub-10 ms en la medición de `time`)
- **RSS pico:** `2532 KB` (~2,47 MB)
