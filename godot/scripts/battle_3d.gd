## battle_3d.gd
## Produces: the 3D watch scene — builds the terrain/water meshes from the
## sim snapshot, drives the member MultiMesh, wires the HUD transport. Consumes: the chess_sim GDExtension (SimHost), hud.tscn, camera_rig.gd.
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
## the checker's zoom bands — 05_render.js: CELL_TILES [2, 4, 8] tiles per
## checker cell at the CONFIG ppu thresholds (mirrored presentation constants)
const CHECK_LOD_INDIVIDUAL := 1.0
const CHECK_LOD_COHORT := 0.42
const CELL_TILES := [2.0, 4.0, 8.0]
const COURSES := [
	"PARADE", "GAP-WIDE", "GAP-NARROW", "BOULDERS", "CHANNEL", "OPEN-RANKS",
	"OVERTAKE", "FRIEND-LINE", "CONVOY", "CROSS", "LINE-UP",
]
## SMOOTH first — the product's default march (D33); the rest are the reference exhibits
const STYLES := ["SMOOTH", "BASE", "SWARM", "GOVERNED", "YIELD", "DRILL", "GOVDRILL"]

@onready var terrain: MeshInstance3D = $Terrain
@onready var water: MeshInstance3D = $Water
@onready var members: MultiMeshInstance3D = $Members
@onready var cohort_symbols: MultiMeshInstance3D = $CohortSymbols
@onready var cohort_labels: Node3D = $CohortLabels
@onready var hud: CanvasLayer = $HUD
@onready var input: Node = $InputController

## the facing marks (02e-tweaks): a small flat chevron per man (and one per
## cohort at cohort LOD) laid on the ground, pointing where the cohort faces
var facing_marks: MultiMeshInstance3D
var cohort_facing: MultiMeshInstance3D

var sim: SimHost
var playing := true
var speed := 1.0
var acc := 0.0
var grid := Vector2i.ZERO
var heights := PackedFloat32Array()
var witnessed := false
var _flash_epoch := 0
var _hud_t := 0.0
var _band := 0 ## the global LOD band: 0 individual / 1 cohort (zoom-level toggle)
var _labels := {} ## fi -> Label3D (the strength numbers)
var _view_key := "" ## the tick|band|hover|selection key gating the per-man pass
var order_labels: Node3D ## the marching-orders explainer (D34)

## boot the demo course, build the meshes, wire the HUD transport
func _ready() -> void:
	sim = SimHost.new()
	add_child(sim)
	sim.reset(20261205)
	sim.set_style("SMOOTH") # the product default (D33) — matches the dial's first entry
	grid = sim.field_grid()
	heights = sim.field_heights()
	_build_terrain()
	_build_water()
	_setup_members()
	_wire_hud()
	_update_checker()
	order_labels = preload("res://scripts/order_labels.gd").new()
	order_labels.name = "OrderLabels"
	add_child(order_labels)

## fixed-timestep stepping at the chosen speed — the sim never sees a
func _process(delta: float) -> void:
	## variable dt; tick 30 prints the h1 witness (the smoke's grep) —
	## printed INSIDE the step loop so a lumpy frame that crosses several
	## ticks still witnesses the exact tick (a >= check would drift to 31+)
	if playing:
		acc += delta * speed
	while acc >= STEP:
		sim.step()
		acc -= STEP
		if not witnessed and sim.tick() == 30:
			witnessed = true
			print("HASH ", sim.position_hash())
	_update_checker()
	## the view reads are tick-gated (02d-tweaks-3): the sim only changes on
	## ticks — rebuild the per-man pass when the tick, the band, the hover,
	## the selection or the roster changes (02e: a merge/split must repaint
	## even while paused), not once per render frame
	var key := "%d|%d|%d|%s|%d" % [sim.tick(), _band, input.hovered, str(input.selected.keys()), sim.formation_count()]
	if key != _view_key:
		_view_key = key
		_update_members()
		_update_cohort_symbols()
	_position_cohort_labels()
	_update_readout()
	order_labels.update(sim) ## the marching-orders explainer (D34) — pose follows the camera every frame
	_hud_t += delta
	if _hud_t >= 0.25:
		_hud_t = 0.0
		## the 07_hud tick: army strength + the always-on cohort card table
		hud.set_strength(sim.army_member_count(0), sim.army_member_count(1), sim.ai_active(0))
		hud.refresh_cards(sim)

## the checker cell follows the camera zoom (05_render.js): pixels-per-world-
## unit from the viewport height and the rig's distance picks the LOD band —
## and the same ppu toggles the global unit band (02d-tweaks-3: all-or-
## nothing by zoom, ±0.05 hysteresis so it never flickers at the boundary)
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

