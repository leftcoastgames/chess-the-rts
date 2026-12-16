## hud.gd
## Produces: the HUD view — the strength line, the always-visible cohort card
## table (playing-card cards: DF name, the dominant type's sprite, men, the colored state line, labeled PRESSURE/COHESION bars — one card per cohort, hover highlights that cohort on the field), the help overlay. Display-only: reads the sim through the bridge, never writes it. Consumes: battle_3d.gd pushes (sim + selection, throttled 0.25 s — the 07_hud tick), card.tscn, InputController (the hover link).
extends CanvasLayer

const STATE_LABEL := ["STEADY", "WAVERING", "ROUTING"]
const STATE_COLOR := [
	Color(0.561, 0.851, 0.561), ## steady — green
	Color(1.0, 0.722, 0.302), ## wavering — amber
	Color(1.0, 0.357, 0.302), ## routing — red
]
const ATLAS := preload("res://assets/unit_atlas.png")
const CELL_PX := 256.0
const CARD_SCENE := preload("res://scenes/card.tscn")

var _cards := {} ## fi -> card node
var _card_key := ""

@onready var cards_box: HBoxContainer = $Cards
@onready var strength: Label = $Strength
@onready var help: CenterContainer = $Help
@onready var ctrl: Node = get_parent().get_node("InputController")

## the at-a-glance army read (07_hud tick: ♙ red / ♟ blue)
func set_strength(r: int, b: int) -> void:
	strength.text = "♙ %d   ♟ %d" % [r, b]

## one card per live cohort, ALWAYS visible (the 02d-tweaks table); the JS
func refresh_cards(sim: SimHost) -> void:
	## card-key trick keeps rebuilds to membership changes (fi:men).  Cohorts
	## merged away in 02e stay dead: `formation_alive` skips them.
	var fns: Array = []
	for fi in sim.formation_count():
		if sim.formation_alive(fi):
			fns.append(fi)
	var parts: PackedStringArray = []
	for fi in fns:
		parts.append("%d:%d" % [fi, sim.formation_men(fi)])
	var key := ",".join(parts)
	if key != _card_key:
		_card_key = key
		for c in cards_box.get_children():
			c.queue_free()
		_cards.clear()
		for fi in fns:
			var card: PanelContainer = CARD_SCENE.instantiate()
			cards_box.add_child(card)
			_style_card(card, sim.formation_army(fi))
			## hover a card → its cohort lights up on the field
			card.mouse_entered.connect(ctrl.set_hover.bind(fi))
			card.mouse_exited.connect(ctrl.set_hover.bind(-1))
			## D34: click a card → that cohort selects (the mirror of clicking
			## it on the field; shift/ctrl toggles it in or out of the selection)
			card.gui_input.connect(_on_card_input.bind(fi))
			_cards[fi] = card
	for fi in _cards:
		_update_card(_cards[fi], sim, fi)

## Live card count (the smoke asserts it).
func card_count() -> int:
	return _cards.size()

## D34: the card's gui_input — a left press selects that cohort (shift/ctrl
## toggles it in or out of the selection), exactly the field-click semantics.
func _on_card_input(event: InputEvent, fi: int) -> void:
	if event is InputEventMouseButton and event.pressed \
			and event.button_index == MOUSE_BUTTON_LEFT:
		if event.shift_pressed or event.ctrl_pressed:
			if ctrl.selected.has(fi):
				ctrl.selected.erase(fi)
			else:
				ctrl.selected[fi] = true
		else:
			ctrl.select_only(fi)

## D34: the click path the smoke drives — the same selection the gui_input
## handler runs, without synthesizing a mouse event.
func click_card(fi: int) -> void:
	ctrl.select_only(fi)

## D34: whether the card for fi is carrying the hover highlight (the field
## hover sets ctrl.hovered; the mirror of the card hover lighting the field).
func card_is_highlighted(fi: int) -> bool:
	return ctrl.hovered == fi and _cards.has(fi)

## Flips the help overlay.
func toggle_help() -> void:
	help.visible = not help.visible

## the army base hue (the border) and the per-cohort jittered colour
## (the sprite tint) — D21: the hue range makes neighbours read apart
func _style_card(card: PanelContainer, army: int) -> void:
	var sb: StyleBoxFlat = card.get_theme_stylebox("panel").duplicate()
	sb.border_color = Palette.ARMY[army % Palette.ARMY.size()]
	card.add_theme_stylebox_override("panel", sb)

## Refreshes one card's sprite, counts, state line and bars.
func _update_card(card: PanelContainer, sim: SimHost, fi: int) -> void:
	var tint: Color = Palette.cohort_color(sim.formation_army(fi), sim.formation_color_id(fi))
	## D34: the card brightens while the mouse hovers its cohort — either
	## direction (the card itself, or the field under the cursor)
	card.self_modulate = Color(1.28, 1.28, 1.28) if ctrl.hovered == fi else Color.WHITE
	## the big sprite: the dominant type's atlas cell, army-tinted
	var at := AtlasTexture.new()
	at.atlas = ATLAS
	at.region = Rect2(float(sim.formation_cell(fi)) * CELL_PX, 0.0, CELL_PX, CELL_PX)
	var sprite: TextureRect = card.get_node("V/Sprite")
	sprite.texture = at
	sprite.self_modulate = tint
	card.get_node("V/Name").text = sim.formation_name(fi)
	card.get_node("V/Count").text = "×%d" % sim.formation_men(fi)
	var state: int = sim.formation_state(fi)
	var lbl: Label = card.get_node("V/State")
	lbl.text = "%s · %s" % [STATE_LABEL[state], sim.formation_coh_label(fi)]
	lbl.add_theme_color_override("font_color", STATE_COLOR[state])
	card.get_node("V/Coh").value = sim.formation_cohesion(fi)
	card.get_node("V/Press").value = sim.formation_pressure(fi)
