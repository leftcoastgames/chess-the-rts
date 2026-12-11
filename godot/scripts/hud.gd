## hud.gd
## Produces: the HUD view — the strength line, the always-visible cohort card
## table (playing-card cards: DF name, the dominant type's sprite, men, the
## colored state line, labeled PRESSURE/COHESION bars — one card per cohort,
## hover highlights that cohort on the field), the help overlay.
## Display-only: reads the sim through the bridge, never writes it.
## Consumes: battle_3d.gd pushes (sim + selection, throttled 0.25 s — the
## 07_hud tick), card.tscn, InputController (the hover link).
extends CanvasLayer

const STATE_LABEL := ["STEADY", "WAVERING", "ROUTING"]
const STATE_COLOR := [
	Color(0.561, 0.851, 0.561), ## steady — green
	Color(1.0, 0.722, 0.302), ## wavering — amber
	Color(1.0, 0.357, 0.302), ## routing — red
]
const ATLAS := preload("res://assets/unit_atlas.png")
const CELL_PX := 128.0
const CARD_SCENE := preload("res://scenes/card.tscn")
const ARMY_COLORS := [Color(0.886, 0.231, 0.231), Color(0.302, 0.471, 0.910)]

var _cards := {} ## fi -> card node
var _card_key := ""

@onready var cards_box: HBoxContainer = $Cards
@onready var strength: Label = $Strength
@onready var help: CenterContainer = $Help
@onready var ctrl: Node = get_parent().get_node("InputController")

func set_strength(r: int, b: int) -> void:
	## the at-a-glance army read (07_hud tick: ♙ red / ♟ blue)
	strength.text = "♙ %d   ♟ %d" % [r, b]

func refresh_cards(sim: SimHost) -> void:
	## one card per cohort, ALWAYS visible (the 02d-tweaks table); the JS
	## card-key trick keeps rebuilds to membership changes (fi:men)
	var fns: Array = []
	for fi in sim.formation_count():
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
			_cards[fi] = card
	for fi in _cards:
		_update_card(_cards[fi], sim, fi)

func card_count() -> int:
	return _cards.size()

func toggle_help() -> void:
	help.visible = not help.visible

## the JS borderColor = the army color — duplicate the panel stylebox per card
func _style_card(card: PanelContainer, army: int) -> void:
	var col: Color = ARMY_COLORS[army] if army < ARMY_COLORS.size() else ARMY_COLORS[0]
	var sb: StyleBoxFlat = card.get_theme_stylebox("panel").duplicate()
	sb.border_color = col
	card.add_theme_stylebox_override("panel", sb)

func _update_card(card: PanelContainer, sim: SimHost, fi: int) -> void:
	var army: int = sim.formation_army(fi)
	var tint: Color = ARMY_COLORS[army] if army < ARMY_COLORS.size() else ARMY_COLORS[0]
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
