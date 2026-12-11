#!/bin/sh
## bake_atlas.sh — re-bake assets/unit_atlas.png (the unit sprite map) after a
## roster/glyph change.  Runs WINDOWED on purpose: the glyph rasterization
## needs a real RenderingServer (--headless has a dummy one).
set -e
cd "$(dirname "$0")/.."
BIN=$(tools/godot_headless.sh)
"$BIN" --path godot --script res://tests/bake_atlas.gd