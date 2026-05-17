#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib.sh"

require_tool hyperfine
ensure_native
ensure_node_deps
bash "$ROOT/bench/setup-fixtures.sh"

echo "Benchmark: basic globbed copy with preserved relative paths."

hyperfine --warmup 3 --runs 10 \
  "cd '$FIXTURES' && rm -rf out-original && '$FIXTURES/node_modules/.bin/copyfiles' 'tree/**/*.txt' out-original" \
  "cd '$FIXTURES' && rm -rf out-native && '$NATIVE' 'tree/**/*.txt' out-native"
