## bake_terrain.gd
## Produces: the baked default-course meshes (assets/terrain_default.res,
## assets/water_default.res) so the editor shows the battlefield with no
## runtime code. Re-run via tools/bake_terrain.sh after terrain-math changes.
## Consumes: the chess_sim GDExtension (SimHost), mesh_builder.gd (preloaded —
## --script runs have no script class-name cache).
extends SceneTree

const MeshBuilderScript := preload("res://scripts/mesh_builder.gd")

func _initialize() -> void:
	var sim := SimHost.new()
	root.add_child(sim)
	sim.reset(20261205)
	var terrain_mesh := MeshBuilderScript.terrain_mesh(sim)
	var water_mesh := MeshBuilderScript.water_mesh(sim)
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
	print("BAKE_OK terrain=%s water=%s" % [
		terrain_mesh.get_aabb().size, "none" if water_mesh == null else "saved"])
	quit(0)