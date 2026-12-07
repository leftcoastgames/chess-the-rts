## battle.gd
## Produces: the founding slice — musters the demo, steps the sim at a fixed
## 30 Hz, and draws one square per member straight from the sim snapshot.
## Consumes: the chess_sim GDExtension (SimHost), _process delta.
extends Node2D

const STEP := 1.0 / 30.0

var sim: SimHost
var acc := 0.0

func _ready() -> void:
	## boot the sim under the prototype's level-I seed and pose the camera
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
	## red then blue — the view reads the snapshot and never writes the sim
	if sim == null:
		return
	var pts := sim.member_positions()
	var half := pts.size() / 2
	for i in pts.size():
		var color := Color(0.886, 0.231, 0.231) if i < half else Color(0.302, 0.471, 0.910)
		draw_rect(Rect2(pts[i].x - 3.0, pts[i].y - 3.0, 6.0, 6.0), color)
