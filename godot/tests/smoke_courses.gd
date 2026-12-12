## smoke_courses.gd
## Produces: the headless verification tier for the editor path — loads every
## course × level through the same SimHost calls the 3D scene uses, steps 60 ticks each, then proves the camera rig is fps-independent (advance() at 30 fps vs 144 fps over the same held keys must land the same pose). Consumes: the chess_sim GDExtension (SimHost), camera_rig.gd.
extends SceneTree

const MeshBuilderScript := preload("res://scripts/mesh_builder.gd")
const CameraRigScript := preload("res://scripts/camera_rig.gd")
const COURSES := [
	"PARADE",
	"GAP-WIDE", "GAP-NARROW", "BOULDERS", "CHANNEL", "OPEN-RANKS",
	"OVERTAKE", "FRIEND-LINE", "CONVOY", "CROSS", "LINE-UP",
]

## Loads every course × level through the scene's SimHost path.
func _initialize() -> void:
	var sim := SimHost.new()
	root.add_child(sim)
	for course in COURSES:
		for level in [1, 2, 3]:
			sim.reset(20261205)
			sim.load_course(course, level)
			for i in 60:
				sim.step()
			var n := sim.member_count()
			if n <= 0:
				push_error("course %s L%d mustered nobody" % [course, level])
				quit(1)
				return
			# the same mesh build the scene does — exercises the arrays
			var terrain := MeshBuilderScript.terrain_mesh(sim)
			var water := MeshBuilderScript.water_mesh(sim)
			if terrain == null or terrain.get_surface_count() == 0:
				push_error("course %s L%d built no terrain" % [course, level])
				quit(1)
				return
			print("course %s L%d OK (%d men, water=%s)" % [
				course, level, n, "yes" if water != null else "no"])
	if not _camera_fps_ok():
		push_error("the camera rig is not fps-independent")
		quit(1)
		return
	print("SMOKE_COURSES_OK")
	quit(0)

## The D18 check: 30 fps vs 144 fps holds must land the same pose.
## two rigs hold E for 2 simulated seconds — at 30 fps and at 144 fps —
func _camera_fps_ok() -> bool:
	## and must end with the same yaw (the 1−e^(−k·dt) composition law).
	## The camera children need explicit names — the rig's _ready does
	## `$Camera3D`, and programmatic nodes get auto-names otherwise.
	var a: Node3D = CameraRigScript.new()
	var cam_a := Camera3D.new()
	cam_a.name = "Camera3D"
	a.add_child(cam_a)
	root.add_child(a)
	for i in 60:
		a.advance(1.0 / 30.0, {"e": true})
	var b: Node3D = CameraRigScript.new()
	var cam_b := Camera3D.new()
	cam_b.name = "Camera3D"
	b.add_child(cam_b)
	root.add_child(b)
	for i in 288:
		b.advance(1.0 / 144.0, {"e": true})
	var ok := absf(a.yaw - b.yaw) < 1e-6 and absf(a.dist - b.dist) < 1e-6
	print("camera fps check: yaw %.9f vs %.9f → %s" % [a.yaw, b.yaw,
		"MATCH" if ok else "DIVERGE"])
	a.queue_free()
	b.queue_free()
	return ok