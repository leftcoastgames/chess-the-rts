## palette.gd
## Produces: the locked colour laws (D21) — the 8 player-army hues (armies
## are the bright hues; terrain is darker), the per-cohort hue-range jitter
## (adjacent cohorts read apart inside one army; 02e's merge/split take the
## larger's id or draw a fresh one), and the cohesion light curve (full
## colour at or above 2/3; a still-visible light floor below).
## Consumed by: battle_3d.gd, hud.gd.
class_name Palette

const ARMY := [
	Color(0.894, 0.231, 0.231), ## 0 red     #E43B3B
	Color(0.302, 0.471, 0.910), ## 1 blue    #4D78E8
	Color(0.910, 0.773, 0.118), ## 2 yellow  #E8C51E
	Color(0.247, 0.749, 0.353), ## 3 green   #3FBF5A
	Color(0.933, 0.494, 0.176), ## 4 orange  #EE7E2D
	Color(0.820, 0.310, 0.820), ## 5 magenta #D14FD1
	Color(0.208, 0.784, 0.847), ## 6 cyan    #35C8D8
	Color(0.604, 0.302, 0.910), ## 7 purple  #9A4DE8
]

const FULL_COH := 2.0 / 3.0 ## cohesion at or above this renders full colour
const LIT_FLOOR := 0.65     ## the light colour stays quite visible

## the cohesion light curve (02d-tweaks-2): full at/above 2/3, shading
## towards the lit floor below
static func lit_for(coh: float) -> float:
	var c: float = clampf(coh, 0.0, 1.0)
	return 1.0 if c >= FULL_COH else lerpf(LIT_FLOOR, 1.0, c / FULL_COH)

## the per-cohort colour: the army's hue jittered within its range by the
## cohort's colour id — neighbours read apart even in perfect formation
static func cohort_color(army: int, color_id: int) -> Color:
	var base: Color = ARMY[army % ARMY.size()]
	var j1 := _hash01(color_id, 1)
	var j2 := _hash01(color_id, 2)
	var hue := base.h + (j1 * 2.0 - 1.0) * 8.0 / 360.0
	var sat: float = clampf(base.s + (j2 * 2.0 - 1.0) * 0.06, 0.0, 1.0)
	var val: float = clampf(base.v + (_hash01(color_id, 3) * 2.0 - 1.0) * 0.06, 0.0, 1.0)
	return Color.from_hsv(fposmod(hue, 1.0), sat, val, 1.0)

## a tiny deterministic mix — the colour draws never touch the battle rng
## (its stream is hashed into the frozen trace fixtures)
static func _hash01(seed: int, salt: int) -> float:
	var x: int = (seed * 0x9E3779B1 + salt * 0x85EBCA6B) & 0x7FFFFFFF
	x = ((x ^ (x >> 13)) * 0xC2B2AE35) & 0x7FFFFFFF
	return float(x & 0xFFFFF) / 1048576.0
