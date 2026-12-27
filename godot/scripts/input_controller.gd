## input_controller.gd
## Produces: selection and orders at D12+02e scope — the 06_input.js flow: L-click/drag-box selects player cohorts, Alt+L-drag split-selects men, R-click issues a move order (an alt-selection detaches first), R-drag sets a front line (orderPlace, both LOD zooms), G merges the selection, Esc clears, Space arms the move preview, P pauses.  Attack orders and deployment stay deferred (03/04).
## Consumes: battle_3d.gd (the g handle: sim, pick_ground, flash, set_paused, _band), camera_rig.gd, hud.tscn's DragBox/Flash.
extends Node

const PICK_SCREEN_PX := 14.0 ## 06_input pickRadius: about 14 screen px wide
const PICK_MIN := 10.0
const PICK_MAX := 60.0
const DRAG_THRESHOLD := 6.0  ## JS dragLen > 6: a drag, else a click
const BOX_HOVER := 5.0       ## membersInBox samples men at +5 px hover
const PLACE_DRAG_PX := 24.0  ## JS onUp: dragLen > 24 makes the R-drag a front line
const PLACE_GROUND_PX := 20.0 ## JS onUp: the drawn line must be > 20 ground px long

var selected := {} ## fi -> true (the JS sel.formations Set)
var alt_members := {} ## battle index -> fi (the JS sel.altMembers split-selection)
var _box_active := false
var _box_alt := false ## the box drag started with Alt/Shift: split-select on release
var _box_from := Vector2.ZERO
var _box_to := Vector2.ZERO
var _place_active := false ## an R-drag is drawing a front line
var _place_from := Vector2.ZERO ## the R-press screen point (the dragLen check)
var _place_g0 = null ## the front line's start ground point (null off-field)
var _place_g1 = null ## the front line's end ground point

@onready var g: Node = get_parent()
@onready var _drag_box: Panel = g.get_node("HUD/DragBox")

var hovered := -1 ## the cohort the mouse points at — its card lights up and its cohort lights up on the field (either direction sets it; the source is whichever the mouse is over)
var space_held := false ## Space (hold): the intents overlay on the ground
var _hover_mouse := Vector2(-1e6, -1e6) ## the last cursor position the field pick ran for
var _hover_tick := -1 ## the last sim tick the field pick ran for

## Sets the hovered cohort (the card hover lights it on the field).
func set_hover(fi: int) -> void:
	hovered = fi

## The field-side hover pick (D34r): the cohort under the cursor highlights
## its card (and lights on the field through the existing hovered reads).
## Runs only when no UI Control holds the mouse — a card hover keeps its own
## claim — and only when the cursor moved or the tick changed (the
## view-reads law: the sim changes on ticks only).
func field_hover_at(gp: Vector2) -> void:
	hovered = -1
	var fi: int = g.sim.pick_formation(gp.x, gp.y, _pick_radius())
	if fi < 0:
		return
	## pick_formation's centroid rule is the 06_input law and has NO distance
	## cap — it returns the nearest formation from anywhere on the field, so
	## a raw hover lit the card from across the map.  A hover must be a
	## genuine hit: the cursor inside the selection ring (anchor + bound
	## radius), or a member actually under the cursor (a tight pick).
	var a: Vector2 = g.sim.formation_anchor(fi)
	var ring: float = maxf(g.sim.formation_bound_radius(fi), 20.0)
	if gp.distance_to(a) <= ring:
		hovered = fi
		return
	var tight: int = g.sim.pick_formation(gp.x, gp.y, 10.0)
	if tight >= 0:
		hovered = tight

