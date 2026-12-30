## combat_demo.gd
## Produces: the combat demo board (slice 9) — the wide field with blue armed
## (V2's brain) and red player-driven from tick 0; builds the terrain/water
## meshes, drives the member MultiMesh on the v2 reads (the death shrink, the
## spent tint, the strike flash), wires the HUD's strength line and the
## player cards.  No TopBar pickers, no readout, no style dial, no order
## labels — the demo board carries none of the watch scene's chrome.
## Consumes: the chess_sim GDExtension (SimHost, load_battle COMBAT-DEMO), hud.tscn, camera_rig.gd, input_controller.gd.
extends Node3D

## the terrain ArrayMesh straight from the sim arrays (vertex colours)
func _terrain_mesh() -> ArrayMesh:
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = sim.terrain_positions()
	arr[Mesh.ARRAY_NORMAL] = sim.terrain_normals()
	arr[Mesh.ARRAY_COLOR] = sim.terrain_colors()
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return mesh

const STEP := 1.0 / 30.0
const TILE_PX := 32.0
const IND_BAND := 1.0  ## CONFIG LOD_INDIVIDUAL — the individual/cohort cut
const LOD_HYST := 0.05 ## CONFIG LOD_HYST — no band flicker at the boundary
const SYM_DARK := 0.4  ## the cohort symbol's cohesion-darkness floor
const LBLIFT := 16.0   ## the strength label's ground clearance (D24)
const CHECK_LOD_INDIVIDUAL := 1.0
const CHECK_LOD_COHORT := 0.42
const CELL_TILES := [2.0, 4.0, 8.0]

@onready var terrain: MeshInstance3D = $Terrain
@onready var water: MeshInstance3D = $Water
@onready var members: MultiMeshInstance3D = $Members
@onready var cohort_symbols: MultiMeshInstance3D = $CohortSymbols
@onready var cohort_labels: Node3D = $CohortLabels
@onready var hud: CanvasLayer = $HUD
@onready var input: Node = $InputController

## the facing marks: a small flat chevron per man laid on the ground,
## pointing where the cohort faces (02e-tweaks)
var facing_marks: MultiMeshInstance3D
var cohort_facing: MultiMeshInstance3D

var sim: SimHost
var playing := true
var speed := 1.0
var acc := 0.0
var grid := Vector2i.ZERO
var heights := PackedFloat32Array()
var witnessed := false
var _hud_t := 0.0
var _band := 0 ## the global LOD band: 0 individual / 1 cohort (zoom-level toggle)
var _labels := {} ## fi -> Label3D (the strength numbers)
var _view_key := "" ## the tick|band|hover|selection key gating the per-man pass

## boot the demo battle, build the meshes, wire the HUD's player reads
func _ready() -> void:
	sim = SimHost.new()
	add_child(sim)
	sim.load_battle("COMBAT-DEMO")
	grid = sim.field_grid()
	heights = sim.field_heights()
	_build_terrain()
	_build_water()
	_setup_members()
	_wire_hud()

## fixed-timestep stepping — the sim never sees a variable dt; tick 30
## prints the h1 witness (the smoke's grep), printed INSIDE the step loop
func _process(delta: float) -> void:
	if playing:
		acc += delta * speed
	while acc >= STEP:
		sim.step()
		acc -= STEP
		if not witnessed and sim.tick() == 30:
			witnessed = true
			print("HASH ", sim.position_hash())
	_update_checker()
	## the view reads are tick-gated (02d-tweaks-3): rebuild the per-man pass
	## when the tick, the band, the hover, the selection or the roster changes
	var key := "%d|%d|%d|%s|%d" % [sim.tick(), _band, input.hovered, str(input.selected.keys()), sim.formation_count()]
	if key != _view_key:
		_view_key = key
		_update_members()
		_update_cohort_symbols()
	_position_cohort_labels()
	_hud_t += delta
	if _hud_t >= 0.25:
		_hud_t = 0.0
		## the 07_hud tick: army strength (blue's AI tag on) + the player cards
		hud.set_strength(sim.army_member_count(0), sim.army_member_count(1), sim.ai_active(1))
		hud.refresh_cards(sim)

