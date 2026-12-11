## mesh_builder.gd
## Produces: static ArrayMesh builders shared by the 3D scene and the
## terrain baker — one source of truth for the sim→mesh transformation.
## Consumes: the chess_sim GDExtension (SimHost).
class_name MeshBuilder

## the terrain ArrayMesh straight from the sim arrays (vertex colours)
static func terrain_mesh(sim: SimHost) -> ArrayMesh:
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = sim.terrain_positions()
	arr[Mesh.ARRAY_NORMAL] = sim.terrain_normals()
	arr[Mesh.ARRAY_COLOR] = sim.terrain_colors()
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return mesh

## the water decal at sea level — null when the course paints no lakes
static func water_mesh(sim: SimHost) -> ArrayMesh:
	var pos := sim.water_positions()
	if pos.is_empty():
		return null
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = pos
	arr[Mesh.ARRAY_COLOR] = sim.water_colors()
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return mesh