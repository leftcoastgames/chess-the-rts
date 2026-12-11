## smoke_orders.gd
## Produces: the plan-02 gate #3 through the VIEW path — the 3D scene's own
## input controller issues the same mid-march order at the same tick that
## crates/sim-core/tests/order_roundtrip.rs drives in pure Rust, and the
## position hashes must match (determinism through view → bridge → sim).
## Prints ORDER_WITNESS_OK <hash> on success.  Run headless:
##   godot --headless --path godot --script res://tests/smoke_orders.gd
## Consumes: battle_3d.tscn (the scene's sim + InputController).
## NOTE: --script runs fire NO _ready during _initialize (the main loop does
## not exist yet) — the scene work happens in the first _process frame.
extends SceneTree

const H_ORDER := "748bb1ee5760c5e1"

var _scene: Node
var _ran := false

func _initialize() -> void:
	var packed: PackedScene = load("res://scenes/battle_3d.tscn")
	if packed == null:
		push_error("battle_3d.tscn failed to load")
		quit(1)
		return
	_scene = packed.instantiate()
	_scene.playing = false ## the smoke drives the fixed steps itself
	root.add_child(_scene)

func _process(_delta: float) -> bool:
	if _ran:
		return true
	_ran = true
	## the scene's _ready has fired by the first process frame
	var sim: SimHost = _scene.sim
	var input: Node = _scene.input
	if sim == null or input == null:
		push_error("the scene never booted (sim=%s input=%s)" % [sim, input])
		quit(1)
		return true
	## the H_ORDER witness rides GAP-WIDE — load it explicitly (the scene's
	## default showcase course is PARADE)
	sim.load_course("GAP-WIDE", 1)
	for _i in 300:
		sim.step()
	## the pick rule sanity: the cohort's own anchor picks it (06_input
	## formationAt — the member-hit rule)
	var a: Vector2 = sim.formation_anchor(0)
	var picked: int = sim.pick_formation(a.x, a.y, 60.0)
	if picked != 0:
		push_error("pick_formation at the cohort anchor picked %d, want 0" % picked)
		quit(1)
		return true
	input.select_only(0)
	input.issue_move(1500.0, 900.0)
	for _i in 300:
		sim.step()
	for _i in range(300, 1500):
		sim.step()
	var got := sim.position_hash()
	if got != H_ORDER:
		push_error("order witness mismatch: got %s want %s" % [got, H_ORDER])
		quit(1)
		return true
	print("ORDER_WITNESS_OK ", got)
	## the HUD leg (02d + tweaks): the ALWAYS-ON card table (one card for
	## GAP-WIDE's single cohort), strength, hover highlight, help — driven
	## through the scene's hud script; display-only reads (the view-reads law)
	var hud: CanvasLayer = _scene.hud
	hud.refresh_cards(sim)
	hud.set_strength(sim.army_member_count(0), sim.army_member_count(1))
	if hud.card_count() != 1:
		push_error("expected 1 always-on cohort card, got %d" % hud.card_count())
		quit(1)
		return true
	input.set_hover(0)
	if input.hovered != 0:
		push_error("card hover did not reach the controller")
		quit(1)
		return true
	input.set_hover(-1)
	var st: Label = _scene.get_node("HUD/Strength")
	if not String(st.text).contains("19"):
		push_error("strength line lost the cohort count: %s" % st.text)
		quit(1)
		return true
	var help_node: Control = _scene.get_node("HUD/Help")
	var before: bool = help_node.visible
	hud.toggle_help()
	if help_node.visible == before:
		push_error("H toggle did not flip the help overlay")
		quit(1)
		return true
	print("HUD_LEG_OK")
	quit(0)
	return true
