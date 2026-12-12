## preview_visuals.gd
## Produces: the movement overlay — while Space is held, every friendly cohort's intent: an order (or an arrival wheel) draws its route, its FROZEN destination lattice (D24: the slots as issued, in the arrival facing — the answer never snaps to the moving body mid-march) and the arrow standing IN FRONT of the final spot; a settled cohort draws its own lattice and front (the target read is always visible).  While a frontage drag is drawn, every planned cohort's predicted slots come from the sim's own preview_place shape.  And the order flash (02e-tweaks): the route + frozen lattice + arrow of an order JUST GIVEN appears the instant the order lands and fades — instant feedback, no mouse previews.
## Consumes: battle_3d.gd (the g handle: sim, _height_at), palette.gd, input_controller.gd (space_held / selected / the place plan / flash_order plumbed by issue_move, place_front, _detach_and_order).
extends MeshInstance3D

const ARROW_W := 2.5
const HEAD_LEN := 26.0
const HEAD_W := 14.0
const PIP := 3.0
const ARROW_GAP := 10.0 ## the arrowhead stands this far past the lattice's front
const FLASH_LIFE := 1.6 ## the order flash's fade time

@onready var g: Node = get_parent()

var _flashes: Array = [] ## the order flashes: [{fi, route, dest, facing, half_depth, t}]

## Creates the ImmediateMesh the overlay draws into.
func _ready() -> void:
	mesh = ImmediateMesh.new()

## Rebuilds the overlay: the intent read while Space is held, the drag
## prediction while a front line is drawn, and the fading order flashes.
func _process(_delta: float) -> void:
	var input: Node = g.input
	var g0 = input._place_g0
	var g1 = input._place_g1
	var dragging: bool = input._place_active and g0 != null and g1 != null
	if not input.space_held and not dragging and _flashes.is_empty():
		mesh.clear_surfaces()
		return
	var sim: SimHost = g.sim
	var mm: ImmediateMesh = mesh
	mm.clear_surfaces()
	var drew := false
	mm.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	if input.space_held:
		drew = _draw_intents(sim, mm) or drew
	if dragging:
		drew = _draw_drag_plan(sim, input, mm) or drew
	drew = _draw_flashes(sim, mm, _delta) or drew
	if drew:
		mm.surface_end()
	else:
		mm.clear_surfaces()

## Every friendly cohort's intent (D24): while an order or an arrival wheel
## is live, draw the FROZEN destination lattice — the slots as issued, in the
## arrival facing, absolute on the ground — with its route and the front
## arrow at the frozen anchor.  The answer never snaps to the moving body's
## lattice mid-march or mid-wheel.  A settled cohort draws its own lattice
## and front.  Player cohorts only.
func _draw_intents(sim: SimHost, mm: ImmediateMesh) -> bool:
	var drew := false
	for fi in sim.formation_count():
		if not sim.formation_alive(fi) or sim.formation_army(fi) != 0:
			continue
		var col: Color = Palette.cohort_color(sim.formation_army(fi), sim.formation_color_id(fi))
		var half_d: float = sim.formation_half_depth(fi)
		var frozen := sim.formation_dest_slots(fi)
		var ordered: bool = sim.formation_has_dest(fi)
		var df: float = sim.formation_dest_facing(fi)
		var wheeling: bool = sim.formation_wheeling(fi)
		if ordered or not is_nan(df) or wheeling:
			## the ordered read: the frozen answer, from order to wheel-done
			col.a = 0.8
			var a: Vector2 = sim.formation_anchor(fi)
			var d: Vector2 = sim.formation_dest(fi)
			var arr_facing := _arrival_facing(sim, fi, d)
			if ordered:
				_draw_path(sim, a, d, sim.formation_route(fi), col, mm)
			_pips(mm, frozen, col)
			_draw_arrow(mm, sim.formation_dest_anchor(fi), arr_facing, half_d, col)
			drew = true
		else:
			col.a = 0.5
			var a: Vector2 = sim.formation_anchor(fi)
			var standing := PackedVector2Array()
			for s in sim.formation_slots(fi):
				standing.append(Vector2(s.x, s.y))
			_pips(mm, standing, col)
			_draw_arrow(mm, a, sim.formation_facing(fi), half_d, col)
			drew = true
	return drew

