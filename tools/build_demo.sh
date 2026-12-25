#!/usr/bin/env bash
# build_demo.sh — build the sim bridge and refresh the editor's copy of it.
# The editor loads godot/bin/libchess_sim.so, a symlink into
# target/release by default (the D21-era ruling: heavy jams need the fast
# .so — the debug build dives at FRIEND-LINE-scale jams) — pass --debug for
# the fast-compiling debug .so while iterating on Rust.
#   tools/build_demo.sh           → release (the playable default)
#   tools/build_demo.sh --debug   → debug (fast compile, slow sim)
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "${1:-}" = "--debug" ]; then
  mkdir -p godot/bin
  cargo build -p sim-gdext
  ln -sfn ../../target/debug/libchess_sim.so godot/bin/libchess_sim.so
else
  mkdir -p godot/bin
  cargo build --release -p sim-gdext
  ln -sfn ../../target/release/libchess_sim.so godot/bin/libchess_sim.so
fi
echo "demo ready (${1:-release}) — open godot/ in the editor (tools/demo.sh) and press F5"