shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_opaque;

// world-upright billboards: the quad's basis is the view-space axes scaled
// by SIZE_WORLD world units — so the piece is a real object standing at the
// instance position: it scales with zoom, stays upright, never slides
// off-axis.  The glyph comes from the baked atlas cell in INSTANCE_CUSTOM.x
// (per-instance, the formation's dominant type — sim-data TYPES order); the
// instance COLOR carries the army tint (rgb) and the cohort cohesion (a) —
// 05_render's BRIGHT_MIN brightening mixes from it.
uniform sampler2D atlas : source_color, filter_linear_mipmap, repeat_disable;
uniform float size_world = 18.0;
uniform float atlas_cells = 10.0;
uniform float scissor : hint_range(0.0, 1.0) = 0.5;

void vertex() {
	mat4 mv = VIEW_MATRIX * MODEL_MATRIX;  // correct position in view space
	mv[0] = vec4(size_world, 0.0, 0.0, 0.0);  // view-space right  × size
	mv[1] = vec4(0.0, size_world, 0.0, 0.0);  // view-space up    × size
	mv[2] = vec4(0.0, 0.0, size_world, 0.0);  // toward the camera
	MODELVIEW_MATRIX = mv;
	UV = vec2((INSTANCE_CUSTOM.x + UV.x) / atlas_cells, UV.y);
}

void fragment() {
	vec4 tex = texture(atlas, UV);
	// writing the threshold switches the material to scissor mode — the 4.7
	// spelling (there is no alpha_scissor render_mode; the editor caught it)
	ALPHA_SCISSOR_THRESHOLD = scissor;
	ALPHA = tex.a;
	// the lit factor arrives finished in COLOR.a (Palette.lit_for — the
	// cohesion curve is a view law, computed once per man in GDScript)
	ALBEDO = COLOR.rgb * COLOR.a;
}
