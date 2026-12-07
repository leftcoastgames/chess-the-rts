#!/usr/bin/env bash
# godot_headless.sh — resolve the Godots-managed Godot binary (print its path).
# GODOT_BIN overrides; otherwise the newest Godot_v4* in the Godots versions
# directory wins.
set -euo pipefail

if [ -n "${GODOT_BIN:-}" ]; then
  echo "$GODOT_BIN"
  exit 0
fi

BASE="$HOME/.var/app/io.github.MakovWait.Godots/data/godot/app_userdata/Godots/versions"
BIN="$(find "$BASE" -maxdepth 2 -type f -name 'Godot_v4*' -perm -u+x 2>/dev/null | sort -V | tail -1)"
if [ -z "$BIN" ]; then
  echo "no Godot binary found under $BASE — set GODOT_BIN" >&2
  exit 1
fi
echo "$BIN"