## the Space state polls the physical key every frame (02d-tweaks-4): a
func _process(_delta: float) -> void:
	## focused UI control can consume key EVENTS, which once stuck the preview
	## on — Input.is_key_pressed sees through that.  The UI stays click-only
	## (focus_mode NONE on every control).
	space_held = Input.is_key_pressed(KEY_SPACE)
	## prune dead/removed formations from the selection (06_input pruneSelection)
	var dead: Array = []
	for fi in selected:
		if not g.sim.formation_alive(fi):
			dead.append(fi)
	for fi in dead:
		selected.erase(fi)
	## an alt-selection whose parent cohort died dissolves too
	if not alt_members.is_empty():
		var gone: Array = []
		for idx in alt_members:
			if not g.sim.formation_alive(alt_members[idx]):
				gone.append(idx)
		for idx in gone:
			alt_members.erase(idx)
	if hovered >= 0 and (hovered >= g.sim.formation_count() or not g.sim.formation_alive(hovered)):
		hovered = -1
	## D34: hovering the field highlights that cohort — the pick runs only
	## when no UI control has the mouse (a card hover keeps its own claim)
	if get_viewport().gui_get_hovered_control() == null:
		var mp := g.get_viewport().get_mouse_position()
		if mp != _hover_mouse or g.sim.tick() != _hover_tick:
			_hover_mouse = mp
			_hover_tick = g.sim.tick()
			var gp = g.pick_ground(mp)
			if gp != null:
				field_hover_at(gp)
			else:
				hovered = -1

## UI Controls consume their events first — clicks on the HUD never land here.
func _unhandled_input(event: InputEvent) -> void:
	## (Space is POLLED in _process — events can't desync the preview state.)
	if event is InputEventKey:
		if event.pressed and not event.echo:
			_key(event.keycode)
	elif event is InputEventMouseButton:
		_mouse_button(event)
	elif event is InputEventMouseMotion:
		if _box_active:
			_box_to = event.position
			_update_drag_box()
		if _place_active:
			## keep the last VALID pick: a transient miss (the ray above the horizon
			## at an extreme pitch, the cursor leaving the window) must not null out
			## a long drag; and if the press pick missed, the first valid motion
			## picks the drag's origin instead
			var p = g.pick_ground(event.position)
			if p != null:
				if _place_g0 == null:
					_place_g0 = p
				_place_g1 = p

## The key dispatch: the halt, pause, clear (Space is polled in _process —
## the hold shows the intents overlay; it has no press action).
func _key(k: int) -> void:
	match k:
		KEY_ESCAPE:
			clear_selection()
		KEY_BACKSPACE:
			## the halt order — every selected cohort stops where it stands
			var any := false
			for fi in selected:
				if not g.sim.formation_alive(fi):
					continue
				g.sim.order_stop(fi)
				any = true
			if any:
				g.flash("halt")
		KEY_G:
			merge_selected()
		KEY_P:
			g.set_paused(not g.is_paused())
		KEY_H:
			g.hud.toggle_help()

## The pointer flow: box select on release, move order on R-click.
func _mouse_button(event: InputEventMouseButton) -> void:
	if event.pressed:
		if event.button_index == MOUSE_BUTTON_LEFT:
			_box_active = true
			_box_alt = event.alt_pressed or event.shift_pressed
			_box_from = event.position
			_box_to = event.position
			_update_drag_box()
		elif event.button_index == MOUSE_BUTTON_RIGHT:
			_place_active = true
			_place_from = event.position
			_place_g0 = g.pick_ground(event.position)
			_place_g1 = _place_g0
	else:
		if event.button_index == MOUSE_BUTTON_LEFT and _box_active:
			_box_active = false
			_update_drag_box()
			if _box_to.distance_to(_box_from) > DRAG_THRESHOLD:
				if _box_alt:
					_alt_select()
				else:
					_box_select()
			else:
				_click_select(_box_from)
		elif event.button_index == MOUSE_BUTTON_RIGHT and _place_active:
			_place_active = false
			_right_release(event.position)
## screen px → world px at the camera target (06_input pickRadius): a pick
## tolerance that stays about 14 screen px wide, clamped 10..60
func _pick_radius() -> float:
	var rig: Node = g.get_node("CameraRig")
	var cam: Camera3D = rig.get_node("Camera3D")
	var vp_h := float(g.get_viewport().get_visible_rect().size.y)
	var ppu := vp_h / (2.0 * maxf(rig.dist, 1.0) * tan(deg_to_rad(cam.fov) * 0.5))
	return clampf(PICK_SCREEN_PX / maxf(ppu, 0.05), PICK_MIN, PICK_MAX)

