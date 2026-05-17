#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib.sh"

ensure_native
ensure_node_deps
bash "$ROOT/bench/setup-fixtures.sh"

measure_memory "original: copyfiles" "'$FIXTURES/node_modules/.bin/copyfiles' --version"
measure_memory "native: $PROJECT" "'$NATIVE' --version"
