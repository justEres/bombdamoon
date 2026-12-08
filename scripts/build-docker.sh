#!/usr/bin/env bash
# Fertige Windows-EXE + WASM in ein importierbares Synology-Image (Intel/AMD).
set -euo pipefail
project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
output_dir="$project_dir/dist/docker"
image="bombdamoon:web-amd64"
rust_image="${RUST_IMAGE:-rust:1-slim-bookworm}"
runtime_image="${RUNTIME_IMAGE:-debian:bookworm-slim}"
jobs="${BUILD_JOBS:-$(getconf _NPROCESSORS_ONLN)}"
skip_builds="${SKIP_BUILDS:-0}"
if [[ "${1:-}" == --help ]]; then
    printf 'Aufruf: %s\nStandard: Windows und WASM bauen, Docker-Image für linux/amd64 als tar.gz exportieren.\nSKIP_BUILDS=1 verwendet vorhandene dist/windows- und dist/web-Artefakte.\nAusgabe: dist/docker/; NAS-Port: 48763 -> Container-Port 8080.\n' "$0"
    exit 0
fi
[[ $# -eq 0 ]] || { echo 'Unbekannte Argumente. Siehe --help.' >&2; exit 1; }
[[ "$skip_builds" == 0 || "$skip_builds" == 1 ]] || { echo 'SKIP_BUILDS muss 0 oder 1 sein.' >&2; exit 1; }
docker info >/dev/null
mkdir -p "$output_dir"
if [[ "$skip_builds" == 0 ]]; then
    echo "Windows und WASM werden parallel gebaut. Logs: $output_dir/build-*.log"
    "$project_dir/scripts/build-windows.sh" > "$output_dir/build-windows.log" 2>&1 &
    windows_pid=$!
    "$project_dir/scripts/build-web.sh" > "$output_dir/build-web.log" 2>&1 &
    web_pid=$!
    status=0
    wait "$windows_pid" || status=1
    wait "$web_pid" || status=1
    [[ "$status" == 0 ]] || { tail -n 25 "$output_dir"/build-*.log >&2; exit 1; }
fi
[[ -s "$project_dir/dist/web/index.html" && -s "$project_dir/dist/windows/bombdamoon.exe" ]] || {
    echo 'Windows-/Web-Artefakte fehlen.' >&2; exit 1;
}
# Temporärer, isolierter Kontext: keine Rust-Caches oder Original-Assets ins Image.
context_dir="$(mktemp -d "$output_dir/.context-XXXXXX")"
trap 'rm -rf -- "$context_dir"' EXIT
cp "$project_dir/docker/Dockerfile" "$project_dir/docker/entrypoint.sh" "$context_dir/"
mkdir -p "$context_dir/server"
cp "$project_dir/server/Cargo.toml" "$project_dir/server/Cargo.lock" "$context_dir/server/"
cp -a "$project_dir/server/src" "$context_dir/server/"
cp -a "$project_dir/dist/web" "$context_dir/public"
# Auch bereits gebaute Browser-Dateien erhalten beim Verpacken einen Cache-Key.
python3 "$project_dir/scripts/version-leaderboard.py" "$context_dir/public"
mkdir -p "$context_dir/public/downloads"
cp "$project_dir/dist/windows/bombdamoon.exe" "$context_dir/public/downloads/"
python3 - "$context_dir/public" <<'PY'
import gzip, pathlib, sys
root = pathlib.Path(sys.argv[1])
index = root / 'index.html'
html = index.read_text()
link = '<p><a href="downloads/bombdamoon.exe" download style="color: #ffcc45">Für Windows herunterladen (.exe)</a></p>'
if '<noscript>' not in html:
    raise SystemExit('HTML-Einstieg geändert: Position des Windows-Downloads prüfen.')
index.write_text(html.replace('<noscript>', link + '\n    <noscript>', 1))
for path in root.rglob('*'):
    if path.suffix in {'.html', '.js', '.wasm', '.css', '.json', '.svg'}:
        data = path.read_bytes()
        packed = gzip.compress(data, compresslevel=9, mtime=0)
        if len(packed) < len(data):
            path.with_name(path.name + '.gz').write_bytes(packed)
            print(f'{path.name}: {len(data):,} -> {len(packed):,} Bytes (HTTP gzip)')
PY
# Hier wird nur das kleine Backend gebaut. Spiel-/WASM-Builds liegen fertig vor.
# Legacy-Builder funktioniert auch auf Rechnern ohne buildx-Plugin.
DOCKER_BUILDKIT=0 docker build --platform linux/amd64 \
    --build-arg "RUST_IMAGE=$rust_image" --build-arg "RUNTIME_IMAGE=$runtime_image" \
    --build-arg "BUILD_JOBS=$jobs" --tag "$image" "$context_dir"
archive="$output_dir/bombdamoon-web-amd64.tar.gz"
docker save "$image" | gzip -n -9 > "$archive.tmp"
mv "$archive.tmp" "$archive"
cp "$project_dir/docker/compose.yaml" "$output_dir/compose.yaml"
cp "$project_dir/docker/README.md" "$output_dir/README.md"
docker image inspect "$image" > "$output_dir/image-inspect.json"
(cd "$output_dir" && sha256sum bombdamoon-web-amd64.tar.gz > SHA256SUMS)
printf '\nImage fertig: %s\nImport-Archiv: %s\n' "$image" "$archive"
