## camera_rig.gd
## Produces: the watch-camera controls — WASD pan, wheel zoom, Q/E orbit, Z/X pitch, MIDDLE-DRAG orbit+tilt (D24: the mouse takes the orbit, the middle press does nothing; right button stays orders-only) — with the D18 exponential pose chase, identical handling at any fps.
## Consumes: _unhandled_input, _process delta; the viewport aspect for the fit.
extends Node3D

const ZOOM_MIN := 320.0
const ZOOM_MAX := 2600.0
const ZOOM_STEP := 1.12
const PITCH_MIN := 0.42
const PITCH_MAX := 1.15
const ORBIT_RATE := 1.9        ## rad per held second (Q/E)
const PITCH_RATE := 0.85       ## rad per held second (Z/X)
const ORBIT_MOUSE := 0.005     ## rad per px of middle-drag (D24)
const PITCH_MOUSE := 0.004     ## rad per px of middle-drag tilt (D24)
const SMOOTH_RATE := 11.0      ## exponential pose chase (1/s)
const FIELD := Vector2(2400.0, 1600.0)  ## the sim field extent for fitting

@export var focus := Vector3(1200.0, 0.0, 800.0)
var dist := 1500.0
var yaw := 0.0
var pitch := 0.72
## the loaded field's extent — the scene syncs it on every course load
var field_size := Vector2(2400.0, 1600.0)
## the targets the pose chases — input moves targets, smoothing moves pose
var _t_focus := Vector3(1200.0, 0.0, 800.0)
var _t_dist := 1500.0
var _t_yaw := 0.0
var _t_pitch := 0.72
var _mid_drag := false ## the middle button is down: motion events orbit+tilt
var _cam: Camera3D

## pose the camera from the rig state and re-fit on window resizes; the
func _ready() -> void:
	## rig claims the view at runtime only — in the editor the scene camera
	## stays a poseable node and the EditorOverviewCamera is the framing aid
	_cam = $Camera3D
	_cam.current = true
	get_viewport().size_changed.connect(fit_field)
	fit_field()

## wheel zooms (a target change — the pose glides there); the middle button
## orbits while dragged and does nothing on press (D24)
func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP and event.pressed:
			_t_dist = maxf(_t_dist / ZOOM_STEP, ZOOM_MIN)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN and event.pressed:
			_t_dist = minf(_t_dist * ZOOM_STEP, ZOOM_MAX)
		elif event.button_index == MOUSE_BUTTON_MIDDLE:
			_mid_drag = event.pressed
	elif event is InputEventMouseMotion and _mid_drag:
		## the drag grabs the world: horizontal yaws, vertical tilts (the D24 playtest sign note)
		_t_yaw -= event.relative.x * ORBIT_MOUSE
		_t_pitch = clampf(_t_pitch + event.relative.y * PITCH_MOUSE, PITCH_MIN, PITCH_MAX)

## gather the held set — advance() owns all motion semantics, so the
func _process(delta: float) -> void:
	## game path and the fps test drive the exact same code
	advance(delta, {
		"q": Input.is_key_pressed(KEY_Q),
		"e": Input.is_key_pressed(KEY_E),
		"z": Input.is_key_pressed(KEY_Z),
		"x": Input.is_key_pressed(KEY_X),
		"w": Input.is_key_pressed(KEY_W),
		"a": Input.is_key_pressed(KEY_A),
		"s": Input.is_key_pressed(KEY_S),
		"d": Input.is_key_pressed(KEY_D),
	})

## the pure pose step — exact for linearly-moving targets: the target
func advance(delta: float, held: Dictionary) -> void:
	## advances at its per-second rate and the pose follows the closed-form
	## ramp-chase  (1−e^−k·dt)·gap + v·(dt − (1−e^−k·dt)/k),  which composes
	## identically at ANY fps (the smoke drives this at 30 and 144 and
	## requires the same pose — D18)
	var vy := ORBIT_RATE * (
		(-1.0 if held.get("q", false) else 0.0)
		+ (1.0 if held.get("e", false) else 0.0))
	var vp := PITCH_RATE * (
		(1.0 if held.get("z", false) else 0.0)
		+ (-1.0 if held.get("x", false) else 0.0))
	var pv := 900.0 * (_t_dist / 1500.0)
	var pan := Vector3(
		(-1.0 if held.get("a", false) else 0.0) + (1.0 if held.get("d", false) else 0.0),
		0.0,
		(-1.0 if held.get("w", false) else 0.0) + (1.0 if held.get("s", false) else 0.0))
	var vworld := Basis(Vector3.UP, _t_yaw) * (pan * pv)
	_t_yaw += vy * delta
	_t_pitch = clampf(_t_pitch + vp * delta, PITCH_MIN, PITCH_MAX)
	_t_focus += vworld * delta
	_t_focus.x = clampf(_t_focus.x, -400.0, field_size.x + 400.0)
	_t_focus.z = clampf(_t_focus.z, -400.0, field_size.y + 400.0)
	var k := SMOOTH_RATE
	var e := exp(-k * delta)
	var f := 1.0 - e
	var r := delta - f / k  ## the ramp-chase correction for a moving target
	## the gaps are to the PRE-advance targets (captured above the adds) —
	## the ramp term already carries the target's motion this frame
	var gap_y := _t_yaw - vy * delta - yaw
	var gap_p := _t_pitch - vp * delta - pitch
	var gap_c := _t_focus - vworld * delta - focus
	yaw += gap_y * f + vy * r
	pitch = clampf(pitch + gap_p * f + vp * r, PITCH_MIN, PITCH_MAX)
	dist += (_t_dist - dist) * f  ## zoom targets are step changes — pure chase
	focus += gap_c * f + vworld * r  ## pan ramps like the angles
	_apply()

## frame the whole field at any aspect (04_world's framing law): the fit
func fit_field() -> void:
	## distance solves the horizontal fov, capped so tall windows stay sensible
	var aspect := float(get_viewport().get_visible_rect().size.x) / maxf(
		get_viewport().get_visible_rect().size.y, 1.0)
	var fov_y: float = deg_to_rad(_cam.fov if _cam != null else 60.0)
	var fov_x := 2.0 * atan(tan(fov_y * 0.5) * maxf(aspect, 0.5))
	var need_x := (field_size.x * 1.08) / (2.0 * tan(fov_x * 0.5))
	var need_z := (field_size.y * 1.15) / (2.0 * tan(fov_y * 0.5))
	_t_dist = clampf(maxf(need_x, need_z) / maxf(sin(pitch), 0.35),
		ZOOM_MIN, ZOOM_MAX)
	_t_focus = Vector3(field_size.x * 0.5, 0.0, field_size.y * 0.5)
	_t_pitch = clampf(_t_pitch if aspect >= 1.0 else maxf(_t_pitch, 0.85),
		PITCH_MIN, PITCH_MAX)

## glide the focus onto a world point (Space-with-selection; 06_input
func center_on(p: Vector2) -> void:
	## centerSelection) — the pose chase makes it a glide, not a jump
	_t_focus = Vector3(p.x, 0.0, p.y)

## the camera orbits the focus at (yaw, pitch, dist) — no-op without a
func _apply() -> void:
	## Camera3D child (script-instantiated rigs pose via their own child)
	if _cam == null:
		return
	_cam.position = focus + Vector3(
		dist * cos(pitch) * sin(yaw),
		dist * sin(pitch),
		dist * cos(pitch) * cos(yaw)
	)
	_cam.look_at_from_position(_cam.position, focus, Vector3.UP)