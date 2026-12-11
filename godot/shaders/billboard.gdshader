shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_opaque;

// world-upright billboards: the quad turns to face the camera around the
// vertical axis only (the men stay standing), sized in px like 05_render.
// The instance COLOR carries the army tint (rgb) and the cohort cohesion
// (a) — 05_render's BRIGHT_MIN brightening mixes from it.
uniform float size_px = 9.0;
uniform float bright_min : hint_range(0.0, 1.0) = 0.42;

void vertex() {
	MODELVIEW_MATRIX = VIEW_MATRIX * mat4(
		vec4(normalize(MODELVIEW_MATRIX[0].xyz), 0.0),
		vec4(0.0, 1.0, 0.0, 0.0),
		vec4(normalize(MODELVIEW_MATRIX[2].xyz), 0.0),
		MODELVIEW_MATRIX[3]);
	MODELVIEW_MATRIX[0].xyz *= size_px;
	MODELVIEW_MATRIX[1].xyz *= size_px;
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