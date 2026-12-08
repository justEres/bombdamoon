#!/bin/sh
# Ein Bind-Mount verdeckt die im Image gesetzten Besitzer. Nur das eigene
# DB-Unterverzeichnis vorbereiten; niemals den NAS-Ordner rekursiv umschreiben.
set -eu
fail() { printf 'Bomb da moon: %s\n' "$*" >&2; exit 1; }
app_uid="${PUID:-10001}"
app_gid="${PGID:-10001}"
case "$app_uid" in ''|*[!0-9]*) fail 'PUID muss eine numerische Benutzer-ID sein.';; esac
case "$app_gid" in ''|*[!0-9]*) fail 'PGID muss eine numerische Gruppen-ID sein.';; esac
export DATABASE_PATH="${DATABASE_PATH:-/data/leaderboard/leaderboard.sqlite3}"
# Auch ältere Compose-Dateien mit dem bisherigen Standardpfad funktionieren.
# Vorhandene Dateien bleiben beim einmaligen Kopieren als Sicherung erhalten.
legacy_path="/data/leaderboard.sqlite3"
if [ "$DATABASE_PATH" = "$legacy_path" ]; then
    export DATABASE_PATH="/data/leaderboard/leaderboard.sqlite3"
fi
db_dir="$(dirname -- "$DATABASE_PATH")"
[ "$db_dir" != /data ] || fail 'Bitte ein eigenes Unterverzeichnis für DATABASE_PATH verwenden.'
mkdir -p -- "$db_dir" || fail "Kann $db_dir nicht anlegen. /data muss schreibbar eingebunden sein."
if [ "$DATABASE_PATH" = /data/leaderboard/leaderboard.sqlite3 ] && [ ! -e "$DATABASE_PATH" ] && [ -f "$legacy_path" ]; then
    for suffix in '' -wal -shm; do
        if [ -f "$legacy_path$suffix" ]; then
            cp -- "$legacy_path$suffix" "$DATABASE_PATH$suffix" || fail 'Bestehende Datenbank konnte nicht übernommen werden.'
        fi
    done
    printf 'Bomb da moon: bestehende Datenbank nach %s übernommen; Original bleibt erhalten.\n' "$DATABASE_PATH"
fi
if [ "$(id -u)" = 0 ]; then
    chown -- "$app_uid:$app_gid" "$db_dir" || fail "Besitzer von $db_dir kann nicht gesetzt werden. NAS-ACL oder PUID/PGID prüfen."
    chmod u+rwx -- "$db_dir" || fail "Schreibrechte für $db_dir können nicht gesetzt werden."
    for suffix in '' -wal -shm; do
        if [ -e "$DATABASE_PATH$suffix" ]; then
            chown -- "$app_uid:$app_gid" "$DATABASE_PATH$suffix" || fail 'Besitzer der Datenbankdatei kann nicht gesetzt werden.'
            chmod u+rw -- "$DATABASE_PATH$suffix" || fail 'Datenbankdatei ist nicht schreibbar.'
        fi
    done
    # Nur die kurze Vorbereitung ist root; Server und SQLite laufen danach
    # wieder ohne root-Rechte. setpriv gehört bereits zum Debian-Runtime-Image.
    exec setpriv --reuid="$app_uid" --regid="$app_gid" --clear-groups -- /app/bombdamoon-server "$@"
fi
[ -w "$db_dir" ] || fail "Kein Schreibzugriff auf $db_dir. Container ohne feste user:-Vorgabe starten oder NAS-ACL anpassen."
exec /app/bombdamoon-server "$@"