## the checker cell follows the camera zoom (05_render.js) — and the same
## ppu toggles the global unit band (02d-tweaks-3: ±0.05 hysteresis)
func _update_checker() -> void:
	var cam: Camera3D = $CameraRig/Camera3D
	var vp_h := float(get_viewport().get_visible_rect().size.y)
	var ppu := vp_h / (2.0 * maxf($CameraRig.dist, 1.0) * tan(deg_to_rad(cam.fov) * 0.5))
	var band := 2
	if ppu >= CHECK_LOD_INDIVIDUAL:
		band = 0
	elif ppu >= CHECK_LOD_COHORT:
		band = 1
	var mat: ShaderMaterial = terrain.material_override
	mat.set_shader_parameter("cell", TILE_PX * CELL_TILES[band])
	if _band == 1:
		_band = 1 if ppu <= IND_BAND + LOD_HYST else 0
	else:
		_band = 1 if ppu <= IND_BAND - LOD_HYST else 0

## 04_world.js fieldAt — bilinear height at a sim point, diagonal (00-11)
func _height_at(x: float, y: float) -> float:
	var nx := float(grid.x)
	var t := TILE_PX
	var gx := clampf(x / t, 0.0, float(grid.x - 1) - 0.001)
	var gy := clampf(y / t, 0.0, float(grid.y - 1) - 0.001)
	var i := int(gx)
	var j := int(gy)
	var u := gx - float(i)
	var v := gy - float(j)
	var k := j * nx + i
	var h00 := heights[k]
	var h10 := heights[k + 1]
	var h01 := heights[k + nx]
	var h11 := heights[k + nx + 1]
	if u >= v:
		return h00 + (h10 - h00) * u + (h11 - h10) * v
	return h00 + (h11 - h01) * u + (h01 - h00) * v

## the terrain ArrayMesh straight from the sim arrays (vertex colours)
func _build_terrain() -> void:
	terrain.mesh = MeshBuilder.terrain_mesh(sim)

## the water decal at sea level — null mesh when the course has no lakes
func _build_water() -> void:
	water.mesh = MeshBuilder.water_mesh(sim)

## one instance per man; transforms and colours land in _update_members
func _setup_members() -> void:
	members.multimesh.instance_count = sim.member_count()
	_setup_facing_marks()

## builds the facing-mark meshes — a small flat chevron pointing +X — and
## the per-man / per-cohort MultiMeshes that carry them
func _setup_facing_marks() -> void:
	if facing_marks == null:
		facing_marks = MultiMeshInstance3D.new()
		facing_marks.name = "FacingMarks"
		var mat := StandardMaterial3D.new()
		mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		mat.vertex_color_use_as_albedo = true
		facing_marks.material_override = mat
		add_child(facing_marks)
		cohort_facing = MultiMeshInstance3D.new()
		cohort_facing.name = "CohortFacing"
		cohort_facing.material_override = mat
		add_child(cohort_facing)
	var man_mm := MultiMesh.new()
	man_mm.transform_format = MultiMesh.TRANSFORM_3D
	man_mm.use_colors = true
	man_mm.mesh = _chevron_mesh(12.0, 8.0)
	man_mm.instance_count = sim.member_count()
	facing_marks.multimesh = man_mm
	var coh_mm := MultiMesh.new()
	coh_mm.transform_format = MultiMesh.TRANSFORM_3D
	coh_mm.use_colors = true
	coh_mm.mesh = _chevron_mesh(38.0, 26.0)
	coh_mm.instance_count = sim.formation_count()
	cohort_facing.multimesh = coh_mm

## a flat triangle on the ground plane pointing +X (rotated per instance)
func _chevron_mesh(len: float, wide: float) -> ArrayMesh:
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	var verts := PackedVector3Array([
		Vector3(len, 0.0, 0.0),
		Vector3(-len * 0.4, 0.0, wide * 0.5),
		Vector3(-len * 0.4, 0.0, -wide * 0.5),
	])
	arr[Mesh.ARRAY_VERTEX] = verts
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return mesh

## the facing-mark transform for a cohort at a point (D24 — in front it reads like the movement-preview arrows)
func _facing_mark_xform(x: float, y: float, facing: float, gap: float) -> Transform3D:
	var px := x + cos(facing) * gap
	var py := y + sin(facing) * gap
	return Transform3D(Basis(Vector3.UP, -facing), Vector3(px, _height_at(px, py) + 0.6, py))

