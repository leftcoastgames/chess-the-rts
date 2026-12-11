#!/usr/bin/env bash
# demo.sh — build the sim bridge, then open the project in the Godot editor.
# In the editor: F5 (or the ▶ button) runs the battle demo.  Rust changes:
# re-run me (or `cargo build -p sim-gdext`) — the editor picks the library up
# through the godot/bin symlink.
set -euo pipefail
cd "$(dirname "$0")/.."
tools/build_demo.sh
BIN="$(tools/godot_headless.sh)"
exec "$BIN" --path godot -e