#!/bin/sh
# Seconde fenêtre Pont, sur un autre port et un autre dossier de données.
set -eu
cd "$(dirname "$0")/../apps/desktop-mobile"
export PONT_ALIAS="${PONT_ALIAS:-Pixel de Régis}"
export PONT_DATA_DIR="${PONT_DATA_DIR:-/tmp/pont-pixel}"
export PONT_DOWNLOAD_DIR="${PONT_DOWNLOAD_DIR:-/tmp/pont-pixel/recus}"
export PONT_HTTPS_PORT="${PONT_HTTPS_PORT:-53318}"
exec pnpm tauri dev --config src-tauri/tauri.dev-b.json