## per frame: place every live man on the terrain, tint by cohort colour, the
## spent curve and the strike flash (slice 9); the dead shrink the pool —
## the bridge's reads drop them, so the instance count follows the live size
func _update_members() -> void:
	var pts := sim.member_positions()
	var vels := sim.member_velocities()
	var armies := sim.member_armies()
	var cohs := sim.member_cohesion()
	var fids := sim.member_formations()
	var cells := sim.member_cells()
	var cids := sim.member_color_ids()
	var fats: PackedFloat32Array = sim.member_fatigue()
	var flash: PackedFloat32Array = sim.member_flash()
	var slots := sim.member_slots()
	var files := PackedInt32Array()
	var mens := PackedInt32Array()
	for fi in sim.formation_count():
		files.append(sim.formation_files(fi))
		mens.append(sim.formation_men(fi))
	var mm := members.multimesh
	var fm: MultiMesh = facing_marks.multimesh
	if mm.instance_count != pts.size():
		mm.instance_count = pts.size() ## the death shrink: the dead leave the reads, the pool follows
	if fm.instance_count != pts.size():
		fm.instance_count = pts.size()
	var sel: Dictionary = input.selected
	for i in pts.size():
		var fi: int = fids[i]
		var p := pts[i]
		var t := Transform3D(Basis.IDENTITY, Vector3(p.x, _height_at(p.x, p.y) + 9.0, p.y))
		if _band == 1:
			## the cohort symbol carries the display — hide the men
			mm.set_instance_transform(i, Transform3D(Basis.IDENTITY.scaled(Vector3.ZERO), Vector3.ZERO))
			mm.set_instance_color(i, Color(0.0, 0.0, 0.0, 0.0))
			mm.set_instance_custom_data(i, Color(0.0, 0.0, 0.0, 0.0))
			fm.set_instance_transform(i, Transform3D(Basis.IDENTITY.scaled(Vector3.ZERO), Vector3.ZERO))
			continue
		mm.set_instance_transform(i, t)
		var base: Color = Palette.cohort_color(armies[i], cids[i])
		var lit: float = Palette.lit_for(cohs[i])
		var col := Color(base.r, base.g, base.b, lit)
		## the spent tint: fatigue darkens the man toward the dirt (slice 9)
		col = col.lerp(Color(0.30, 0.26, 0.22, lit), clampf(fats[i] * 0.55, 0.0, 0.55))
		## the strike flash: a landed blow or a volley touch flashes white (slice 9)
		if flash[i] > 0.0:
			col = col.lerp(Color(1.0, 1.0, 1.0, lit), flash[i] * 0.65)
		if sel.has(fi):
			col = col.lerp(Color(1.0, 1.0, 1.0, lit), 0.45)
		elif fi == input.hovered:
			col = col.lerp(Color(1.0, 1.0, 1.0, lit), 0.25)
		mm.set_instance_color(i, col)
		mm.set_instance_custom_data(i, Color(float(cells[i]), 0.0, 0.0, 0.0))
		## the facing mark: in front of the man, on the formation's edge
		var s: int = slots[i]
		var on_edge := true
		if s >= 0:
			var nfiles: int = maxi(files[fi], 1)
			var nranks := ceili(float(mens[fi]) / float(nfiles))
			on_edge = s / nfiles == 0 or s / nfiles == nranks - 1 or s % nfiles == 0 or s % nfiles == nfiles - 1
		if on_edge:
			var v := vels[i]
			var mf: float = sim.formation_facing(fi)
			if v.length_squared() > 4.0:
				mf = atan2(v.y, v.x)
			fm.set_instance_transform(i, _facing_mark_xform(p.x, p.y, mf, 14.0))
			fm.set_instance_color(i, Color(0.93, 0.93, 0.88))
		else:
			fm.set_instance_transform(i, Transform3D(Basis.IDENTITY.scaled(Vector3.ZERO), Vector3.ZERO))

