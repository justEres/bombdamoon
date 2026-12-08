#!/usr/bin/env bash
# Statischer Browser-Build; kein Backend und kein externer Asset-Ordner nötig.
set -euo pipefail
project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$project_dir"
if ! command -v trunk >/dev/null 2>&1; then
    echo 'Trunk fehlt. Installieren mit: cargo install --locked trunk' >&2
    exit 1
fi
if ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
    echo 'WASM-Target fehlt. Installieren mit: rustup target add wasm32-unknown-unknown' >&2
    exit 1
fi
export CARGO_BUILD_JOBS="${BUILD_JOBS:-$(getconf _NPROCESSORS_ONLN)}"
# Trunk 0.21 interpretiert NO_COLOR=1 fälschlich als ungültigen booleschen Wert.
env -u NO_COLOR trunk --color never build --release --cargo-profile web --dist "$project_dir/dist/web" --public-url ./ web/index.html
python3 "$project_dir/scripts/version-leaderboard.py" "$project_dir/dist/web"
echo 'Browser-Build: dist/web/'
echo 'Lokal starten: python3 -m http.server 8080 --directory dist/web'
