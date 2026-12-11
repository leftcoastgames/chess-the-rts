## battle.gd
## Produces: the 2D course viewer — musters the demo course, steps the sim at
## a fixed 30 Hz, paints the terrain and one square per member from the sim
## snapshot.
## Consumes: the chess_sim GDExtension (SimHost), _process delta.
extends Node2D

const STEP := 1.0 / 30.0

## 04_world.js TILE_COLOR — the prototype's terrain palette (2D, for now)
const TILE_COLORS := {
	0: Color(0.47, 0.43, 0.29),
	1: Color(0.34, 0.50, 0.27),
	2: Color(0.62, 0.51, 0.31),
	3: Color(0.55, 0.55, 0.53),
	4: Color(0.27, 0.39, 0.47),
}
const ARMY_COLORS := [Color(0.886, 0.231, 0.231), Color(0.302, 0.471, 0.910)]
const TILE_PX := 32.0

var sim: SimHost
var acc := 0.0

func _ready() -> void:
	## boot the demo course under the prototype's seed
	sim = SimHost.new()
	add_child(sim)
	sim.reset(20261205)

func _process(delta: float) -> void:
	## fixed-timestep stepping — the sim never sees a variable dt
	acc += delta
	while acc >= STEP:
		sim.step()
		acc -= STEP
	queue_redraw()

func _draw() -> void:
	## the view reads the snapshot and never writes the sim
	if sim == null:
		return
	var cols := sim.field_cols()
	var rows := sim.field_rows()
	var tiles := sim.field_tiles()
	for r in rows:
		for c in cols:
			var t: int = tiles[r * cols + c]
			draw_rect(Rect2(c * TILE_PX, r * TILE_PX, TILE_PX, TILE_PX), TILE_COLORS.get(t, TILE_COLORS[0]))
	var pts := sim.member_positions()
	var armies := sim.member_armies()
	for i in pts.size():
		var army: int = armies[i]
		var color: Color = ARMY_COLORS[army] if army >= 0 and army < ARMY_COLORS.size() else ARMY_COLORS[0]
		draw_rect(Rect2(pts[i].x - 3.0, pts[i].y - 3.0, 6.0, 6.0), color)
