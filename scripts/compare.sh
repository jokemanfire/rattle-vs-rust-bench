#!/usr/bin/env bash
# Build and run both implementations on the same host.
# Rust always runs. Rattle needs a compiled Rattle compiler (see README);
# point RATTLE at it and RATTLE_LIST at the list of --library-crates arguments.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$ROOT/results"

echo "== rust =="
(cd "$ROOT/rust" && cargo build --release >/dev/null && ./target/release/bench | tee "$ROOT/results/rust.txt")

if [[ -n "${RATTLE:-}" && -n "${RATTLE_LIBS:-}" && -n "${RATTLE_RTI_DIR:-}" ]]; then
  echo "== rattle =="
  "${RATTLE}" build --unproved --crate-name bench --output "$ROOT/results/rattle-bench" \
    ${RATTLE_LIBS} \
    "bench=$ROOT/rattle/src/main.rt,core,std"
  "$ROOT/results/rattle-bench" | tee "$ROOT/results/rattle.txt"
else
  echo "== rattle: skipped (set RATTLE, RATTLE_LIBS and RATTLE_RTI_DIR; see README) =="
fi