## cohort-LOD cohorts draw ONE symbol at their centroid — the dominant
## unit's glyph, darkened by low cohesion — with the strength number
func _update_cohort_symbols() -> void:
	var mm := cohort_symbols.multimesh
	var cf := cohort_facing.multimesh
	var n := sim.formation_count()
	if mm.instance_count != n:
		mm.instance_count = n
	if cf.instance_count != n:
		cf.instance_count = n
	for fi in n:
		var a := sim.formation_anchor(fi)
		var sym_t: Transform3D
		var col: Color
		var mark_t: Transform3D
		var mark_c: Color
		var alive: bool = sim.formation_alive(fi)
		if _band == 1 and alive:
			var base: Color = Palette.cohort_color(sim.formation_army(fi), sim.formation_color_id(fi))
			var lit: float = lerpf(SYM_DARK, 1.0, sim.formation_cohesion(fi))
			col = Color(base.r * lit, base.g * lit, base.b * lit, 1.0)
			sym_t = Transform3D(Basis.IDENTITY, Vector3(a.x, _height_at(a.x, a.y) + 22.0, a.y))
			var sym_s: float = cohort_symbols.material_override.get_shader_parameter("size_world")
			mark_t = _facing_mark_xform(a.x, a.y, sim.formation_facing(fi), sym_s * 0.5 + 10.0)
			mark_c = Color(0.93, 0.93, 0.88)
		else:
			## the individual band draws men (with their own chevrons) — and a
			## merged-away cohort (02e) draws nothing at all
			sym_t = Transform3D(Basis.IDENTITY.scaled(Vector3.ZERO), Vector3.ZERO)
			col = Color(0.0, 0.0, 0.0, 0.0)
			mark_t = Transform3D(Basis.IDENTITY.scaled(Vector3.ZERO), Vector3.ZERO)
			mark_c = Color(0.0, 0.0, 0.0, 0.0)
		mm.set_instance_transform(fi, sym_t)
		mm.set_instance_color(fi, col)
		mm.set_instance_custom_data(fi, Color(float(sim.formation_cell(fi)), 0.0, 0.0, 0.0))
		cf.set_instance_transform(fi, mark_t)
		cf.set_instance_color(fi, mark_c)
		var lbl: Label3D = _label_for(fi)
		lbl.visible = _band == 1 and alive
		if lbl.visible:
			lbl.text = str(sim.formation_men(fi))

## the strength label rides the icon's bottom-right corner, camera-relative
## and lifted clear of the ground
func _position_cohort_labels() -> void:
	var s: float = cohort_symbols.material_override.get_shader_parameter("size_world")
	var cam_basis: Basis = $CameraRig/Camera3D.global_transform.basis
	var right: Vector3 = cam_basis.x
	var down: Vector3 = -cam_basis.y
	for fi in _labels:
		var lbl: Label3D = _labels[fi]
		if not lbl.visible:
			continue
		var a := sim.formation_anchor(fi)
		lbl.position = (
			Vector3(a.x, _height_at(a.x, a.y) + 22.0 + LBLIFT, a.y)
			+ right * (s * 0.5 + 8.0)
			+ down * (s * 0.5 + 4.0)
		)

## the strength-number label for a cohort — created lazily, one per cohort
func _label_for(fi: int) -> Label3D:
	if not _labels.has(fi):
		var l := Label3D.new()
		l.billboard = 1
		l.font_size = 96
		l.pixel_size = 0.28
		l.outline_size = 24
		l.outline_modulate = Color(0.0, 0.0, 0.0, 0.9)
		l.modulate = Color(1, 1, 1)
		cohort_labels.add_child(l)
		_labels[fi] = l
	return _labels[fi]

## the demo's HUD wiring: the strength line + the player cards ONLY — the
## watch scene's chrome (the TopBar pickers, the readout) stays hidden
func _wire_hud() -> void:
	$HUD/TopBar.visible = false
	$HUD/Help.visible = false

## pause / resume the stepping
func _toggle_play() -> void:
	set_paused(playing)

## the transport state — both the HUD button and the P key land here
func set_paused(paused: bool) -> void:
	playing = not paused

## Whether the stepping is paused.
func is_paused() -> bool:
	return not playing

## the 06_input hud.flash — a status line that clears itself
func flash(msg: String) -> void:
	$HUD/Flash.text = msg
	get_tree().create_timer(2.5).timeout.connect(func() -> void:
		$HUD/Flash.text = "")

## screen point → sim ground point: the camera ray vs the heightfield
func pick_ground(mp: Vector2) -> Variant:
	var cam: Camera3D = $CameraRig/Camera3D
	var origin := cam.project_ray_origin(mp)
	var dir := cam.project_ray_normal(mp)
	if absf(dir.y) < 1e-5 or dir.y > 0.0:
		return null
	var t := -origin.y / dir.y
	if t <= 0.0:
		return null
	for _i in 4:
		var p := origin + dir * t
		var h := _height_at(p.x, p.z)
		var t2 := t + (p.y - h) / -dir.y
		if absf(t2 - t) < 0.05:
			t = t2
			break
		t = t2
		if t <= 0.0:
			return null
	var q := origin + dir * t
	return Vector2(
		clampf(q.x, -380.0, float(sim.field_cols()) * 32.0 + 380.0),
		clampf(q.z, -380.0, float(sim.field_rows()) * 32.0 + 380.0)
	)

## a single fixed tick (stepping while paused)
func _step_once() -> void:
	sim.step()
	_update_checker()
	_update_members()
	_update_cohort_symbols()