## Records the flash for a cohort that just received an order: the
## route-honest route (the sim's preview_route, before the planner has even
## run), the destination, the FROZEN destination lattice (D24) and the
## arrival facing — all frozen at order time.
func flash_order(sim: SimHost, fi: int) -> void:
	if not sim.formation_alive(fi) or not sim.formation_has_dest(fi):
		return
	var d: Vector2 = sim.formation_dest(fi)
	_flashes.append({
		"fi": fi,
		"route": sim.preview_route(fi, d.x, d.y),
		"dest": d,
		"slots": sim.formation_dest_slots(fi),
		"facing": _arrival_facing(sim, fi, d),
		"half_depth": sim.formation_half_depth(fi),
		"t": 0.0,
	})

## How many order flashes are on screen (the smoke's plumbing assert).
func flash_count() -> int:
	return _flashes.size()
## Draws the fading order flashes: the frozen route, the destination lattice
## and the front arrow, alpha falling to zero over FLASH_LIFE.
func _draw_flashes(sim: SimHost, mm: ImmediateMesh, delta: float) -> bool:
	var alive: Array = []
	var drew := false
	for f in _flashes:
		f.t += delta
		if f.t >= FLASH_LIFE:
			continue
		alive.append(f)
		var col := Color(0.95, 0.92, 0.55, 0.85 * (1.0 - float(f.t) / FLASH_LIFE))
		var a: Vector2 = sim.formation_anchor(f.fi)
		_draw_path(sim, a, f.dest, f.route, col, mm)
		_pips(mm, f.slots, col)
		_draw_arrow(mm, f.dest, f.facing, f.half_depth, col)
		drew = true
	_flashes = alive
	return drew

## The frontage drag's prediction (02e-tweaks): every planned cohort's
## predicted slots (the sim's own preview_place shape — fit slide included)
## and its front arrow; the thin yellow line is the drawn input itself.
func _draw_drag_plan(sim: SimHost, input: Node, mm: ImmediateMesh) -> bool:
	var drew := false
	for p in input.place_plan():
		var pv: Dictionary = sim.preview_place(p.n, p.sp, p.x, p.y, p.facing, p.files)
		if pv.is_empty():
			continue
		var col := Color(1.0, 0.824, 0.302, 0.85) ## #ffd24d — the drawn front's colour
		var dest: Vector2 = pv.dest
		var places := PackedVector2Array()
		for s in pv.slots:
			places.append(Vector2(s.x, s.y))
		_pips(mm, places, col)
		_draw_arrow(mm, dest, p.facing, pv.half_depth, col)
		drew = true
	return drew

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
		pts.append_array(route)
		if pts[pts.size() - 1] != d:
			pts.append(d)
	else:
		pts.append(a)
		pts.append(d)
	_draw_path_pts(sim, a, pts, col, mm)

## the polyline ribbon along the ground
func _draw_path_pts(sim: SimHost, a: Vector2, pts: PackedVector2Array, col: Color, mm: ImmediateMesh) -> void:
	var prev := Vector3(a.x, _hy(a.x, a.y), a.y)
	for p in pts:
		var v := Vector3(p.x, _hy(p.x, p.y), p.y)
		_ribbon(mm, prev, v, ARROW_W, col)
		prev = v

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

## small square pips at standing positions (lifted 4 px over the ground)
func _pips(mm: ImmediateMesh, places: PackedVector2Array, col: Color) -> void:
	for p in places:
		var v := Vector3(p.x, _hy(p.x, p.y) + 4.0, p.y)
		var corners := [
			v + Vector3(-PIP, 0, -PIP), v + Vector3(PIP, 0, -PIP),
			v + Vector3(PIP, 0, PIP), v + Vector3(-PIP, 0, PIP),
		]
		for i in [0, 1, 2, 0, 2, 3]:
			mm.surface_set_color(col)
			mm.surface_add_vertex(corners[i])

## the arrowhead standing IN FRONT of the final spot (half_depth past the
## anchor plus a gap), pointing where the cohort will look (D22)
func _draw_arrow(mm: ImmediateMesh, dest: Vector2, facing: float, half_depth: float, col: Color) -> void:
	var off := half_depth + ARROW_GAP
	var base := Vector3(dest.x + cos(facing) * off, _hy(dest.x, dest.y) + 4.0, dest.y + sin(facing) * off)
	var fwd := Vector3(cos(facing), 0.0, sin(facing))
	var side := Vector3(-fwd.z, 0.0, fwd.x) * HEAD_W
	var tip := base + fwd * HEAD_LEN
	var b1 := base - fwd * 4.0 + side
	var mid := base - fwd * 10.0
	var b2 := base - fwd * 4.0 - side
	for tri in [[tip, b1, mid], [tip, mid, b2]]:
		for p in tri:
			mm.surface_set_color(col)
			mm.surface_add_vertex(p)

