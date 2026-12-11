## hud.gd
## Produces: the HUD view — the strength line, the selected-cohort cards
## (the exact meters on select; design pillar 7: no hidden panels, the field
## itself carries the at-a-glance reads), the help overlay.  Display-only:
## reads the sim through the bridge, never writes it.
## Consumes: battle_3d.gd pushes (sim + selection, throttled 0.25 s — the
## 07_hud tick), card.tscn.
extends CanvasLayer

const STATE_LABEL := ["STEADY", "WAVERING", "ROUTING"]
const STATE_COLOR := [
	Color(0.561, 0.851, 0.561), ## steady — green
	Color(1.0, 0.722, 0.302), ## wavering — amber
	Color(1.0, 0.357, 0.302), ## routing — red
]
const MAX_CARDS := 6 ## 07_hud refreshCards: at most six cards
const CARD_SCENE := preload("res://scenes/card.tscn")

var _cards := {} ## fi -> card node
var _card_key := ""

@onready var cards_box: VBoxContainer = $Cards
@onready var strength: Label = $Strength
@onready var help: CenterContainer = $Help

func set_strength(r: int, b: int) -> void:
	## the at-a-glance army read (07_hud tick: ♙ red / ♟ blue)
	strength.text = "♙ %d   ♟ %d" % [r, b]

func refresh_cards(sim: SimHost, selected: Dictionary) -> void:
	## the JS card-key trick: rebuild the card SET only when membership
	## changes (fi:men); every tick then touches only the dynamic bits
	var fns: Array = selected.keys()
	fns.sort()
	var parts: PackedStringArray = []
	for fi in fns:
		parts.append("%d:%d" % [fi, sim.formation_men(fi)])
	var key := ",".join(parts)
	if key != _card_key:
		_card_key = key
		for c in cards_box.get_children():
			c.queue_free()
		_cards.clear()
		for fi in fns.slice(0, MAX_CARDS):
			if not sim.formation_alive(fi):
				continue
			var card: PanelContainer = CARD_SCENE.instantiate()
			cards_box.add_child(card)
			_style_card(card, sim.formation_army(fi))
			_cards[fi] = card
	for fi in _cards:
		_update_card(_cards[fi], sim, fi)

func card_count() -> int:
	return _cards.size()

func toggle_help() -> void:
	help.visible = not help.visible

## the JS borderColor = the army color — duplicate the panel stylebox per card
func _style_card(card: PanelContainer, army: int) -> void:
	var col := Color(0.886, 0.231, 0.231) if army == 0 else Color(0.302, 0.471, 0.910)
	var sb: StyleBoxFlat = card.get_theme_stylebox("panel").duplicate()
	sb.border_color = col
	card.add_theme_stylebox_override("panel", sb)

func _update_card(card: PanelContainer, sim: SimHost, fi: int) -> void:
	card.get_node("V/NameRow/Glyph").text = sim.formation_glyph(fi)
	card.get_node("V/NameRow/Name").text = sim.formation_name(fi)
	card.get_node("V/NameRow/Count").text = "×%d" % sim.formation_men(fi)
	var state: int = sim.formation_state(fi)
	var lbl: Label = card.get_node("V/State")
	lbl.text = "%s · %s" % [STATE_LABEL[state], sim.formation_coh_label(fi)]
	lbl.add_theme_color_override("font_color", STATE_COLOR[state])
	card.get_node("V/Morale").value = sim.formation_morale(fi)
	card.get_node("V/Coh").value = sim.formation_cohesion(fi)
