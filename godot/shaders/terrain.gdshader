shader_type spatial;
render_mode unshaded, cull_disabled;

// 05_render.js FRAG_TERRAIN, adapted from its z-up world to Godot's y-up:
// field tiles (vertex alpha < 0.5) are flat colour + the zoom-scaled
// checkerboard; apron tiles (alpha = 2) take the one flat sun — never Godot's
// scene lights, so the ground reads exactly like the prototype's.
uniform float cell = 64.0; // TILE px · CELL_TILES[band], set per frame by battle_3d
uniform vec3 sun = vec3(-0.48, 0.80, -0.36); // 04_world LIGHT, mapped y-up

varying vec3 v_world;
varying vec3 v_nrm;

void vertex() {
	v_world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	v_nrm = (MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz;
}

void fragment() {
	vec3 col = COLOR.rgb;
	if (COLOR.a < 0.5) {
		// checkerboard in cells that scale with the zoom (same LOD as the units)
		vec2 g = floor(v_world.xz / cell);
		col *= 1.0 + (mod(g.x + g.y, 2.0) - 0.5) * 0.18;
	} else {
		// one sun, flat per polygon (the apron outside the field is lit but plain)
		col *= 0.55 + 0.5 * max(0.0, dot(normalize(v_nrm), sun));
	}
	ALBEDO = col;
}
