## battle_3d.gd
## Produces: the 3D watch scene — builds the terrain/water meshes from the
## sim snapshot, drives the member MultiMesh, wires the HUD transport.
## Consumes: the chess_sim GDExtension (SimHost), hud.tscn, camera_rig.gd.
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
const TILE_COLORS := {
	0: Color(0.47, 0.43, 0.29),
	1: Color(0.34, 0.50, 0.27),
	2: Color(0.62, 0.51, 0.31),
	3: Color(0.55, 0.55, 0.53),
	4: Color(0.27, 0.39, 0.47),
}
const ARMY_COLORS := [Color(0.886, 0.231, 0.231), Color(0.302, 0.471, 0.910)]
const BRIGHT_MIN := 0.42
## the checker's zoom bands — 05_render.js: CELL_TILES [2, 4, 8] tiles per
## checker cell at the CONFIG ppu thresholds (mirrored presentation constants)
const LOD_INDIVIDUAL := 1.0
const LOD_COHORT := 0.42
const CELL_TILES := [2.0, 4.0, 8.0]
const COURSES := [
	"PARADE", "GAP-WIDE", "GAP-NARROW", "BOULDERS", "CHANNEL", "OPEN-RANKS",
	"OVERTAKE", "FRIEND-LINE", "CONVOY", "CROSS",
]

@onready var terrain: MeshInstance3D = $Terrain
@onready var water: MeshInstance3D = $Water
@onready var members: MultiMeshInstance3D = $Members
@onready var hud: CanvasLayer = $HUD
@onready var input: Node = $InputController

var sim: SimHost
var playing := true
var speed := 1.0
var acc := 0.0
var grid := Vector2i.ZERO
var heights := PackedFloat32Array()
var witnessed := false
var _flash_epoch := 0
var _hud_t := 0.0

func _ready() -> void:
	## boot the demo course, build the meshes, wire the HUD transport
	sim = SimHost.new()
	add_child(sim)
	sim.reset(20261205)
	grid = sim.field_grid()
	heights = sim.field_heights()
	_build_terrain()
	_build_water()
	_setup_members()
	_wire_hud()
	_update_checker()

func _process(delta: float) -> void:
	## fixed-timestep stepping at the chosen speed — the sim never sees a
	## variable dt; tick 30 prints the h1 witness (the smoke's grep)
	if playing:
		acc += delta * speed
	while acc >= STEP:
		sim.step()
		acc -= STEP
	if not witnessed and sim.tick() >= 30:
		witnessed = true
		print("HASH ", sim.position_hash())
	_update_members()
	_update_checker()
	_update_readout()
	_hud_t += delta
	if _hud_t >= 0.25:
		_hud_t = 0.0
		## the 07_hud tick: army strength + the always-on cohort card table
		hud.set_strength(sim.army_member_count(0), sim.army_member_count(1))
		hud.refresh_cards(sim)

## the checker cell follows the camera zoom (05_render.js): pixels-per-world-
## unit from the viewport height and the rig's distance picks the LOD band
func _update_checker() -> void:
	var cam: Camera3D = $CameraRig/Camera3D
	var vp_h := float(get_viewport().get_visible_rect().size.y)
	var ppu := vp_h / (2.0 * maxf($CameraRig.dist, 1.0) * tan(deg_to_rad(cam.fov) * 0.5))
	var band := 2
	if ppu >= LOD_INDIVIDUAL:
		band = 0
	elif ppu >= LOD_COHORT:
		band = 1
	var mat: ShaderMaterial = terrain.material_override
	mat.set_shader_parameter("cell", TILE_PX * CELL_TILES[band])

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

func _build_terrain() -> void:
	## the terrain ArrayMesh straight from the sim arrays (vertex colours)
	terrain.mesh = MeshBuilder.terrain_mesh(sim)

func _build_water() -> void:
	## the water decal at sea level — null mesh when the course has no lakes
	water.mesh = MeshBuilder.water_mesh(sim)

func _setup_members() -> void:
	## one instance per man; transforms and colours land in _update_members
	members.multimesh.instance_count = sim.member_count()

