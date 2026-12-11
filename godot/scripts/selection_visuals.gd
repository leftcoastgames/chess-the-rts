## selection_visuals.gd
## Produces: the selection rings and order pings, the 02e R-drag front line (the yellow line + per-file dots, 05_render:730-740) and the alt-split-selection rings (the faint parent rings + one green ring per chosen man, 05_render:695-704) — one ImmediateMesh of line primitives rebuilt per frame (05_render's selection read, at watch scope).
## Consumes: battle_3d.gd (the g handle: sim reads, _height_at), input_controller.gd (the selection set, alt_members, the place drag).
extends MeshInstance3D

const SEGMENTS := 32
const PING_LIFE := 1.2
const RING_MIN := 20.0 ## a ring you can actually see at the cohort scale

var _pings: Array = [] ## [{pos: Vector3, t: float}]

@onready var g: Node = get_parent()

## the ImmediateMesh lands on this node at runtime; the editor shows the
func _ready() -> void:
	## empty MeshInstance3D (scene data + runtime geometry, like the terrain)
	mesh = ImmediateMesh.new()

## an order destination ping (06_input's order marker, at watch scope)
func ping(p: Vector3) -> void:
	var q := p
	q.y = g._height_at(p.x, p.z) + 6.0
	_pings.append({"pos": q, "t": 0.0})

## Rebuilds the ring overlay: selected cohorts' rings, the hovered ring, order pings.
func _process(delta: float) -> void:
	var ctrl: Node = g.get_node("InputController")
	var mm: ImmediateMesh = mesh
	mm.clear_surfaces()
	var any := false
	mm.surface_begin(Mesh.PRIMITIVE_LINES)
	## the hovered cohort's ring — amber, softer than the selection rings
	if ctrl.hovered >= 0 and g.sim.formation_alive(ctrl.hovered) \
			and not ctrl.selected.has(ctrl.hovered):
		var a: Vector2 = g.sim.formation_anchor(ctrl.hovered)
		var r: float = maxf(g.sim.formation_bound_radius(ctrl.hovered), RING_MIN)
		_ring(Vector3(a.x, g._height_at(a.x, a.y) + 6.0, a.y), r + 4.0,
			Color(1.0, 0.85, 0.4, 0.55))
		any = true
	for fi in ctrl.selected:
		if not g.sim.formation_alive(fi):
			continue
		any = true
		var a: Vector2 = g.sim.formation_anchor(fi)
		var r: float = maxf(g.sim.formation_bound_radius(fi), RING_MIN)
		_ring(Vector3(a.x, g._height_at(a.x, a.y) + 6.0, a.y), r,
			Color(0.95, 0.95, 0.85, 0.9))
	var alive: Array = []
	for p in _pings:
		p.t += delta
		if p.t < PING_LIFE:
			alive.append(p)
			any = true
			var f: float = 1.0 - float(p.t) / PING_LIFE
			_ring(p.pos, 24.0 + 26.0 * float(p.t), Color(1.0, 0.95, 0.6, 0.85 * f))
	_pings = alive
	_draw_place_drag(ctrl)
	_draw_alt_selection(ctrl)
	_draw_cohort_facing()
	if any:
		mm.surface_end()
	else:
		mm.clear_surfaces()

## The R-drag front line: the drawn input itself, in the front's yellow
## (05_render:732) — the predicted slots ride the preview overlay instead
func _draw_place_drag(ctrl: Node) -> void:
	if not ctrl._place_active:
		return
	var pg0 = ctrl._place_g0
	var pg1 = ctrl._place_g1
	if pg0 == null or pg1 == null:
		return
	var a: Vector2 = pg0
	var b: Vector2 = pg1
	var va := Vector3(a.x, g._height_at(a.x, a.y) + 6.0, a.y)
	var vb := Vector3(b.x, g._height_at(b.x, b.y) + 6.0, b.y)
	_segment(va, vb, Color(1.0, 0.824, 0.302, 0.9))

## D22: at the cohort LOD every alive cohort wears its facing — a small
## chevron under the symbol, pointing where the cohort looks
func _draw_cohort_facing() -> void:
	if g._band != 1:
		return
	var sim: SimHost = g.sim
	var col := Color(1.0, 1.0, 1.0, 0.7)
	for fi in sim.formation_count():
		if not sim.formation_alive(fi):
			continue
		var a: Vector2 = sim.formation_anchor(fi)
		var f: float = sim.formation_facing(fi)
		var fwd := Vector2(cos(f), sin(f))
		var right := Vector2(-fwd.y, fwd.x)
		var lift: float = g._height_at(a.x, a.y) + 6.0
		var tip := Vector3(a.x + fwd.x * 26.0, lift, a.y + fwd.y * 26.0)
		var w1 := Vector3(a.x + fwd.x * 10.0 + right.x * 13.0, lift, a.y + fwd.y * 10.0 + right.y * 13.0)
		var w2 := Vector3(a.x + fwd.x * 10.0 - right.x * 13.0, lift, a.y + fwd.y * 10.0 - right.y * 13.0)
		_segment(w1, tip, col)
		_segment(tip, w2, col)

## The alt-selection: faint rings on the parent cohorts, one small green ring
## per chosen man (05_render:695-704, capped at 400 like the JS)
func _draw_alt_selection(ctrl: Node) -> void:
	var alt: Dictionary = ctrl.alt_members
	if alt.is_empty():
		return
	var parents := {}
	for idx in alt:
		parents[alt[idx]] = true
	for fi in parents:
		if g.sim.formation_alive(fi):
			var a: Vector2 = g.sim.formation_anchor(fi)
			var r: float = maxf(g.sim.formation_bound_radius(fi), RING_MIN)
			_ring(Vector3(a.x, g._height_at(a.x, a.y) + 6.0, a.y), r + 4.0, Color(1, 1, 1, 0.18))
	var idxs := PackedInt32Array()
	for idx in alt:
		idxs.append(idx)
	var poss: PackedVector2Array = g.sim.member_positions_of(idxs)
	var drawn := 0
	for j in idxs.size():
		if drawn >= 400:
			break
		drawn += 1
		var p := poss[j]
		var fi: int = alt[idxs[j]]
		var sp: float = g.sim.formation_spacing(fi) * 0.7
		_ring(Vector3(p.x, g._height_at(p.x, p.y) + 6.0, p.y), sp, Color(0.49, 0.847, 0.49, 0.95), 8)

## one line segment between two points
func _segment(a: Vector3, b: Vector3, col: Color) -> void:
	mesh.surface_set_color(col)
	mesh.surface_add_vertex(a)
	mesh.surface_set_color(col)
	mesh.surface_add_vertex(b)

## one horizontal ring as line segments (segs pairs), colour per vertex
func _ring(c: Vector3, r: float, col: Color, segs: int = SEGMENTS) -> void:
	var prev := Vector3(c.x + r, c.y, c.z)
	for i in range(1, segs + 1):
		var a := TAU * float(i) / float(segs)
		var v := Vector3(c.x + r * cos(a), c.y, c.z + r * sin(a))
		mesh.surface_set_color(col)
		mesh.surface_add_vertex(prev)
		mesh.surface_set_color(col)
		mesh.surface_add_vertex(v)
		prev = v