## the facing-mark transform for a cohort at a point: laid flat on the
## ground, rotated so +X points along the cohort's facing, and standing GAP
## px IN FRONT of the point along that facing (D24 — under the sprite the
## mark read as a label, not a bearing; in front it reads like the
## movement-preview arrows it matches)
func _facing_mark_xform(x: float, y: float, facing: float, gap: float) -> Transform3D:
	var px := x + cos(facing) * gap
	var py := y + sin(facing) * gap
	return Transform3D(Basis(Vector3.UP, -facing), Vector3(px, _height_at(px, py) + 0.6, py))

## per frame: place every man on the terrain, tint by the cohort colour
func _update_members() -> void:
	## (the D21 hue-range jitter) and the cohesion curve, hide men when the
	## global zoom band is COHORT (the symbol carries the display)
	var pts := sim.member_positions()
	var vels := sim.member_velocities()
	var armies := sim.member_armies()
	var cohs := sim.member_cohesion()
	var fids := sim.member_formations()
	var cells := sim.member_cells()
	var cids := sim.member_color_ids()
	var facings: Array = []
	for fi in sim.formation_count():
		facings.append(sim.formation_facing(fi))
	var sel: Dictionary = input.selected
	var mm := members.multimesh
	var fm: MultiMesh = facing_marks.multimesh
	## D24: the per-man marks ride only the formation's OUTER EDGE (front
	## rank, both flanks, rear rank) — every man carried one and the ranks
	## read as a solid field of arrows, not a bearing
	var slots := sim.member_slots()
	var files := PackedInt32Array()
	var mens := PackedInt32Array()
	for fi in sim.formation_count():
		files.append(sim.formation_files(fi))
		mens.append(sim.formation_men(fi))
	for i in pts.size():
		var fi: int = fids[i]
		var p := pts[i]
		var t := Transform3D(Basis.IDENTITY, Vector3(p.x, _height_at(p.x, p.y) + 9.0, p.y))
		if _band == 1:
			## the cohort symbol carries the display — hide the men and their
			## ground marks (the cohort's chevron takes over)
			mm.set_instance_transform(i, Transform3D(Basis.IDENTITY.scaled(Vector3.ZERO), Vector3.ZERO))
			mm.set_instance_color(i, Color(0.0, 0.0, 0.0, 0.0))
			mm.set_instance_custom_data(i, Color(0.0, 0.0, 0.0, 0.0))
			fm.set_instance_transform(i, Transform3D(Basis.IDENTITY.scaled(Vector3.ZERO), Vector3.ZERO))
			continue
		mm.set_instance_transform(i, t)
		var base: Color = Palette.cohort_color(armies[i], cids[i])
		var lit: float = Palette.lit_for(cohs[i])
		var col := Color(base.r, base.g, base.b, lit)
		if sel.has(fi):
			col = col.lerp(Color(1.0, 1.0, 1.0, lit), 0.45)
		elif fi == input.hovered:
			col = col.lerp(Color(1.0, 1.0, 1.0, lit), 0.25)
		mm.set_instance_color(i, col)
		## the unit sprite: the atlas cell of the man's cohort's dominant type
		mm.set_instance_custom_data(i, Color(float(cells[i]), 0.0, 0.0, 0.0))
		## the facing mark: in front of the man, on the formation's edge
		var on_edge := true
		var s: int = slots[i]
		if s >= 0:
			var nfiles: int = maxi(files[fi], 1)
			var rank := s / nfiles
			var file := s % nfiles
			var nranks := ceili(float(mens[fi]) / float(nfiles))
			on_edge = rank == 0 or rank == nranks - 1 or file == 0 or file == nfiles - 1
		if on_edge:
			## D26: a man faces where he walks — his velocity while moving,
			## the formation's facing once he stands (the baseline has no
			## body pivot; the ranks dress by walking, not wheeling)
			var v := vels[i]
			var mf: float = facings[fi]
			if v.length_squared() > 4.0:
				mf = atan2(v.y, v.x)
			fm.set_instance_transform(i, _facing_mark_xform(p.x, p.y, mf, 14.0))
			fm.set_instance_color(i, Color(0.93, 0.93, 0.88))
		else:
			fm.set_instance_transform(i, Transform3D(Basis.IDENTITY.scaled(Vector3.ZERO), Vector3.ZERO))

## cohort-LOD cohorts draw ONE symbol at their centroid — the dominant
func _update_cohort_symbols() -> void:
	## unit's glyph, darkened by low cohesion — with the strength number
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
			## the cohort's facing chevron on the ground, in front of the
			## symbol (D24 — same bearing law as the per-man marks)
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
## and lifted clear of the ground (the label's origin is its centre — at
## shallow pitches a corner-offset alone dips the digits under the terrain)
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