## JS clickSelect: a player cohort under the point selects; empty ground
## clears; clicking an enemy formation leaves the selection alone
func _click_select(at: Vector2) -> void:
	var gp = g.pick_ground(at)
	if gp == null:
		return
	var fi: int = g.sim.pick_formation(gp.x, gp.y, _pick_radius())
	if fi >= 0 and g.sim.formation_army(fi) == 0:
		select_only(fi)
		g.flash(g.sim.formation_name(fi))
	elif fi < 0:
		clear_selection()

## JS boxSelect: every player-cohort man projected into the rect selects his
## cohort (a release-time pass — never per frame)
func _box_select() -> void:
	var chosen := {}
	var cam: Camera3D = g.get_node("CameraRig/Camera3D")
	var pts: PackedVector2Array = g.sim.member_positions()
	var fids: PackedInt32Array = g.sim.member_formations()
	var armies: PackedInt32Array = g.sim.member_armies()
	var lo := Vector2(minf(_box_from.x, _box_to.x), minf(_box_from.y, _box_to.y))
	var hi := Vector2(maxf(_box_from.x, _box_to.x), maxf(_box_from.y, _box_to.y))
	for i in pts.size():
		if armies[i] != 0:
			continue
		var p := Vector3(pts[i].x, g._height_at(pts[i].x, pts[i].y) + BOX_HOVER, pts[i].y)
		if cam.is_position_behind(p):
			continue
		var sp := cam.unproject_position(p)
		if sp.x >= lo.x and sp.x <= hi.x and sp.y >= lo.y and sp.y <= hi.y:
			chosen[fids[i]] = true
	selected = chosen
	g.flash("selected %d formation%s" % [chosen.size(), "" if chosen.size() == 1 else "s"])

## JS onUp's R-release: a long ground drag sets a front line (D29 ruling: at
## BOTH LOD zooms — the JS's individual-zoom fine gate is retired), anything
## else is a move at the release point
func _right_release(at: Vector2) -> void:
	var drag_px := _place_from.distance_to(at)
	var glen := 0.0
	if _place_g0 != null and _place_g1 != null:
		glen = (_place_g1 as Vector2).distance_to(_place_g0 as Vector2)
	if drag_px > PLACE_DRAG_PX and glen > PLACE_GROUND_PX:
		place_front(_place_g0, _place_g1)
	else:
		_right_order(at)

## D24's facing law: the share order still reads left→right ON SCREEN
## (stable no matter how the drag was drawn — minimal churn), but the facing
## is the CLOCKWISE perpendicular of the RAW drag: a left→right drag faces
## away from the camera, a right→left drag faces toward it, and a front/back
## drag faces left/right accordingly.  The drawn direction decides, not the
## camera.  Returns [g0, g1, facing] with the normalized share order.
func _place_line(g0: Vector2, g1: Vector2) -> Array:
	var cam: Camera3D = g.get_node("CameraRig/Camera3D")
	var basis: Basis = cam.global_transform.basis
	var cam_right := Vector2(basis.x.x, basis.x.z).normalized()
	var a := g0
	var b := g1
	## the shares order left→right on screen no matter which way it was drawn
	if (b - a).dot(cam_right) < 0.0:
		a = g1
		b = g0
	var delta := g1 - g0
	var dir := delta / maxf(delta.length(), 0.001)
	var perp := Vector2(dir.y, -dir.x)
	return [a, b, atan2(perp.y, perp.x)]

