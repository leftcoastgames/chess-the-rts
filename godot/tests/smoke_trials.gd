## smoke_trials.gd — the viewer gate: the D29 trial ladder loads in the viewer, the style dial round-trips and changes the march, SMOOTH's world-relative morph diverges from BASE's rotation, and the PARADE witness is unchanged.
## Run headless: godot --headless --path godot --script res://tests/smoke_trials.gd
## Consumes: the chess_sim GDExtension (SimHost: load_trial / trial_ids / style_keys / set_style / position_hash).
extends SceneTree

const PARADE_T30 := "169d799ae0fb1493"

## the gate body: the ladder, the dial, the witnesses; quits 0 (OK) or 1 (FAIL)
func _init() -> void:
	var sim: SimHost = SimHost.new()
	root.add_child(sim)
	var fails := 0

	## 1. the trial ladder ids — the bridge and trials.rs agree, in order
	var ids := sim.trial_ids()
	if ids.size() != 35:
		push_error("trial_ids: expected 35, got %d" % ids.size())
		fails += 1
	var expect := [
		"SOLO-PLAIN", "SOLO-BOULDERS", "SOLO-SCATTER",
		"DEFILE-WIDE", "DEFILE-NARROW", "DEFILE-SNAKE",
		"DEFILE-CLOSE", "DEFILE-FILE", "DEFILE-CANT",
		"CROSS-0", "CROSS-45", "CROSS-90", "CROSS-135", "CROSS-UNEQUAL",
		"CONVERGE-3", "CONVERGE-4", "CROSS-PILE",
		"OVERTAKE-OPEN", "OVERTAKE-DEFILE", "OVERTAKE-COLUMN",
		"BALL-LINE", "BALL-COLUMN",
		"SWAP-LATERAL", "SWAP-THROUGH", "TRAIN-3", "STREAM-4", "FIELD-MARCH",
		"PASSAGE-FRONT", "PASSAGE-FLANK", "PASSAGE-OBLIQUE", "PASSAGE-GATE",
		"TURN-90", "MARCH-TURN", "TURN-IN-PLACE", "PASSAGE-SIDLE",
	]
	for i in expect.size():
		if ids[i] != expect[i]:
			push_error("trial_ids[%d]: expected %s, got %s" % [i, expect[i], ids[i]])
			fails += 1
	print("TRIAL_IDS ", ids.size())

	## 2. every trial at every level builds terrain/water arrays and steps
	for t in ids:
		for l in [1, 2, 3, 4]:
			sim.load_trial(t, l)
			if sim.member_count() == 0:
				push_error("trial %s L%d: no members" % [t, l])
				fails += 1
			if sim.formation_count() == 0:
				push_error("trial %s L%d: no formations" % [t, l])
				fails += 1
			var ter := sim.terrain_positions()
			if ter.size() == 0:
				push_error("trial %s L%d: no terrain mesh" % [t, l])
				fails += 1
			## water arrays are only non-empty when the field has water
			## tiles — the trial ladder paints plain fields (tiles 0), so
			## no water is expected there; only assert it is not an error
			for _i in 30:
				sim.step()
			## the balls' setups settle 30 ticks inside load_trial, so the
			## clock can already be past 30 here — the step count is what
			## is asserted, never less than 30
			if sim.tick() < 30:
				push_error("trial %s L%d: tick %d after 30 steps" % [t, l, sim.tick()])
				fails += 1
	print("TRIALS_ALL 140 built+stepped")

	## 3. the style dial round-trip: keys, set, read back on a live battle
	var keys := sim.style_keys()
	if keys.size() != 7 or keys[0] != "BASE" or keys[6] != "SMOOTH":
		push_error("style_keys: %s" % str(keys))
		fails += 1
	## the product default: a fresh host marches SMOOTH with no dial touch (D33)
	sim.load_trial("SOLO-PLAIN", 1)
	if sim.style_key() != "SMOOTH":
		push_error("the default style: expected SMOOTH, got %s" % sim.style_key())
		fails += 1
	for k in keys:
		sim.set_style(k)
		if sim.style_key() != k:
			push_error("style round-trip: set %s, read %s" % [k, sim.style_key()])
			fails += 1
		sim.step()
	print("STYLE_DIAL ", " ".join(keys))

	## 4. the PARADE h1 witness — unchanged by all of the above
	sim.reset(20261205)
	sim.set_style("BASE")
	for _i in 30:
		sim.step()
	var hash := sim.position_hash()
	if hash != PARADE_T30:
		push_error("PARADE witness: expected %s, got %s" % [PARADE_T30, hash])
		fails += 1
	print("PARADE_T30 ", hash)

	## 5. a passage trial under DRILL steps clean (the view's own sanity)
	sim.load_trial("PASSAGE-FRONT", 4)
	sim.set_style("DRILL")
	for _i in 600:
		sim.step()
	print("PASSAGE_FRONT_L4_STEPPED t=", sim.tick(), " men=", sim.member_count())

	## 6. the dial changes the march: the same trial under two styles diverges
	## (the pure twin: movement_bench's style_trials_are_deterministic proves
	## each style alone is deterministic — this proves the dial is live; a
	## SOLO trial would hash alike BY DESIGN — the contest gate never opens
	## without a second cohort — so this uses a crossing)
	sim.load_trial("CROSS-90", 1)
	sim.set_style("BASE")
	for _i in 1500:
		sim.step()
	var base_hash := sim.position_hash()
	sim.load_trial("CROSS-90", 1)
	sim.set_style("DRILL")
	for _i in 1500:
		sim.step()
	var drill_hash := sim.position_hash()
	if base_hash == drill_hash:
		push_error("the style dial changed nothing: BASE and DRILL hash alike on CROSS-90")
		fails += 1
	print("STYLE_DIVERGE ", base_hash, " vs ", drill_hash)

	## 7. the SMOOTH laws change the march: on the 90-degree order BASE's
	## cohort-relative indices rotate the block through its centre while
	## SMOOTH's world-relative assignment translates it into the drawn shape
	## (tests/smooth.rs gates the laws; this proves the viewer sees them)
	sim.load_trial("TURN-90", 1)
	sim.set_style("BASE")
	for _i in 900:
		sim.step()
	var turn_base := sim.position_hash()
	sim.load_trial("TURN-90", 1)
	sim.set_style("SMOOTH")
	for _i in 900:
		sim.step()
	var turn_smooth := sim.position_hash()
	if turn_base == turn_smooth:
		push_error("the SMOOTH laws changed nothing: BASE and SMOOTH hash alike on TURN-90")
		fails += 1
	print("SMOOTH_DIVERGE ", turn_base, " vs ", turn_smooth)

	if fails == 0:
		print("SMOKE_TRIALS OK")
		quit(0)
	else:
		print("SMOKE_TRIALS FAIL ", fails)
		quit(1)
