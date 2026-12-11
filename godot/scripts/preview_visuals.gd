## preview_visuals.gd
## Produces: the move-preview overlay (02d-tweaks-3) — for every ordered
## cohort, its route polyline, the lattice pips at the destination and the curved facing arrowhead; while Space is held, the selected cohorts' route-honest HYPOTHETICAL preview to the mouse point at half opacity. Consumes: battle_3d.gd (the g handle: sim, _height_at), palette.gd, input_controller.gd (space_held / preview_point / selected).
extends MeshInstance3D

const ARROW_W := 2.5
const HEAD_LEN := 26.0
const HEAD_W := 14.0
const PIP := 3.0
const LINE_H := 1.2

@onready var g: Node = get_parent()

## Creates the ImmediateMesh the overlay draws into.
func _ready() -> void:
	mesh = ImmediateMesh.new()

## Rebuilds the overlay: order routes, pips, arrowheads; the Space hypothetical at half opacity.
func _process(_delta: float) -> void:
	var input: Node = g.input
	var mm: ImmediateMesh = mesh
	## the overlay exists ONLY while Space is held (02d-tweaks-3) — release
	## clears it completely
	if not input.space_held:
		mm.clear_surfaces()
		return
	var sim: SimHost = g.sim
	mm.clear_surfaces()
	var drew := false
	mm.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	## existing orders: route → pips → the end-of-move facing arrowhead
	for fi in sim.formation_count():
		if not sim.formation_alive(fi) or not sim.formation_has_dest(fi):
			continue
		var col: Color = Palette.cohort_color(sim.formation_army(fi), sim.formation_color_id(fi))
		col.a = 0.8
		var a: Vector2 = sim.formation_anchor(fi)
		var d: Vector2 = sim.formation_dest(fi)
		var route := sim.formation_route(fi)
		var arr_facing := _arrival_facing(sim, fi, d)
		_draw_path(sim, a, d, route, col, mm)
		_draw_pips(sim, fi, d, arr_facing, col, mm)
		_draw_arrowhead(mm, Vector3(d.x, _hy(d.x, d.y) + 4.0, d.y), arr_facing, col)
		drew = true
	## the Space preview: the selected cohorts' hypothetical at half opacity
	if input.space_held and input.preview_point != Vector2.INF:
		for fi in input.selected:
			if not sim.formation_alive(fi):
				continue
			var col: Color = Palette.cohort_color(sim.formation_army(fi), sim.formation_color_id(fi))
			col.a *= 0.5
			_draw_hypothetical(sim, fi, input.preview_point, col, mm)
			drew = true
	if drew:
		mm.surface_end()
	else:
		mm.clear_surfaces()

## the facing a plain move order would end with: the march direction
func _march_facing(a: Vector2, d: Vector2) -> float:
	var delta := d - a
	return atan2(delta.y, delta.x) if delta.length() > 1.0 else 0.0

## the arrival facing: the order's dest-facing when set, else the march's
func _arrival_facing(sim: SimHost, fi: int, d: Vector2) -> float:
	var df: float = sim.formation_dest_facing(fi)
	if not is_nan(df):
		return df
	var a: Vector2 = sim.formation_anchor(fi)
	return _march_facing(a, d) if (d - a).length() > 1.0 else sim.formation_facing(fi)

## the route polyline (the real waypoints; a straight ribbon when none)
func _draw_path(sim: SimHost, a: Vector2, d: Vector2, route: PackedVector2Array, col: Color, mm: ImmediateMesh) -> void:
	var pts := PackedVector2Array()
	if route.size() >= 1:
		pts = route
		if pts[pts.size() - 1] != d:
			pts.append(d)
	else:
		pts = PackedVector2Array([a, d])
	var prev := Vector3(a.x, _hy(a.x, a.y), a.y)
	for p in pts:
		var v := Vector3(p.x, _hy(p.x, p.y), p.y)
		_ribbon(mm, prev, v, ARROW_W, col)
		prev = v