## The placement plan for the drawn front (D22): the selected cohorts ordered
## left→right along the line (minimal crossing), each an EQUAL SHARE of it,
## files from the share over the cohort's spacing, the front rank anchored on
## the line.  An alt split-selection plans by its chosen counts until the
## split happens on release.  Returns Array of
## {fi, n, sp, x, y, facing, files} — fi is -1 for a split-selection unit.
func _place_plan(g0: Vector2, g1: Vector2) -> Array:
	var line := _place_line(g0, g1)
	var g0n: Vector2 = line[0]
	var g1n: Vector2 = line[1]
	var facing: float = line[2]
	var delta := g1n - g0n
	var length := delta.length()
	if length < 1.0:
		return []
	var units: Array = []
	if not alt_members.is_empty():
		var by_form := {}
		for idx in alt_members:
			var pfi: int = alt_members[idx]
			by_form[pfi] = int(by_form.get(pfi, 0)) + 1
		for pfi in by_form:
			if not g.sim.formation_alive(pfi):
				continue
			units.append({"fi": -1, "parent": pfi, "key": 0.0, "n": by_form[pfi], "sp": g.sim.formation_spacing(pfi)})
	else:
		for fi in selected:
			if not g.sim.formation_alive(fi):
				continue
			units.append({"fi": fi, "parent": fi, "key": 0.0, "n": g.sim.formation_men(fi), "sp": g.sim.formation_spacing(fi)})
	if units.is_empty():
		return []
	var dir := delta / length
	## the projection key: a split-selection unit projects with its parent
	for u in units:
		var a: Vector2 = g.sim.formation_anchor(u.parent)
		u.key = (a - g0n).dot(dir)
	units.sort_custom(func(a, b): return a.key < b.key)
	var share := length / float(units.size())
	var plans: Array = []
	for k in units.size():
		var u: Dictionary = units[k]
		var center := g0n + dir * ((float(k) + 0.5) * share)
		var files := clampi(roundi(share / u.sp), 1, u.n)
		var ranks := ceili(float(u.n) / float(files))
		var depth: float = u.sp * 1.5
		## anchor so the FRONT RANK lies on the drawn line
		var px: float = center.x - cos(facing) * (float(ranks - 1) * depth) * 0.5
		var py: float = center.y - sin(facing) * (float(ranks - 1) * depth) * 0.5
		plans.append({
			"fi": u.fi, "n": u.n, "sp": u.sp,
			"x": px, "y": py, "facing": facing, "files": files,
		})
	return plans

## JS orderPlacement, D22 edition: the drag defines the front — the selected
## cohorts spread evenly along it, shoulder to shoulder, front rank on the
## line, facing away from the camera.  An alt split-selection detaches first.
func place_front(g0: Vector2, g1: Vector2) -> void:
	if not alt_members.is_empty():
		_split_alt()
	var plans := _place_plan(g0, g1)
	var placed := false
	for p in plans:
		var fi: int = p.fi
		if not g.sim.formation_alive(fi) or g.sim.formation_state(fi) == 2:
			continue
		g.sim.order_place(fi, p.x, p.y, p.facing, p.files)
		g.get_node("PreviewVisuals").flash_order(g.sim, fi)
		placed = true
	if placed:
		var length := (g1 - g0).length()
		var mid := (g0 + g1) * 0.5
		g.flash("formation placed — %d px frontage, %d cohort%s" % [roundi(length), plans.size(), "" if plans.size() == 1 else "s"])
		g.get_node("SelectionVisuals").ping(Vector3(mid.x, 0.0, mid.y))

## The alt-selection's split: each parent's chosen men detach as a new cohort
## (the detachments become the selection).  Returns the new cohort indices.
func _split_alt() -> Array:
	var by_form := {}
	for idx in alt_members:
		var fi: int = alt_members[idx]
		if not by_form.has(fi):
			by_form[fi] = PackedInt32Array()
		by_form[fi].append(idx)
	var news: Array = []
	for fi in by_form:
		var nf: int = g.sim.split(fi, by_form[fi])
		if nf >= 0:
			news.append(nf)
	alt_members = {}
	selected = {}
	for nf in news:
		selected[nf] = true
	return news

## JS orderMoveAttack, move-only at D12 (attack orders land in plan 03):
## skip removed/routing cohorts, order the rest to the ground point
func _right_order(at: Vector2) -> void:
	## an enemy cohort under the point takes the attack (D52) — every selected
	## cohort orders onto it and the red arrow marks the strike
	var gpe = g.pick_ground(at)
	if gpe != null:
		var efi: int = g.sim.pick_formation(gpe.x, gpe.y, _pick_radius())
		if efi >= 0 and g.sim.formation_army(efi) == 1:
			issue_attack(efi)
			return
	var gp = g.pick_ground(at)
	if gp == null:
		return
	issue_move(gp.x, gp.y)

