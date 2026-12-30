## smoke_combat.gd
## Produces: the slice-9 gate through the VIEW path — the demo scene loads
## (combat_demo.tscn: blue armed with V2, red player-driven), steps the
## window past first contact in bounded batches, and asserts the real v2
## reads: kills landed (the pooled strength drops), the pressure climbed on
## an engaged cohort, the player cards rendered, and the end hash is the
## run's determinism witness.  Prints COMBAT_SMOKE_OK on success.  Run
## headless: godot --headless --path godot --script res://tests/smoke_combat.gd
## Consumes: combat_demo.tscn (the scene's sim + HUD).  NOTE: --script runs
## fire NO _ready during _initialize — the scene work happens in the first
## _process frame.
extends SceneTree

## the step window: past first contact (the measured tick — the mirrors
## close at ~35-45 s on the wide field) plus a grind margin for kills
const WINDOW_TICKS := 1800
## the contact probe's print: the first tick any formation reads pressure —
## the mirror fights hold NEAR-FLAT meters (the vent cancels the gain,
## §4a) — the floor sits at a fraction of a landed blow's worth
const PRESS_FLOOR := 0.005

var _scene: Node
var _ran := false
var _frame := 0
var _stepped := 0
var _contact_t := -1

## Boots the demo scene paused for the batched steps.
func _initialize() -> void:
	var packed: PackedScene = load("res://scenes/combat_demo.tscn")
	if packed == null:
		push_error("combat_demo.tscn failed to load")
		quit(1)
		return
	_scene = packed.instantiate()
	_scene.playing = false ## the smoke drives the fixed steps itself
	root.add_child(_scene)

## Runs the batched steps, then the asserts.
func _process(_delta: float) -> bool:
	_frame += 1
	## let the scene settle: _ready fires on the first process frame, the
	## HUD tick lands at 0.25 s — the reads need a few frames
	if _frame < 6:
		return false
	if _ran:
		return true
	var sim: SimHost = _scene.sim
	if sim == null:
		push_error("the scene never booted")
		quit(1)
		return true
	## the smoke plays red's opening (the player's natural first order):
	## red's pawns attack their mirrors — both lines march, contact at half
	## the deployment gap
	for k in 8:
		sim.order_attack(8 + k, 24 + k)
	## the batched step: 30 ticks per frame, yielding between batches —
	## the scene's own _process repaints on the yielded frames
	sim.step()
	_stepped += 1
	if _contact_t < 0:
		for fi in sim.formation_count():
			if sim.formation_pressure(fi) >= PRESS_FLOOR:
				_contact_t = sim.tick()
				print("CONTACT at tick ", _contact_t)
				break
	if _stepped < WINDOW_TICKS:
		return false
	_ran = true
	## --- the asserts (the window stepped) ---
	var strength: int = sim.army_member_count(0) + sim.army_member_count(1)
	if strength >= 2560:
		push_error("no kills landed in the window (strength %d, contact at %d)" % [strength, _contact_t])
		quit(1)
		return true
	var climbed := false
	for fi in sim.formation_count():
		if sim.formation_pressure(fi) > PRESS_FLOOR:
			climbed = true
			break
	if not climbed:
		push_error("no pressure climbed in the window (contact at %d)" % _contact_t)
		quit(1)
		return true
	var cards: int = _scene.hud.card_count()
	if cards <= 0:
		push_error("the player cards never rendered")
		quit(1)
		return true
	print("COMBAT_HASH ", sim.position_hash())
	print("COMBAT_SMOKE_OK strength=%d ticks=%d cards=%d contact=%d" % [strength, sim.tick(), cards, _contact_t])
	quit(0)
	return true