## the destination lattice pips — where every member finally stands
func _draw_pips(sim: SimHost, fi: int, d: Vector2, arr_facing: float, col: Color, mm: ImmediateMesh) -> void:
	var slots := sim.formation_slots(fi)
	var a: Vector2 = sim.formation_anchor(fi)
	var turn := arr_facing - sim.formation_facing(fi)
	for s in slots:
		var off := Vector2(s.x - a.x, s.y - a.y).rotated(turn)
		var p := d + off
		_pip(mm, Vector3(p.x, _hy(p.x, p.y) + 4.0, p.y), col)

## Ground height at a sim point plus the hover offset.
func _hy(x: float, y: float) -> float:
	return g._height_at(x, y) + 6.0

## a ground ribbon between two points, width ARROW_W
func _ribbon(mm: ImmediateMesh, a: Vector3, b: Vector3, w: float, col: Color) -> void:
	var dir := (Vector2(b.x, b.z) - Vector2(a.x, a.z)).normalized()
	var n := Vector3(-dir.y, 0.0, dir.x) * w * 0.5
	var v := [
		a + n, a - n,
		b - n, b + n,
	]
	for i in [0, 1, 2, 0, 2, 3]:
		mm.surface_set_color(col)
		mm.surface_add_vertex(v[i])

## a small square pip at a standing position
func _pip(mm: ImmediateMesh, p: Vector3, col: Color) -> void:
	var v := [
		p + Vector3(-PIP, 0, -PIP), p + Vector3(PIP, 0, -PIP),
		p + Vector3(PIP, 0, PIP), p + Vector3(-PIP, 0, PIP),
	]
	for i in [0, 1, 2, 0, 2, 3]:
		mm.surface_set_color(col)
		mm.surface_add_vertex(v[i])

## the hypothetical: the route-honest preview to the mouse point at half opacity
func _draw_hypothetical(sim: SimHost, fi: int, mouse: Vector2, col: Color, mm: ImmediateMesh) -> void:
	var route := sim.preview_route(fi, mouse.x, mouse.y)
	var a: Vector2 = sim.formation_anchor(fi)
	var hyp_facing: float = _march_facing(a, mouse)
	var slots := sim.formation_slots(fi)
	var turn: float = hyp_facing - sim.formation_facing(fi)
	var prev := Vector3(a.x, _hy(a.x, a.y), a.y)
	if route.size() >= 1:
		for p in route:
			var v := Vector3(p.x, _hy(p.x, p.y), p.y)
			_ribbon(mm, prev, v, ARROW_W, col)
			prev = v
		var last := route[route.size() - 1]
		for s in slots:
			var off := Vector2(s.x - a.x, s.y - a.y).rotated(turn)
			var p := last + off
			_pip(mm, Vector3(p.x, _hy(p.x, p.y) + 4.0, p.y), col)
	else:
		_ribbon(mm, prev, Vector3(mouse.x, _hy(mouse.x, mouse.y), mouse.y), ARROW_W, col)
		for s in slots:
			var off := Vector2(s.x - a.x, s.y - a.y).rotated(turn)
			var p := mouse + off
			_pip(mm, Vector3(p.x, _hy(p.x, p.y) + 4.0, p.y), col)
	_draw_arrowhead(mm, Vector3(mouse.x, _hy(mouse.x, mouse.y) + 4.0, mouse.y), hyp_facing, col)

## the wide curved arrowhead (02d-tweaks-3): the tip forward along the
## facing, a concave back — stylistic and functional at any zoom
func _draw_arrowhead(mm: ImmediateMesh, pos: Vector3, facing: float, col: Color) -> void:
	var fwd := Vector3(cos(facing), 0.0, sin(facing))
	var side := Vector3(-fwd.z, 0.0, fwd.x) * HEAD_W
	var tip := pos + fwd * HEAD_LEN
	var b1 := pos - fwd * 4.0 + side
	var mid := pos - fwd * 10.0
	var b2 := pos - fwd * 4.0 - side
	for tri in [[tip, b1, mid], [tip, mid, b2]]:
		for p in tri:
			mm.surface_set_color(col)
			mm.surface_add_vertex(p)
