shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_opaque;

// world-upright billboards: the quad's basis is the view-space axes scaled
// by SIZE_WORLD world units — so the disc is a real object standing at the
// instance position: it scales with zoom, stays upright, never slides
// off-axis. The instance COLOR carries the army tint (rgb) and the cohort
// cohesion (a) — 05_render's BRIGHT_MIN brightening mixes from it.
uniform float size_world = 18.0;
uniform float bright_min : hint_range(0.0, 1.0) = 0.42;

void vertex() {
	mat4 mv = VIEW_MATRIX * MODEL_MATRIX;  // correct position in view space
	mv[0] = vec4(size_world, 0.0, 0.0, 0.0);  // view-space right  × size
	mv[1] = vec4(0.0, size_world, 0.0, 0.0);  // view-space up    × size
	mv[2] = vec4(0.0, 0.0, size_world, 0.0);  // toward the camera
	MODELVIEW_MATRIX = mv;
}

void fragment() {
	vec2 c = UV * 2.0 - 1.0;
	float r = length(c);
	if (r > 1.0) {
		discard;
	}
	float lit = mix(bright_min, 1.0, COLOR.a);
	ALBEDO = COLOR.rgb * lit;
	ALPHA = smoothstep(1.0, 0.55, r);
}