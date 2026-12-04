#!/usr/bin/env bash
# Master-Dateien bleiben außerhalb von assets/, damit sie nicht mitgebündelt werden.
# Musik: 16 Takte bei 90 BPM, Nachklang über die Loop-Grenze wickeln. Master bleibt erhalten.
# Vorbis q4 (Stereo), Effekte q3. Keine Normalisierung und kein künstlicher Fade.
set -euo pipefail
project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
source_dir="$project_dir/source-assets/audio"
output_dir="$project_dir/assets/sounds"
command -v ffmpeg >/dev/null || { echo 'FFmpeg fehlt.' >&2; exit 1; }
command -v python3 >/dev/null || { echo 'Python 3 fehlt.' >&2; exit 1; }
music_bpm="${MUSIC_BPM:-90}"
music_bars="${MUSIC_BARS:-16}"
loop_samples="$(python3 - "$music_bpm" "$music_bars" <<'PY'
import sys
bpm, bars = map(float, sys.argv[1:])
if bpm <= 0 or bars <= 0:
    raise SystemExit('MUSIC_BPM und MUSIC_BARS müssen positiv sein.')
print(round(44100 * 60 * 4 * bars / bpm))
PY
)"
mkdir -p "$output_dir"
shopt -s nullglob
sources=("$source_dir"/*.wav "$source_dir"/*.mp3)
(( ${#sources[@]} > 0 )) || { echo "Keine Audio-Master in $source_dir" >&2; exit 1; }
for source in "${sources[@]}"; do
    name="$(basename -- "${source%.*}")"
    quality=3
    [[ "$name" != Bombdamoon ]] || quality=4
    # Außerhalb von assets/ vorbereiten: Watch-Builds sehen keine halben Dateien.
    temporary="$(mktemp "$source_dir/.audio-XXXXXX.ogg")"
    trap 'rm -f -- "$temporary"' EXIT
    if [[ "$name" == Bombdamoon ]]; then
        # Erst auf 44,1 kHz bringen, dann samplegenau schneiden. Der exportierte
        # Nachklang liegt über dem Anfang, statt als Pause hinter dem Taktende.
        ffmpeg -hide_banner -loglevel error -nostdin -y -i "$source" \
            -filter_complex "[0:a]aresample=44100,asplit=2[body_source][tail_source];[body_source]atrim=end_sample=$loop_samples,asetpts=PTS-STARTPTS[body];[tail_source]atrim=start_sample=$loop_samples,asetpts=PTS-STARTPTS[tail];[body][tail]amix=inputs=2:duration=first:normalize=0:dropout_transition=0[out]" \
            -map '[out]' -map_metadata -1 -c:a libvorbis -q:a "$quality" "$temporary"
    else
        ffmpeg -hide_banner -loglevel error -nostdin -y -i "$source" -map 0:a:0 \
            -map_metadata -1 -c:a libvorbis -q:a "$quality" "$temporary"
    fi
    chmod 644 "$temporary"
    mv -- "$temporary" "$output_dir/$name.ogg"
    trap - EXIT
    printf '%s -> %s.ogg\n' "$(basename -- "$source")" "$name"
done
