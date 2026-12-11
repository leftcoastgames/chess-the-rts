## input_controller.gd
## Produces: selection and orders at D12 scope — the 06_input.js flow:
## L-click/drag-box selects player cohorts, R-click issues a move order, Esc clears, Space centers on the selection, P pauses.  Attack orders, R-drag front lines, merge/split and deployment stay deferred (03/04). Consumes: battle_3d.gd (the g handle: sim, pick_ground, flash, set_paused), camera_rig.gd, hud.tscn's DragBox/Flash.
extends Node

const PICK_SCREEN_PX := 14.0 ## 06_input pickRadius: about 14 screen px wide
const PICK_MIN := 10.0
const PICK_MAX := 60.0
const DRAG_THRESHOLD := 6.0  ## JS dragLen > 6: a drag, else a click
const BOX_HOVER := 5.0       ## membersInBox samples men at +5 px hover

var selected := {} ## fi -> true (the JS sel.formations Set)
var _box_active := false
var _box_from := Vector2.ZERO
var _box_to := Vector2.ZERO

@onready var g: Node = get_parent()
@onready var _drag_box: Panel = g.get_node("HUD/DragBox")

var hovered := -1 ## the card the mouse is over — its cohort lights up
var space_held := false ## Space: the move-preview overlay
var preview_point := Vector2.INF ## the mouse ground point while previewing

## Sets the hovered cohort (the card hover lights it on the field).
func set_hover(fi: int) -> void:
	hovered = fi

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
	if hovered >= 0 and (hovered >= g.sim.formation_count() or not g.sim.formation_alive(hovered)):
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
		if space_held:
			var gp = g.pick_ground(event.position)
			if gp != null:
				preview_point = gp

## The key dispatch: the preview arm, the halt, pause, clear.
func _key(k: int) -> void:
	match k:
		KEY_ESCAPE:
			clear_selection()
		KEY_SPACE:
			## the preview point arms on press (the held state polls in _process)
			var gp = g.pick_ground(g.get_viewport().get_mouse_position())
			if gp != null:
				preview_point = gp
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
		KEY_P:
			g.set_paused(not g.is_paused())
		KEY_H:
			g.hud.toggle_help()

## The pointer flow: box select on release, move order on R-click.
func _mouse_button(event: InputEventMouseButton) -> void:
	if event.pressed:
		if event.button_index == MOUSE_BUTTON_LEFT:
			_box_active = true
			_box_from = event.position
			_box_to = event.position
			_update_drag_box()
	else:
		if event.button_index == MOUSE_BUTTON_LEFT and _box_active:
			_box_active = false
			_update_drag_box()
			if _box_to.distance_to(_box_from) > DRAG_THRESHOLD:
				_box_select()
			else:
				_click_select(_box_from)
		elif event.button_index == MOUSE_BUTTON_RIGHT:
			_right_order(event.position)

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

## JS orderMoveAttack, move-only at D12 (attack orders land in plan 03):
## skip removed/routing cohorts, order the rest to the ground point
func _right_order(at: Vector2) -> void:
	if selected.is_empty():
		return
	var gp = g.pick_ground(at)
	if gp == null:
		return
	issue_move(gp.x, gp.y)

## the order path — the same one the smoke drives, minus screen projection
func issue_move(wx: float, wy: float) -> void:
	if selected.is_empty():
		return
	var any := false
	for fi in selected:
		if not g.sim.formation_alive(fi):
			continue
		g.sim.order_move(fi, wx, wy)
		any = true
	if any:
		g.flash("move")
		g.get_node("SelectionVisuals").ping(Vector3(wx, 0.0, wy))

## JS clearSelection
func clear_selection() -> void:
	selected = {}
	_update_drag_box()

## the smoke's entry points — the real selection/order path without projection
func select_only(fi: int) -> void:
	selected = {fi: true}

## Sizes and shows/hides the drag rectangle.
func _update_drag_box() -> void:
	_drag_box.visible = _box_active
	if not _box_active:
		return
	var lo := Vector2(minf(_box_from.x, _box_to.x), minf(_box_from.y, _box_to.y))
	_drag_box.position = lo
	_drag_box.size = (_box_to - _box_from).abs()
