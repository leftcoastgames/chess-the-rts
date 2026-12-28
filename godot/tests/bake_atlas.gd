## bake_atlas.gd — bakes the unit sprite atlas: one white-on-transparent glyph
## per roster cell (the ONE table's TYPES order — must match the bridge's
## formation_cells), from the prototype's embedded glyph font.  Rendering quirk: glyph pixels are only reachable through a real render pass — headless has a dummy renderer and there is no texture_get_image — so this runs WINDOWED and captures a SubViewport, one render frame per glyph. Consumes: assets/glyph_font.ttf (extract_font.mjs), sim-data TYPES order.
extends SceneTree

const CELL := 256
const FONT_SIZE := 192
## the visibility ruling (02d-tweaks-2): ~0.5 embolden fattens every stroke
## so the outline glyphs read at distance
const EMBOLDEN := 0.5
## sim-data TYPES order — the bridge's formation_cell() indexes the same array
## (plan 04 §2: the generals split — ♚ heavy king, ♕ light queen join)
const GLYPHS := "♙♟♗♝♘♞♖♜♔♚♕♛"

var _vp: SubViewport
var _label: Label
var _atlas: Image
var _state := -1 ## -1 boot, i = capturing glyph i, -2 abort

## Boots the font/viewport rig and requests the first glyph's render pass.
func _initialize() -> void:
	var base := FontFile.new()
	base.data = FileAccess.get_file_as_bytes("res://assets/glyph_font.ttf")
	## the embolden lives on the variation wrapper, not the raw FontFile
	var font := FontVariation.new()
	font.base_font = base
	font.variation_embolden = EMBOLDEN
	## ALWAYS a fresh atlas — blitting into a leftover png from a previous
	## bake (different CELL size) is exactly how the half-sprite bug happened
	_atlas = Image.create(CELL * GLYPHS.length(), CELL, false, Image.FORMAT_RGBA8)
	_vp = SubViewport.new()
	_vp.size = Vector2i(CELL * 2, CELL * 2)
	_vp.transparent_bg = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ONCE
	_label = Label.new()
	_label.add_theme_font_override("font", font)
	_label.add_theme_font_size_override("font_size", FONT_SIZE)
	_label.add_theme_color_override("font_color", Color(1, 1, 1))
	_vp.add_child(_label)
	root.add_child(_vp)

## The bake state machine: one render frame per glyph, capture when ready.
func _process(_delta: float) -> bool:
	match _state:
		-1:
			## boot: request the first glyph's render pass
			_render_glyph(0)
			_state = 0
		-2:
			print("ATLAS_ABORT")
			quit(1)
			return true
		_:
			var img := _vp.get_texture().get_image()
			if img == null or img.is_empty():
				return false ## the render pass hasn't landed yet
			_store_cell(_state, img)
			if _state + 1 >= GLYPHS.length():
				_finish()
				return true
			_render_glyph(_state + 1)
			_state += 1
	return false

## Puts one glyph in the viewport and requests its pass.
func _render_glyph(i: int) -> void:
	_label.text = GLYPHS[i]
	_vp.render_target_update_mode = SubViewport.UPDATE_ONCE

## trim transparent margins, whiten (the shader tints by army colour),
func _store_cell(i: int, full: Image) -> void:
	## scale to fit the cell keeping aspect, centre
	var minx := full.get_width()
	var miny := full.get_height()
	var maxx := 0
	var maxy := 0
	for y in full.get_height():
		for x in full.get_width():
			if full.get_pixel(x, y).a > 0.05:
				minx = mini(minx, x)
				maxx = maxi(maxx, x + 1)
				miny = mini(miny, y)
				maxy = maxi(maxy, y + 1)
	if maxx <= minx || maxy <= miny:
		push_error("glyph %d rendered empty" % i)
		_state = -2
		return
	## the trim must not touch the viewport bounds — a glyph clipped by the
	## render target means the font overflowed the capture (raise FONT_SIZE
	## room or shrink the embolden)
	if minx <= 0 || miny <= 0 || maxx >= full.get_width() || maxy >= full.get_height():
		push_error("glyph %d is clipped by the viewport (bbox %d,%d..%d,%d of %dx%d)" % [i, minx, miny, maxx, maxy, full.get_width(), full.get_height()])
		_state = -2
		return
	var gimg := full.get_region(Rect2i(minx, miny, maxx - minx, maxy - miny))
	var w := gimg.get_width()
	var h := gimg.get_height()
	var s: float = minf(float(CELL) / maxf(w, 1.0), float(CELL) / maxf(h, 1.0))
	s = minf(s, 2.0) ## small glyphs may upscale a little for presence
	var dw := maxi(int(w * s), 1)
	var dh := maxi(int(h * s), 1)
	gimg.resize(dw, dh, Image.INTERPOLATE_LANCZOS)
	var at := Vector2i((CELL - dw) / 2, (CELL - dh) / 2)
	var cell_img := Image.create(CELL, CELL, false, Image.FORMAT_RGBA8)
	for y in dh:
		for x in dw:
			var a := gimg.get_pixel(x, y).a
			cell_img.set_pixel(at.x + x, at.y + y, Color(1, 1, 1, a))
	_atlas.blit_rect(cell_img, Rect2i(0, 0, CELL, CELL), Vector2i(i * CELL, 0))
	var err := _atlas.save_png("res://assets/unit_atlas.png")
	if err != OK:
		push_error("atlas save failed: %d" % err)
		_state = -2
		return
	print("ATLAS_CELL %d size=%dx%d" % [i, dw, dh])

## per-cell alpha bounding-box guard: every glyph must sit inside its
func _finish() -> void:
	## cell (a blit into a stale atlas clips content — the half-sprite bug)
	for i in GLYPHS.length():
		var minx := CELL
		var miny := CELL
		var maxx := 0
		var maxy := 0
		var count := 0
		for y in CELL:
			for x in CELL:
				if _atlas.get_pixel(i * CELL + x, y).a > 0.05:
					minx = mini(minx, x)
					maxx = maxi(maxx, x + 1)
					miny = mini(miny, y)
					maxy = maxi(maxy, y + 1)
					count += 1
		if count < 20:
			push_error("atlas cell %d is nearly empty (%d px)" % [i, count])
			quit(1)
			return
		print("ATLAS_BBOX %d count=%d bbox=(%d,%d)..(%d,%d)" % [i, count, minx, miny, maxx, maxy])
	print("ATLAS_OK cells=%d size=%dx%d" % [GLYPHS.length(), _atlas.get_width(), _atlas.get_height()])
	quit(0)

