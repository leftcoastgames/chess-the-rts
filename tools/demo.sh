#!/usr/bin/env bash
# demo.sh — build the sim bridge, then open the project in the Godot editor.
# In the editor: F5 (or the ▶ button) runs the battle demo.  Rust changes:
# re-run me (or `tools/build_demo.sh`) — the editor picks the library up
# through the godot/bin symlink.  Defaults to the RELEASE .so (the fast sim:
# heavy jams like FRIEND-LINE L3 need it — the debug build dives ~10-20×).
#   tools/demo.sh --debug         → the fast-compiling debug .so instead
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "${1:-}" = "--debug" ]; then
  tools/build_demo.sh --debug
else
  tools/build_demo.sh
fi
BIN="$(tools/godot_headless.sh)"
exec "$BIN" --path godot -e