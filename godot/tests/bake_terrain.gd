## bake_terrain.gd
## Produces: the baked default-course meshes (assets/terrain_default.res,
## assets/water_default.res) so the editor shows the battlefield with no runtime code. Re-run via tools/bake_terrain.sh after terrain-math changes. Consumes: the chess_sim GDExtension (SimHost), mesh_builder.gd (preloaded — --script runs have no script class-name cache).
extends SceneTree

const MeshBuilderScript := preload("res://scripts/mesh_builder.gd")

## Bakes the default-course terrain/water meshes into assets/.
func _initialize() -> void:
	var sim := SimHost.new()
	root.add_child(sim)
	## the editor preview shows the walled showcase field — load it explicitly
	## (the scene default course is PARADE, a plain field)
	sim.load_course("GAP-WIDE", 1)
	var terrain_mesh := MeshBuilderScript.terrain_mesh(sim)
	var water_mesh := MeshBuilderScript.water_mesh(sim)
	## mesh-stats guard (the black-quad class): every terrain normal faces up
	## in Godot space, every vertex alpha is one of the JS flags {0, 2}
	var arr: Array = terrain_mesh.surface_get_arrays(0)
	var nrm: PackedVector3Array = arr[Mesh.ARRAY_NORMAL]
	var cols: PackedColorArray = arr[Mesh.ARRAY_COLOR]
	for n in nrm:
		if n.y < -0.001:
			push_error("down-facing terrain normal %s" % n)
			quit(1)
			return
	for c in cols:
		if not (is_equal_approx(c.a, 0.0) or is_equal_approx(c.a, 1.0)):
			push_error("terrain alpha not a flag: %f" % c.a)
			quit(1)
			return
	var err := ResourceSaver.save(terrain_mesh, "res://assets/terrain_default.res")
	if err != OK:
		push_error("terrain bake failed: %d" % err)
		quit(1)
		return
	if water_mesh != null:
		err = ResourceSaver.save(water_mesh, "res://assets/water_default.res")
		if err != OK:
			push_error("water bake failed: %d" % err)
			quit(1)
			return
	print("BAKE_OK terrain=%s water=%s normals=%d colors=%d" % [
		terrain_mesh.get_aabb().size, "none" if water_mesh == null else "saved",
		nrm.size(), cols.size()])
	quit(0)