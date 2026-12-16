## smoke_orders.gd
## Produces: the plan-02 gate #3 through the VIEW path — the 3D scene's own input controller issues the same mid-march order at the same tick that crates/sim-core/tests/order_roundtrip.rs drives in pure Rust, and the position hashes must match (determinism through view → bridge → sim).  The 02e legs do the same for the formation orders: MERGE/SPLIT/PLACE/PLACE2 mirror crates/sim-core/tests/formation_orders.rs's witnesses through the controller's merge_selected / alt-select+detach / place_front paths.  The D34 legs: the marching-orders read (HALT at rest, a MARCH command in flight), the card click selecting, and the field hover highlighting the card. Prints ORDER_WITNESS_OK, HUD_LEG_OK, ORDERS_READ_OK, CARD_LINK_OK, PICK_LEG_OK, MERGE_LEG_OK, SPLIT_LEG_OK, PLACE_LEG_OK, PLACE2_LEG_OK, PLACE3_LEG_OK on success.  Run headless: godot --headless --path godot --script res://tests/smoke_orders.gd
## Consumes: battle_3d.tscn (the scene's sim + InputController).  NOTE: --script runs fire NO _ready during _initialize (the main loop does not exist yet) — the scene work happens in the first _process frame.
extends SceneTree

## the D27 re-pin: every mirror is the constant its Rust test pins
## (order_roundtrip.rs H_ORDER; formation_orders.rs H_PLACE / H_PLACE2 /
## H_MERGE / H_SPLIT) — the view path must land the SAME hash as pure Rust.
const H_ORDER := "52b888987ba41194"
const H_MERGE := "bf41ac204e427071"
const H_SPLIT := "486f2aa55d529ef5"
const H_PLACE := "9ada3c8d3d7a9b4e"
const H_PLACE2 := "ef9dd34999a0dc33"

var _scene: Node
var _ran := false
var _frame := 0

## Boots the scene paused for the scripted legs.
func _initialize() -> void:
	var packed: PackedScene = load("res://scenes/battle_3d.tscn")
	if packed == null:
		push_error("battle_3d.tscn failed to load")
		quit(1)
		return
	_scene = packed.instantiate()
	_scene.playing = false ## the smoke drives the fixed steps itself
	root.add_child(_scene)

