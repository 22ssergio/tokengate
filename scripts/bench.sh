#!/usr/bin/env bash
set -euo pipefail

LOG_FILE="fixtures/bench_20k.log"

# Genera un log sintético de 20.000 líneas con ráfagas repetidas y errores críticos
python3 - <<'PY'
from pathlib import Path
p = Path("fixtures/bench_20k.log")
lines = []
for i in range(400):
    lines.extend(["INFO heartbeat ok"] * 45)
    lines.append("WARN slow query 140ms")
    lines.append("INFO worker tick")
    if i % 50 == 0:
        lines.append(f"ERROR connection refused on db:5432 (batch {i})")
    lines.append("INFO worker tick")
p.write_text("\n".join(lines[:20000]) + "\n", encoding="utf-8")
print(f"Generado {p} ({p.stat().st_size} bytes)")
PY

echo "--- Compilando en release ---"
cargo build --release -p tokengate-cli

echo "--- Baseline (tamaño y tokens estimados aprox) ---"
BYTES=$(wc -c < "$LOG_FILE")
LINES=$(wc -l < "$LOG_FILE")
echo "raw_lines=$LINES raw_bytes=$BYTES est_tokens=$((BYTES / 4))"

echo "--- tokengate-cli (latencia y RSS pico) ---"
if command -v /usr/bin/time >/dev/null 2>&1; then
  /usr/bin/time -f "elapsed=%es max_rss_kb=%M" ./target/release/tokengate-cli --input "$LOG_FILE"
else
  time ./target/release/tokengate-cli --input "$LOG_FILE"
fi
