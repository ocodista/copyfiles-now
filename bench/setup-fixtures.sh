#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FIXTURES="$ROOT/bench/fixtures"
TREE="$FIXTURES/tree"
mkdir -p "$TREE"
for dir in $(seq 1 100); do
  mkdir -p "$TREE/pkg-$dir/assets" "$TREE/pkg-$dir/src"
  for file in $(seq 1 50); do
    printf 'asset %s
' "$file" > "$TREE/pkg-$dir/assets/file-$file.txt"
    printf 'source %s
' "$file" > "$TREE/pkg-$dir/src/file-$file.ts"
  done
done
