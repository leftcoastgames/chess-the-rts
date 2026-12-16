## order_labels.gd
## Produces: the marching-orders explainer (D34) — each live cohort's current drill command lines (QUICK TIME, MARCH / COLUMN RIGHT, MARCH / DRESS RIGHT …) drawn as text aligned along the block's TOP EDGE as the player sees it: the edge whose screen projection runs highest is picked, so the lines tilt with that edge and never read steeper than 45 degrees (past that the orbiting camera makes an adjacent edge the top edge and the text re-anchors to it); the text is the cohort's colour, dark-outlined like the strength labels, and a composed movement (a column turn WHILE compressing) shows two lines, one on top of the other.
## Consumes: SimHost (formation_orders + the geometry reads), Palette, the scene's camera and ground height (through the parent battle_3d).
extends Node3D

const FONT_SIZE := 60 ## the text size (world height ≈ font_size × pixel_size)
const PIXEL_SIZE := 0.28
const OUTLINE := 14
const LIFT := 26.0     ## ground clearance of the text plane (sim px)
const OUTSET := 14.0   ## px off the edge, outward along its normal
const LINE_GAP := 26.0 ## world px between stacked command lines
const MAX_TILT := 0.785398 ## 45 degrees — the tilt law

var _labels := {} ## fi -> Array[Label3D] (a fixed pool of two per cohort)

## Per-frame: the content changes only on ticks but the pose follows the
## camera every frame — the whole update is a handful of labels, so it runs
## on the render frame like the strength labels do.
func update(sim: SimHost) -> void:
	var cam: Camera3D = get_viewport().get_camera_3d()
	if cam == null:
		_hide_all()
		return
	var cam_basis: Basis = cam.global_transform.basis
	for fi in sim.formation_count():
		var labels: Array = _labels_for(fi)
		if not sim.formation_alive(fi):
			for l in labels:
				l.visible = false
			continue
		var lines: PackedStringArray = sim.formation_orders(fi)
		if lines.is_empty():
			for l in labels:
				l.visible = false
			continue
		var pose := _edge_pose(sim, cam, cam_basis, fi)
		if pose.is_empty():
			for l in labels:
				l.visible = false
			continue
		var col: Color = Palette.cohort_color(sim.formation_army(fi), sim.formation_color_id(fi))
		var g: Node = get_parent()
		var n: int = mini(lines.size(), labels.size())
		for k in n:
			var l: Label3D = labels[k]
			l.visible = true
			var text: String = lines[k]
			if l.text != text:
				l.text = text
			l.modulate = col
			## the stack runs up-screen: line k sits k gaps along the camera's up
			var off: Vector3 = cam_basis.y.normalized() * (LINE_GAP * float(k))
			l.global_transform = Transform3D(pose.basis, pose.pos + off)

## The label pool for one cohort — two lines, created lazily.
func _labels_for(fi: int) -> Array:
	if not _labels.has(fi):
		var arr: Array = []
		for k in 2:
			var l := Label3D.new()
			l.billboard = 0 ## the pose lays the text plane on the camera — no engine billboard
			l.font_size = FONT_SIZE
			l.pixel_size = PIXEL_SIZE
			l.outline_size = OUTLINE
			l.outline_modulate = Color(0.0, 0.0, 0.0, 0.9)
			l.no_depth_test = true ## the commands read over the block, not through it
			add_child(l)
			arr.append(l)
		_labels[fi] = arr
	return _labels[fi]

## The block's four footprint edges and the screen-pose of the top one: the
## edge whose projected midpoint runs highest wins, with its projected
## direction (flipped for reading, clamped to the 45-degree law).
func _edge_pose(sim: SimHost, cam: Camera3D, cam_basis: Basis, fi: int) -> Dictionary:
	var a: Vector2 = sim.formation_anchor(fi)
	var lf: float = sim.formation_lat_facing(fi)
	var files := maxi(sim.formation_files(fi), 1)
	var sp: float = sim.formation_spacing(fi)
	var men := maxi(sim.formation_men(fi), 1)
	var ranks := ceili(float(men) / float(files))
	var hw: float = float(files) * sp * 0.5
	var hd: float = float(ranks) * sp * 1.5 * 0.5
	var f := Vector2(cos(lf), sin(lf))
	var r := Vector2(-f.y, f.x)
	var g: Node = get_parent()
	var mid_out := [f * hd, -f * hd, -r * hw, r * hw]
	var dirs := [r, r, f, f]
	var normals := [f, -f, -r, r]
	var best := -1
	var best_y := INF
	var best_ang := 0.0
	var best_pos := Vector3.ZERO
	for k in 4:
		var mid: Vector2 = a + mid_out[k]
		var h: float = g._height_at(mid.x, mid.y)
		var s0: Vector2 = cam.unproject_position(Vector3(mid.x - dirs[k].x * hw * 0.5, h + LIFT, mid.y - dirs[k].y * hw * 0.5))
		var s1: Vector2 = cam.unproject_position(Vector3(mid.x + dirs[k].x * hw * 0.5, h + LIFT, mid.y + dirs[k].y * hw * 0.5))
		var smid: Vector2 = (s0 + s1) * 0.5
		if smid.y < best_y:
			best_y = smid.y
			best = k
			var d := s1 - s0
			best_ang = atan2(d.y, d.x)
			best_pos = Vector3(mid.x, h + LIFT, mid.y)
	if best < 0:
		return {}
	## readable left-to-right, then the 45-degree law (the edge pick keeps the
	## clamp a no-op by construction — it is the hard guarantee)
	if absf(best_ang) > PI * 0.5:
		best_ang += PI if best_ang < 0.0 else -PI
	best_ang = clampf(best_ang, -MAX_TILT, MAX_TILT)
	var nrm: Vector2 = normals[best]
	var hx: float = g._height_at(best_pos.x + nrm.x * OUTSET, best_pos.z + nrm.y * OUTSET)
	var pos := Vector3(best_pos.x + nrm.x * OUTSET, maxf(best_pos.y, hx + LIFT), best_pos.z + nrm.y * OUTSET)
	var right: Vector3 = cam_basis.x
	var up: Vector3 = cam_basis.y
	var back: Vector3 = cam_basis.z
	var ct := cos(best_ang)
	var st := sin(best_ang)
	var x_axis := right * ct - up * st
	var y_axis := right * st + up * ct
	return {"basis": Basis(x_axis, y_axis, back), "pos": pos}

## Clears the pool — a course change reshuffles the roster and formation
## indices, and labels past the new count would keep their stale text on
## screen (the ghost cohorts of the tester's course swaps).
func reset() -> void:
	for fi in _labels:
		for l in _labels[fi]:
			l.queue_free()
	_labels.clear()

## Hides every label (no camera, or the scene is not ready to draw them).
func _hide_all() -> void:
	for fi in _labels:
		for l in _labels[fi]:
			l.visible = false
