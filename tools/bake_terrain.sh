#!/bin/sh
## bake_terrain.sh — re-bake the editor's default-course terrain meshes
## (assets/terrain_default.res) after any terrain-math change. The scene
## shows the baked mesh; the game rebuilds live meshes at runtime either way.
set -e
cd "$(dirname "$0")/.."
BIN=$(tools/godot_headless.sh)
"$BIN" --headless --path godot --script res://tests/bake_terrain.gd