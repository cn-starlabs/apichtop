#!/usr/bin/env bash
# Builds the static site into ./dist
#
#   ./scripts/build.sh          # optimised build (what CI runs)
#   ./scripts/build.sh dev      # fast build for local iteration
set -euo pipefail
cd "$(dirname "$0")/.."

MODE="${1:-release}"

echo "▸ building site (wasm + css + tool pages)"
if [ "$MODE" = "dev" ]; then
  trunk build --locked
else
  trunk build --release --locked
fi

test -f dist/index.html
test -f dist/.nojekyll
test -n "$(find dist/tools -name index.html -print -quit)"

echo "▸ payload"
du -h dist/*.wasm dist/*.js dist/*.css 2>/dev/null | sed 's/^/   /' || true
echo "▸ done: $(find dist -name 'index.html' | wc -l) pages"