## populate the pickers and connect the transport signals
func _wire_hud() -> void:
	var pick: OptionButton = $HUD/TopBar/CoursePick
	for c in COURSES:
		pick.add_item(c)
	pick.add_separator()
	## the trial ladder straight from the engine (D34r): trial_ids() is the ONE
	## list — the hand-copied const had gone stale and the D28+ trials
	## (DEFILE-CLOSE/FILE/CANT, the turn trio, PASSAGE-SIDLE) were never
	## selectable
	for t_id in sim.trial_ids():
		pick.add_item(String(t_id))
	pick.add_separator()
	## the battle scenarios (D45): battle_ids() is the engine's list — the
	## wide field with both sides' AI armed (the simple march, the random battle)
	for b_id in sim.battle_ids():
		pick.add_item(String(b_id))
	pick.select(0)
	var lvl: OptionButton = $HUD/TopBar/LevelPick
	for l in [1, 2, 3, 4]:
		lvl.add_item("level %d" % l)
	lvl.select(0)
	var sty: OptionButton = $HUD/TopBar/StylePick
	for s in STYLES:
		sty.add_item(s)
	sty.select(0)
	$HUD/TopBar/PlayPause.pressed.connect(_toggle_play)
	$HUD/TopBar/Step.pressed.connect(_step_once)
	$HUD/TopBar/Speed.item_selected.connect(_set_speed)
	for s in [0.5, 1.0, 2.0, 4.0]:
		$HUD/TopBar/Speed.add_item(str(s) + "x")
	$HUD/TopBar/Speed.select(1)
	pick.item_selected.connect(_load)
	lvl.item_selected.connect(_load)
	sty.item_selected.connect(_set_style)

## pause / resume the stepping
func _toggle_play() -> void:
	set_paused(playing)

## the transport state — both the HUD button and the P key land here, so
func set_paused(paused: bool) -> void:
	## they can never disagree about the button label
	playing = not paused
	$HUD/TopBar/PlayPause.text = "▶" if paused else "⏸"

## Whether the stepping is paused.
func is_paused() -> bool:
	return not playing

## the 06_input hud.flash — a status line that clears itself
func flash(msg: String) -> void:
	$HUD/Flash.text = msg
	_flash_epoch += 1
	var epoch := _flash_epoch
	get_tree().create_timer(2.5).timeout.connect(func() -> void:
		if _flash_epoch == epoch:
			$HUD/Flash.text = "")

## screen point → sim ground point: the camera ray vs the heightfield,
func pick_ground(mp: Vector2) -> Variant:
	## plane-intersect seeded then refined against _height_at (04_world's
	## pickGround at watch scope).  Returns the sim coords as Vector2 (x, y)
	## — the height is decoration and stays out of the type (a Vector3 here
	## once crashed every Space press) — or null.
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
	_update_readout()

## the speed multiplier for the fixed-step accumulator
func _set_speed(idx: int) -> void:
	speed = [0.5, 1.0, 2.0, 4.0][idx]

## switch course/level: reload the sim and rebuild the meshes.  A trial id
## (behind the separator) loads through load_trial — the D27 ladder's own
## settle pass included.
func _load(_idx: int) -> void:
	var course: String = $HUD/TopBar/CoursePick.get_item_text($HUD/TopBar/CoursePick.selected)
	var level: int = $HUD/TopBar/LevelPick.selected + 1
	var sty: String = $HUD/TopBar/StylePick.get_item_text($HUD/TopBar/StylePick.selected)
	## a pick routes by its SECTION: 0 courses, 1 the trial ladder (behind the
	## first separator, D34r), 2 the battle scenarios (behind the second, D45)
	var pick: OptionButton = $HUD/TopBar/CoursePick
	var section := 0
	for k in pick.selected:
		if pick.is_item_separator(k):
			section += 1
	if section == 2:
		sim.load_battle(course)
	elif section == 1:
		sim.load_trial(course, level)
	else:
		sim.load_course(course, level)
	if not sty.is_empty():
		sim.set_style(sty)
	grid = sim.field_grid()
	heights = sim.field_heights()
	_build_terrain()
	_build_water()
	_setup_members()
	_update_members()
	## D36: the label pools key on formation indices — a course swap
	## reshuffles the roster and ghosts would linger past the new count
	order_labels.reset()
	for lbl in _labels.values():
		lbl.queue_free()
	_labels.clear()

## the style dial: re-apply to the live battle (the dial never reloads the
## course — the style is per-battle state, switchable mid-run)
func _set_style(_idx: int) -> void:
	var sty: String = $HUD/TopBar/StylePick.get_item_text($HUD/TopBar/StylePick.selected)
	if sty.is_empty():
		return
	sim.set_style(sty)
	flash("style " + sty)

## the live readout: tick, men, formations, mean slot deviation
func _update_readout() -> void:
	$HUD/TopBar/Readout.text = "t=%d  men=%d  mean_dev=%.1f px" % [
		sim.tick(), sim.member_count(), sim.mean_slot_dev()
	]