## the attack order (D52): every selected cohort attacks the target — the red
## arrow marks the strike from each attacker's anchor
func issue_attack(efi: int) -> void:
	if selected.is_empty():
		return
	var sel: Array = selected.keys()
	var ta: Vector2 = g.sim.formation_anchor(efi)
	for fi in sel:
		if g.sim.formation_alive(fi) and fi != efi:
			var a: Vector2 = g.sim.formation_anchor(fi)
			g.sim.order_attack(fi, efi)
			g.get_node("SelectionVisuals").attack_arrow(
				Vector3(a.x, g._height_at(a.x, a.y) + 6.0, a.y),
				Vector3(ta.x, g._height_at(ta.x, ta.y) + 6.0, ta.y))
	g.flash("attack — %s" % g.sim.formation_name(efi))

## the order path — the same one the smoke drives, minus screen projection.
## An alt-selection detaches first (the JS orderMoveAttack leg order); a
## multi-select move spreads the cohorts around the click (D22).
func issue_move(wx: float, wy: float) -> void:
	if not alt_members.is_empty():
		_detach_and_order(wx, wy)
		return
	if selected.is_empty():
		return
	if selected.size() > 1:
		for s in _move_spots(wx, wy):
			g.sim.order_move(s.fi, s.x, s.y)
			g.get_node("PreviewVisuals").flash_order(g.sim, s.fi)
		g.flash("move — %d cohorts spread" % selected.size())
		g.get_node("SelectionVisuals").ping(Vector3(wx, 0.0, wy))
		return
	var fi: int = selected.keys()[0]
	if g.sim.formation_alive(fi):
		g.sim.order_move(fi, wx, wy)
		g.get_node("PreviewVisuals").flash_order(g.sim, fi)
		g.flash("move")
		g.get_node("SelectionVisuals").ping(Vector3(wx, 0.0, wy))

## D22: the multi-select move spreads the selected cohorts around the click —
## each takes its current frontage (+ one spacing gap) on a line through the
## click, perpendicular to the march, ordered left→right on screen.
func _move_spots(wx: float, wy: float) -> Array:
	var units: Array = []
	var cx := 0.0
	var cy := 0.0
	for fi in selected:
		if not g.sim.formation_alive(fi):
			continue
		var a: Vector2 = g.sim.formation_anchor(fi)
		var w: float = float(g.sim.formation_files(fi)) * g.sim.formation_spacing(fi)
		units.append({"fi": fi, "a": a, "key": 0.0, "w": w})
		cx += a.x
		cy += a.y
	if units.is_empty():
		return []
	cx /= float(units.size())
	cy /= float(units.size())
	var cam: Camera3D = g.get_node("CameraRig/Camera3D")
	var basis: Basis = cam.global_transform.basis
	var cam_right := Vector2(basis.x.x, basis.x.z).normalized()
	var march := Vector2(wx - cx, wy - cy)
	var line_dir: Vector2
	if march.length() < 1.0:
		var fa: float = g.sim.formation_facing(units[0].fi)
		line_dir = Vector2(-sin(fa), cos(fa))
	else:
		line_dir = Vector2(-march.y, march.x).normalized()
	if line_dir.dot(cam_right) < 0.0:
		line_dir = -line_dir
	## left→right along the line, centred on the click
	for u in units:
		u.key = (u.a - Vector2(wx, wy)).dot(line_dir)
	units.sort_custom(func(a, b): return a.key < b.key)
	var total := 0.0
	for u in units:
		total += u.w
	var gap: float = g.sim.formation_spacing(units[0].fi)
	total += gap * float(units.size() - 1)
	var start := -total * 0.5
	var spots: Array = []
	for u in units:
		var center: float = start + u.w * 0.5
		spots.append({"fi": u.fi, "x": wx + line_dir.x * center, "y": wy + line_dir.y * center})
		start = center + u.w * 0.5 + gap
	return spots