## Runs the legs after the settle frames: witnesses, HUD, preview.
func _process(_delta: float) -> bool:
	_frame += 1
	## let the scene settle: the rig applies its pose in _process, and THIS
	## hook runs before the nodes' processing on early frames — a pick at
	## frame 1 would see the raw authored camera (pointing at the sky)
	if _frame < 6:
		return false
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
	## D33: the witness legs mirror the RUST batteries, which now pin BASE
	## explicitly (the product default is SMOOTH; the straight marches hash
	## identically but any bending leg — the split's oblique detachment, the
	## placed fronts — diverges).  Pin the reference march for every leg.
	sim.set_style("BASE")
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
	if _scene.get_node("PreviewVisuals").flash_count() != 1:
		push_error("the order flash did not register")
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
	if not String(st.text).contains("40"):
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
	## the D34 legs: the marching-orders read, the card click, the field hover
	## (the orders read is style-agnostic — the smoke pins BASE)
	var at_rest: PackedStringArray = sim.formation_orders(0)
	if at_rest.size() != 1 or at_rest[0] != "COMPANY, HALT":
		push_error("orders at rest: expected [COMPANY, HALT], got %s" % str(at_rest))
		quit(1)
		return true
	input.clear_selection()
	input.select_only(0)
	input.issue_move(1900.0, 900.0) ## a fresh point — the cohort stands on its old goal, and a move to where you stand is an honest halt
	for _i in 30:
		sim.step()
	var marching: PackedStringArray = sim.formation_orders(0)
	if marching.is_empty() or not String(marching[0]).ends_with("MARCH"):
		push_error("orders on the march: expected a MARCH command first, got %s" % str(marching))
		quit(1)
		return true
	print("ORDERS_READ_OK ", str(marching))
	hud.click_card(0)
	if not input.selected.has(0):
		push_error("the card click did not select the cohort")
		quit(1)
		return true
	var anchor0: Vector2 = sim.formation_anchor(0)
	input.clear_selection()
	input.field_hover_at(anchor0)
	if input.hovered != 0:
		push_error("the field hover did not reach the controller: hovered=%d" % input.hovered)
		quit(1)
		return true
	if not hud.card_is_highlighted(0):
		push_error("the field hover did not highlight the card")
		quit(1)
		return true
	print("CARD_LINK_OK")
	## the D34r picker leg: the ladder comes straight from trial_ids() and
	## _load routes by the separator — pick the first trial item and load it
	## through the scene's own handler (the stale-const crash this leg pins)
	var pick_node: OptionButton = _scene.get_node("HUD/TopBar/CoursePick")
	var trial_item := -1
	for k in pick_node.item_count:
		if pick_node.is_item_separator(k):
			trial_item = k + 1
			break
	if trial_item < 0:
		push_error("the course picker lost its separator")
		quit(1)
		return true
	pick_node.select(trial_item)
	_scene._load(trial_item)
	if sim.member_count() != 40 or sim.formation_count() != 1:
		push_error(
			"the picker's trial load landed wrong: men=%d formations=%d"
				% [sim.member_count(), sim.formation_count()]
		)
		quit(1)
		return true
	## _load re-applies the DIAL's selection (SMOOTH is its first entry) — the
	## later legs' witnesses pin BASE, so the pin goes back; and PARADE comes
	## back through the scene so the view's meshes resize for the later legs'
	## 80-man rosters
	pick_node.select(0)
	_scene._load(0)
	sim.set_style("BASE")
	print("PICKER_LEG_OK ", pick_node.get_item_text(trial_item))
	## the preview-point crash regression (02d-tweaks-4): pick_ground returns
	## the sim coords as Vector2 (the Vector3/Vector2 type crash stays dead)
	## a Vector3/Vector2 type crash
	var vp: Vector2 = _scene.get_viewport().get_visible_rect().size
	var gp = _scene.pick_ground(vp * 0.5)
	if gp == null or not (gp is Vector2):
		var cam: Camera3D = _scene.get_node("CameraRig/Camera3D")
		var o: Vector3 = cam.project_ray_origin(vp * 0.5)
		var d: Vector3 = cam.project_ray_normal(vp * 0.5)
		push_error("pick_ground null: cam=%s vp=%s origin=%s dir=%s" % [cam.global_position, vp, o, d])
		quit(1)
		return true
	print("PICK_LEG_OK")
	## ---- the 02e legs: the formation orders through the view path (the
	## witnesses are pinned by crates/sim-core/tests/formation_orders.rs) ----
	## the merge leg: both PARADE cohorts pool into one, the sources die
	input.clear_selection()
	sim.load_course("PARADE", 1)
	for _i in 60:
		sim.step()
	input.selected = {0: true, 1: true}
	input.merge_selected()
	if sim.formation_count() != 3 or sim.formation_alive(0) or sim.formation_alive(1):
		push_error("merge did not pool the cohorts: count=%d a0=%s a1=%s" % [sim.formation_count(), sim.formation_alive(0), sim.formation_alive(1)])
		quit(1)
		return true
	if sim.formation_men(2) != 80 or sim.formation_army(2) != 0 or sim.army_member_count(0) != 80:
		push_error("the merged cohort is wrong: men=%d army=%d total=%d" % [sim.formation_men(2), sim.formation_army(2), sim.army_member_count(0)])
		quit(1)
		return true
	if input.selected.keys() != [2]:
		push_error("the selection did not move to the merged cohort: %s" % str(input.selected.keys()))
		quit(1)
		return true
	for _i in range(60, 300):
		sim.step()
	var got_m: String = sim.position_hash()
	if got_m != H_MERGE:
		push_error("merge witness mismatch: got %s want %s" % [got_m, H_MERGE])
		quit(1)
		return true
	print("MERGE_LEG_OK ", got_m)
	## the split leg: alt-select nine men of cohort 0, a move detaches them
	input.clear_selection()
	sim.load_course("PARADE", 1)
	for _i in 60:
		sim.step()
	var men: Array = []
	for i in 9:
		men.append(i)
	input.alt_select_members(men)
	input.issue_move(1900.0, 1000.0)
	if sim.formation_count() != 3 or sim.formation_men(0) != 31 or sim.formation_men(2) != 9:
		push_error("split did not detach: count=%d parent=%d new=%d" % [sim.formation_count(), sim.formation_men(0), sim.formation_men(2)])
		quit(1)
		return true
	if input.selected.keys() != [2]:
		push_error("the detachment did not become the selection: %s" % str(input.selected.keys()))
		quit(1)
		return true
	for _i in range(60, 300):
		sim.step()
	var got_s: String = sim.position_hash()
	if got_s != H_SPLIT:
		push_error("split witness mismatch: got %s want %s" % [got_s, H_SPLIT])
		quit(1)
		return true
	print("SPLIT_LEG_OK ", got_s)
	## the place leg: an R-drag front line walks the cohort onto the drawn
	## frontage and wheels it onto the drawn facing
	input.clear_selection()
	sim.load_course("PARADE", 1)
	for _i in 60:
		sim.step()
	input.select_only(0)
	input.place_front(Vector2(700.0, 500.0), Vector2(900.0, 500.0))
	var df: float = sim.formation_dest_facing(0)
	if is_nan(df) or absf(df + PI / 2.0) > 0.001:
		push_error("the drawn facing did not land (away from the camera): dest_facing=%f" % df)
		quit(1)
		return true
	## D26 spacing: files = round(200 px / 14) = 14 (the Rust test asserts
	## the same frontage — formation_orders.rs order_place_is_deterministic_and_real)
	if sim.formation_files(0) != 14:
		push_error("the drawn frontage did not land: files=%d want 14" % sim.formation_files(0))
		quit(1)
		return true
	for _i in range(60, 900):
		sim.step()
	var got_p: String = sim.position_hash()
	if got_p != H_PLACE:
		push_error("place witness mismatch: got %s want %s" % [got_p, H_PLACE])
		quit(1)
		return true
	print("PLACE_LEG_OK ", got_p)
	## the PLACE2 leg (D22): two selected cohorts spread into equal shares
	## along the drawn line — the left cohort takes the left share
	input.clear_selection()
	sim.load_course("PARADE", 1)
	for _i in 60:
		sim.step()
	input.selected = {0: true, 1: true}
	input.place_front(Vector2(600.0, 500.0), Vector2(1000.0, 500.0))
	var d1: Vector2 = sim.formation_dest(1)
	var d0: Vector2 = sim.formation_dest(0)
	if absf(d1.x - 700.0) > 1.0 or absf(d0.x - 900.0) > 1.0:
		push_error("the shares did not spread left→right: c1=%s c0=%s" % [d1, d0])
		quit(1)
		return true
	if sim.formation_files(0) != 14 or sim.formation_files(1) != 14:
		push_error("the shares did not set the frontages: f0=%d f1=%d want 14" % [sim.formation_files(0), sim.formation_files(1)])
		quit(1)
		return true
	for _i in range(60, 900):
		sim.step()
	var got_2: String = sim.position_hash()
	if got_2 != H_PLACE2:
		push_error("place2 witness mismatch: got %s want %s" % [got_2, H_PLACE2])
		quit(1)
		return true
	print("PLACE2_LEG_OK ", got_2)
	## the PLACE3 leg (D24): the SAME line drawn right→left lands the same
	## shares with the reversed facing — the drawn direction decides; and
	## the frozen destination lattice (the D24 ordered read) is on the field
	input.clear_selection()
	sim.load_course("PARADE", 1)
	for _i in 60:
		sim.step()
	input.selected = {0: true, 1: true}
	input.place_front(Vector2(1000.0, 500.0), Vector2(600.0, 500.0))
	var d1r: Vector2 = sim.formation_dest(1)
	var d0r: Vector2 = sim.formation_dest(0)
	if absf(d1r.x - 700.0) > 1.0 or absf(d0r.x - 900.0) > 1.0:
		push_error("the reversed drag moved the shares: c1=%s c0=%s" % [d1r, d0r])
		quit(1)
		return true
	var dfr: float = sim.formation_dest_facing(0)
	if is_nan(dfr) or absf(dfr - PI / 2.0) > 0.001:
		push_error("the reversed drag did not reverse the facing: dest_facing=%f want +pi/2 (toward the camera)" % dfr)
		quit(1)
		return true
	if sim.formation_dest_slots(0).size() != sim.formation_men(0) \
			or not sim.formation_has_dest_anchor(0):
		push_error("the frozen destination lattice is missing after the order")
		quit(1)
		return true
	for _i in range(60, 900):
		sim.step()
	print("PLACE3_LEG_OK ", sim.position_hash())
	quit(0)
	return true
