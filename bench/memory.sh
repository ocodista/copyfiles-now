#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib.sh"

ensure_native
ensure_node_deps
bash "$ROOT/bench/setup-fixtures.sh"

echo "Startup memory"
measure_memory "original: copyfiles --version" "'$FIXTURES/node_modules/.bin/copyfiles' --version"
measure_memory "native: $PROJECT --version" "'$NATIVE' --version"

echo "Copy memory"
measure_memory "original: copyfiles 5,000 files" "cd '$FIXTURES' && rm -rf out-original && '$FIXTURES/node_modules/.bin/copyfiles' 'tree/**/*.txt' out-original"
measure_memory "native: $PROJECT 5,000 files" "cd '$FIXTURES' && rm -rf out-native && '$NATIVE' 'tree/**/*.txt' out-native"