func _update_members() -> void:
	## per frame: place every man on the terrain, tint by army and cohesion,
	## whitening selected and hovered cohorts (05_render's selection read)
	var pts := sim.member_positions()
	var armies := sim.member_armies()
	var cohs := sim.member_cohesion()
	var fids := sim.member_formations()
	var cells := sim.member_cells()
	var sel: Dictionary = input.selected
	var mm := members.multimesh
	for i in pts.size():
		var p := pts[i]
		var t := Transform3D(Basis.IDENTITY, Vector3(p.x, _height_at(p.x, p.y) + 9.0, p.y))
		mm.set_instance_transform(i, t)
		var base: Color = ARMY_COLORS[armies[i]] if armies[i] < ARMY_COLORS.size() else ARMY_COLORS[0]
		var coh := clampf(cohs[i], 0.0, 1.0)
		var lit := BRIGHT_MIN + (1.0 - BRIGHT_MIN) * coh
		var col := Color(base.r * lit, base.g * lit, base.b * lit)
		if sel.has(fids[i]):
			col = col.lerp(Color(1.0, 1.0, 1.0), 0.45)
		elif fids[i] == input.hovered:
			col = col.lerp(Color(1.0, 1.0, 1.0), 0.25)
		mm.set_instance_color(i, col)
		## the unit sprite: the atlas cell of the man's cohort's dominant type
		mm.set_instance_custom_data(i, Color(float(cells[i]), 0.0, 0.0, 0.0))

func _wire_hud() -> void:
	## populate the pickers and connect the transport signals
	var pick: OptionButton = $HUD/TopBar/CoursePick
	for c in COURSES:
		pick.add_item(c)
	pick.select(0)
	var lvl: OptionButton = $HUD/TopBar/LevelPick
	for l in [1, 2, 3]:
		lvl.add_item("level %d" % l)
	lvl.select(0)
	$HUD/TopBar/PlayPause.pressed.connect(_toggle_play)
	$HUD/TopBar/Step.pressed.connect(_step_once)
	$HUD/TopBar/Speed.item_selected.connect(_set_speed)
	for s in [0.5, 1.0, 2.0, 4.0]:
		$HUD/TopBar/Speed.add_item(str(s) + "x")
	$HUD/TopBar/Speed.select(1)
	pick.item_selected.connect(_load)
	lvl.item_selected.connect(_load)

func _toggle_play() -> void:
	## pause / resume the stepping
	set_paused(playing)

func set_paused(paused: bool) -> void:
	## the transport state — both the HUD button and the P key land here, so
	## they can never disagree about the button label
	playing = not paused
	$HUD/TopBar/PlayPause.text = "▶" if paused else "⏸"

func is_paused() -> bool:
	return not playing

func flash(msg: String) -> void:
	## the 06_input hud.flash — a status line that clears itself
	$HUD/Flash.text = msg
	_flash_epoch += 1
	var epoch := _flash_epoch
	get_tree().create_timer(2.5).timeout.connect(func() -> void:
		if _flash_epoch == epoch:
			$HUD/Flash.text = "")

func pick_ground(mp: Vector2) -> Variant:
	## screen point → sim ground point: the camera ray vs the heightfield,
	## plane-intersect seeded then refined against _height_at (04_world's
	## pickGround at watch scope).  Returns Vector3(x, h, z) or null.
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
	return Vector3(clampf(q.x, -380.0, 2780.0), 0.0, clampf(q.z, -380.0, 1980.0))

func _step_once() -> void:
	## a single fixed tick (stepping while paused)
	sim.step()
	_update_members()
	_update_readout()

func _set_speed(idx: int) -> void:
	## the speed multiplier for the fixed-step accumulator
	speed = [0.5, 1.0, 2.0, 4.0][idx]

func _load(_idx: int) -> void:
	## switch course/level: reload the sim and rebuild the meshes
	var course: String = $HUD/TopBar/CoursePick.get_item_text($HUD/TopBar/CoursePick.selected)
	var level: int = $HUD/TopBar/LevelPick.selected + 1
	sim.load_course(course, level)
	grid = sim.field_grid()
	heights = sim.field_heights()
	_build_terrain()
	_build_water()
	_setup_members()
	_update_members()

func _update_readout() -> void:
	## the live readout: tick, men, formations, mean slot deviation
	$HUD/TopBar/Readout.text = "t=%d  men=%d  mean_dev=%.1f px" % [
		sim.tick(), sim.member_count(), sim.mean_slot_dev()
	]
