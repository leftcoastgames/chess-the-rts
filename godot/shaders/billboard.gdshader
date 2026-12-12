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
uniform vec3 outline_color : source_color = vec3(0.05, 0.05, 0.07);
uniform float outline_px = 6.0; // the sticker's edge, in atlas texels

varying float v_cell; // the atlas cell, read in vertex (INSTANCE_CUSTOM is vertex-only)

void vertex() {
	mat4 mv = VIEW_MATRIX * MODEL_MATRIX;  // correct position in view space
	mv[0] = vec4(size_world, 0.0, 0.0, 0.0);  // view-space right  × size
	mv[1] = vec4(0.0, size_world, 0.0, 0.0);  // view-space up    × size
	mv[2] = vec4(0.0, 0.0, size_world, 0.0);  // toward the camera
	MODELVIEW_MATRIX = mv;
	v_cell = floor(INSTANCE_CUSTOM.x);
	UV = vec2((INSTANCE_CUSTOM.x + UV.x) / atlas_cells, UV.y);
}

void fragment() {
	vec4 tex = texture(atlas, UV);
	// the sticker outline (D23): sample the atlas alpha in an 8-tap ring one
	// outline_px out — where the ring is opaque but the centre is not, draw
	// the dark edge.  The ring is clamped inside the atlas cell so a
	// neighbour's glyph never bleeds into the outline.
	vec2 texel = vec2(1.0 / (atlas_cells * 256.0), 1.0 / 256.0);
	float cell = v_cell;
	vec2 lo = vec2(cell / atlas_cells + texel.x, texel.y);
	vec2 hi = vec2((cell + 1.0) / atlas_cells - texel.x, 1.0 - texel.y);
	float ring = tex.a;
	ring = max(ring, texture(atlas, clamp(UV + vec2(outline_px, 0.0) * texel, lo, hi)).a);
	ring = max(ring, texture(atlas, clamp(UV + vec2(-outline_px, 0.0) * texel, lo, hi)).a);
	ring = max(ring, texture(atlas, clamp(UV + vec2(0.0, outline_px) * texel, lo, hi)).a);
	ring = max(ring, texture(atlas, clamp(UV + vec2(0.0, -outline_px) * texel, lo, hi)).a);
	ring = max(ring, texture(atlas, clamp(UV + vec2(outline_px, outline_px) * texel, lo, hi)).a);
	ring = max(ring, texture(atlas, clamp(UV + vec2(-outline_px, outline_px) * texel, lo, hi)).a);
	ring = max(ring, texture(atlas, clamp(UV + vec2(outline_px, -outline_px) * texel, lo, hi)).a);
	ring = max(ring, texture(atlas, clamp(UV + vec2(-outline_px, -outline_px) * texel, lo, hi)).a);
	// writing the threshold switches the material to scissor mode — the 4.7
	// spelling (there is no alpha_scissor render_mode; the editor caught it)
	ALPHA_SCISSOR_THRESHOLD = scissor;
	ALPHA = max(tex.a, ring);
	float solid = step(scissor, tex.a);
	float rim = step(scissor, ring) * (1.0 - solid);
	// the lit factor arrives finished in COLOR.a (Palette.lit_for — the
	// cohesion curve is a view law, computed once per man in GDScript)
	ALBEDO = mix(COLOR.rgb * COLOR.a, outline_color, rim);
}
