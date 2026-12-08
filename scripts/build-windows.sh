#!/usr/bin/env bash
# Linux -> Windows x86_64. Standard: schneller Release-Code, danach UPX.
# Aufruf aus beliebigen Verzeichnissen; alle Assets werden eingebettet.
set -euo pipefail
project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
target="x86_64-pc-windows-msvc"
jobs="${BUILD_JOBS:-$(getconf _NPROCESSORS_ONLN)}"
pack_exe="${PACK_EXE:-1}"
upx_bin="${UPX_BIN:-upx}"
max_size="${MAX_EXE_BYTES:-20000000}"
output_dir="${WINDOWS_OUTPUT_DIR:-$project_dir/dist/windows}"
fail() { printf 'Fehler: %s\n' "$*" >&2; exit 1; }

if [[ "${1:-}" == "--help" ]]; then
    printf 'Aufruf: %s\n' "$0"
    printf 'Standard: alle CPU-Threads, Release + UPX, maximal 20 MB.\n'
    printf 'Optional: BUILD_JOBS=8 oder PACK_EXE=0 (ungepackter Testbuild).\n'
    printf 'Ausgabe: dist/windows/bombdamoon.exe, bombdamoon.zip, bombdamoon-unpacked.exe\n'
    exit 0
fi
[[ $# -eq 0 ]] || fail 'Unbekannte Argumente. Siehe --help.'
[[ "$jobs" =~ ^[1-9][0-9]*$ ]] || fail 'BUILD_JOBS muss eine positive Ganzzahl sein.'
[[ "$max_size" =~ ^[1-9][0-9]*$ ]] || fail 'MAX_EXE_BYTES muss eine positive Ganzzahl sein.'
[[ "$pack_exe" == 0 || "$pack_exe" == 1 ]] || fail 'PACK_EXE muss 0 oder 1 sein.'
if [[ "$pack_exe" == 1 ]]; then
    command -v "$upx_bin" >/dev/null || fail 'UPX fehlt. Unter Arch: sudo pacman -S upx'
fi
command -v cargo >/dev/null || fail 'Rust/Cargo fehlt: https://rustup.rs'
command -v rustup >/dev/null || fail 'rustup fehlt: https://rustup.rs'
command -v cargo-xwin >/dev/null || fail 'Bitte zuerst installieren: cargo install --locked cargo-xwin'
command -v clang-cl >/dev/null || fail 'LLVM/Clang fehlt (unter Arch: sudo pacman -S clang llvm lld).'
command -v "${WINDOWS_RESOURCE_COMPILER:-llvm-rc}" >/dev/null || fail 'Der Windows-Ressourcencompiler llvm-rc fehlt.'
command -v python3 >/dev/null || fail 'python3 wird zum Verpacken benötigt.'
cd -- "$project_dir"
if ! rustup target list --installed | grep -Fxq "$target"; then
    fail "Windows-Target fehlt. Einmal ausführen: rustup target add $target"
fi
printf 'Windows-Release wird gebaut (%s Jobs) ...\n' "$jobs"
cargo xwin build --release --locked --target "$target" --jobs "$jobs" --bin bombdamoon
build_dir="$(cargo metadata --locked --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')"
artifact="$build_dir/$target/release/bombdamoon.exe"
[[ -f "$artifact" ]] || fail "EXE fehlt: $artifact"

python3 - "$artifact" "$output_dir" "$pack_exe" "$upx_bin" "$max_size" <<'PACKAGE'
import pathlib, shutil, subprocess, sys, zipfile
source, output = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
packed, upx, limit = sys.argv[3] == '1', sys.argv[4], int(sys.argv[5])
output.mkdir(parents=True, exist_ok=True)
original = output / 'bombdamoon-unpacked.exe'
exe = output / 'bombdamoon.exe'
shutil.copy2(source, original)
if packed:
    # Die Originaldatei bleibt für Performancevergleiche und Fehlersuche erhalten.
    # Kein --force: UPX soll inkompatible Dateien regulär ablehnen.
    subprocess.run([upx, '--no-env', '--best', '--lzma', '--compress-icons=0', '--force-overwrite',
                    '-o', str(exe), str(original)], check=True)
    subprocess.run([upx, '--no-env', '-t', str(exe)], check=True)
else:
    shutil.copy2(original, exe)
archive_path = output / 'bombdamoon.zip'
with zipfile.ZipFile(archive_path, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    archive.write(exe, arcname=exe.name)
size = exe.stat().st_size
print(f'\nFertig: {exe.resolve()}')
print(f'EXE: {size / 1_000_000:.2f} MB | ungepackt: {original.stat().st_size / 1_000_000:.2f} MB')
print(f'ZIP: {archive_path.stat().st_size / 1_000_000:.2f} MB')
print('Alle Assets sind eingebettet.')
if packed:
    print(f'Reserve bis {limit / 1_000_000:.0f} MB: {(limit - size) / 1_000_000:.2f} MB')
    if size > limit:
        raise SystemExit('Größenbudget überschritten: Assets/Build prüfen, bevor die EXE verschickt wird.')
PACKAGE
