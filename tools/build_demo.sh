#!/usr/bin/env bash
# build_demo.sh — build the sim bridge and refresh the editor's copy of it.
# The editor loads godot/bin/libchess_sim.so, which is a symlink into
# target/debug — after this (or any `cargo build`) the editor's F5 runs the
# fresh engine.  Then: open godot/ in Godot 4.7.2 (or run tools/demo.sh) and
# press F5.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p sim-gdext
mkdir -p godot/bin
ln -sfn ../../target/debug/libchess_sim.so godot/bin/libchess_sim.so
echo "demo ready — open godot/ in Godot 4.7.2 and press F5 (or: tools/demo.sh)"