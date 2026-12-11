#!/usr/bin/env bash
# demo.sh — build the sim bridge, then open the project in the Godot editor.
# In the editor: F5 (or the ▶ button) runs the battle demo.  Rust changes:
# re-run me (or `cargo build -p sim-gdext`) — the editor picks the library up
# through the godot/bin symlink.  `--release` builds the fast .so (~10× the
# debug build) for the heavy courses (L3+).
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "${1:-}" = "--release" ]; then
  cargo build --release -p sim-gdext
  ln -sf ../../target/release/libchess_sim.so godot/bin/libchess_sim.so
else
  tools/build_demo.sh
fi
BIN="$(tools/godot_headless.sh)"
exec "$BIN" --path godot -e