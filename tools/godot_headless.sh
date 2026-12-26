#!/usr/bin/env bash
# godot_headless.sh — resolve the Godot binary the project declares (print its path).
# GODOT_BIN overrides; otherwise the Godots-managed binary matching the version
# declared in godot/project.godot (config/features) wins.
# No matching binary is a HARD FAIL: the gate must test the engine the project
# declares, never silently an older one (#32 — this resolver quietly served
# 4.7.2 while the project declared 4.8, so the smoke "passed" on the wrong engine).
set -euo pipefail

if [ -n "${GODOT_BIN:-}" ]; then
  echo "$GODOT_BIN"
  exit 0
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# the declared engine — the first X.Y feature token in project.godot
WANT="$(grep -oE '"[0-9]+\.[0-9]+"' "$ROOT/godot/project.godot" | head -1 | tr -d '"')"
if [ -z "$WANT" ]; then
  echo "cannot read the declared Godot version from godot/project.godot — set GODOT_BIN" >&2
  exit 1
fi

BASE="$HOME/.var/app/io.github.MakovWait.Godots/data/godot/app_userdata/Godots/versions"
# keep only binaries whose major.minor matches the declaration, newest patch wins
BIN="$(find "$BASE" -maxdepth 2 -type f -name 'Godot_v4*' -perm -u+x 2>/dev/null \
  | while read -r f; do
      v="$(printf '%s' "$f" | sed -nE 's/.*Godot_v([0-9]+\.[0-9]+).*/\1/p')"
      [ "$(printf '%s' "$v" | cut -d. -f1-2)" = "$WANT" ] && printf '%s\n' "$f"
    done | sort -V | tail -1 || true)"
if [ -z "$BIN" ]; then
  echo "no Godot $WANT binary under $BASE — the project declares $WANT" >&2
  echo "download the official $WANT build (see .github/workflows/ci.yml) or set GODOT_BIN" >&2
  exit 1
fi
echo "$BIN"
