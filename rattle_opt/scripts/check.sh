#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RATTLE_OPT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$RATTLE_OPT_DIR/.." && pwd)"
DISK_CACHE="${RATTLE_BAZEL_DISK_CACHE:-$HOME/.cache/rattle-bazel-disk-cache}"

echo "=== 1. Axiom / unproved / proved=False gate ==="
if grep -rnE '\baxiom\b|\bunproved\b|proved\s*=\s*False' \
    "$RATTLE_OPT_DIR/base" "$RATTLE_OPT_DIR/opt" "$RATTLE_OPT_DIR/src" "$RATTLE_OPT_DIR/proofs"; then
  echo "FAIL: forbidden proof bypass found" >&2
  exit 1
fi
echo "OK: 0 axioms, 0 unproved, 0 proved=False"

echo "=== 2. Bazel Rattle proofs & bridge build ==="
(
  cd "$RATTLE_OPT_DIR"
  bazel test --disk_cache="$DISK_CACHE" --local_resources=cpu=4 --nocache_test_results //...
  bazel build --disk_cache="$DISK_CACHE" --local_resources=cpu=4 //:vim9jit_bridge //:libvim9jit_rattle.so
  mkdir -p build
  cp -f bazel-bin/libvim9jit_rattle.so build/libvim9jit_rattle.so
)

echo "=== 3. Bridge symbol & codegen audit ==="
for sym in \
    vim9jit_rattle_make_span_base \
    vim9jit_rattle_make_span_opt \
    vim9jit_rattle_classify_keyword_base \
    vim9jit_rattle_classify_keyword_opt \
    vim9jit_rattle_line_flags_base \
    vim9jit_rattle_line_flags_opt \
    vim9jit_rattle_peek_info_base \
    vim9jit_rattle_peek_info_opt; do
  nm -D "$RATTLE_OPT_DIR/build/libvim9jit_rattle.so" | grep -q " T $sym$" || {
    echo "FAIL: missing exported symbol $sym" >&2
    exit 1
  }
done
echo "OK: all 8 bridge symbols exported"

echo "=== 4. Direct Rust FFI parity & benchmark harness ==="
(
  cp -f "$REPO_ROOT/Cargo.lock" "$RATTLE_OPT_DIR/rust_harness/Cargo.lock"
  cd "$RATTLE_OPT_DIR/rust_harness"
  cargo build --release --quiet
  flock /tmp/rattlecage-bench-cpu0.lock taskset -c 0 ./target/release/vim9jit-rattle-harness
)

echo "=== 5. Workspace format, clippy, and test suite ==="
(
  cd "$REPO_ROOT"
  cargo fmt --check
  cargo clippy --workspace -- -Dwarnings
  cargo test --workspace --quiet
)

echo "=== ALL RATTLECAGE CHECKS PASSED ==="