## The current drag's placement plan (the overlay's prediction read).
func place_plan() -> Array:
	if _place_g0 == null or _place_g1 == null:
		return []
	return _place_plan(_place_g0, _place_g1)

## JS orderMoveAttack's alt leg: split the alt-selected men off and order the
## new cohorts — the detachment becomes the selection
func _detach_and_order(wx: float, wy: float) -> void:
	var news := _split_alt()
	for nf in news:
		g.sim.order_move(nf, wx, wy)
		g.get_node("PreviewVisuals").flash_order(g.sim, nf)
	if news.is_empty():
		return
	g.flash("detached %d new formation%s" % [news.size(), "" if news.size() == 1 else "s"])
	g.get_node("SelectionVisuals").ping(Vector3(wx, 0.0, wy))

## JS mergeSelected (G): dissolve every selected player cohort into one
func merge_selected() -> void:
	var fns: Array = []
	for fi in selected:
		if g.sim.formation_alive(fi) and g.sim.formation_army(fi) == 0:
			fns.append(fi)
	if fns.size() < 2:
		g.flash("select 2+ formations to merge (G)")
		return
	var nf: int = g.sim.merge(PackedInt32Array(fns))
	if nf >= 0:
		selected = {nf: true}
		alt_members = {}
		g.flash("merged into: " + g.sim.formation_name(nf))

## JS altSelect: drill down to members — the split-selection.  The cohort
## band draws one symbol per cohort: nothing to cut there (the JS band-2
## rule), zoom into the individual band first.
func _alt_select() -> void:
	var chosen := {}
	var cam: Camera3D = g.get_node("CameraRig/Camera3D")
	var pts: PackedVector2Array = g.sim.member_positions()
	var idxs: PackedInt32Array = g.sim.member_indices()
	var fids: PackedInt32Array = g.sim.member_formations()
	var armies: PackedInt32Array = g.sim.member_armies()
	var lo := Vector2(minf(_box_from.x, _box_to.x), minf(_box_from.y, _box_to.y))
	var hi := Vector2(maxf(_box_from.x, _box_to.x), maxf(_box_from.y, _box_to.y))
	for i in pts.size():
		if armies[i] != 0:
			continue
		var p := Vector3(pts[i].x, g._height_at(pts[i].x, pts[i].y) + BOX_HOVER, pts[i].y)
		if cam.is_position_behind(p):
			continue
		var sp := cam.unproject_position(p)
		if sp.x >= lo.x and sp.x <= hi.x and sp.y >= lo.y and sp.y <= hi.y:
			chosen[idxs[i]] = fids[i]
	if chosen.is_empty():
		g.flash("nothing selectable here")
		return
	if g._band != 0:
		g.flash("zoom in to split: a cohort symbol cannot be cut")
		return
	alt_members = chosen
	selected = {}
	g.flash("split-select: %d soldiers — give an order to detach" % chosen.size())

## JS clearSelection
func clear_selection() -> void:
	selected = {}
	alt_members = {}
	_update_drag_box()

## the smoke's entry points — the real selection/order path without projection
func select_only(fi: int) -> void:
	selected = {fi: true}

## The smoke's split-select entry: battle indices -> the alt-selection set.
func alt_select_members(indices: Array) -> void:
	var idxs: PackedInt32Array = g.sim.member_indices()
	var fids: PackedInt32Array = g.sim.member_formations()
	alt_members = {}
	for want in indices:
		for i in idxs.size():
			if idxs[i] == want:
				alt_members[want] = fids[i]
	selected = {}

## Sizes and shows/hides the drag rectangle (green for an alt split-drag).
func _update_drag_box() -> void:
	_drag_box.visible = _box_active
	_drag_box.self_modulate = Color(0.49, 0.847, 0.49) if _box_alt else Color.WHITE
	if not _box_active:
		return
	var lo := Vector2(minf(_box_from.x, _box_to.x), minf(_box_from.y, _box_to.y))
	_drag_box.position = lo
	_drag_box.size = (_box_to - _box_from).abs()
