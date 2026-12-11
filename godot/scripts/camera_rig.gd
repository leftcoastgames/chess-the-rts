## camera_rig.gd
## Produces: the watch-camera controls — WASD pan, wheel zoom, Q/E orbit,
## Z/X pitch, Space centers on the field (the 04_world camera at watch scope).
## Consumes: _unhandled_input, _process delta.
extends Node3D

const ZOOM_MIN := 320.0
const ZOOM_MAX := 2600.0
const ZOOM_STEP := 1.12
const PITCH_MIN := 0.42
const PITCH_MAX := 1.15

@export var focus := Vector3(1200.0, 0.0, 800.0)
@export var dist := 1500.0
@export var yaw := 0.0
@export var pitch := 0.72

var _cam: Camera3D

func _ready() -> void:
	## pose the camera from the rig state
	_cam = $Camera3D
	_apply()

func _unhandled_input(event: InputEvent) -> void:
	## wheel zooms, Q/E orbit, Z/X pitch, Space centers
	if event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			dist = maxf(dist / ZOOM_STEP, ZOOM_MIN)
			_apply()
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			dist = minf(dist * ZOOM_STEP, ZOOM_MAX)
			_apply()
	elif event is InputEventKey and event.pressed and not event.echo:
		match event.keycode:
			KEY_Q:
				yaw -= 0.12
				_apply()
			KEY_E:
				yaw += 0.12
				_apply()
			KEY_Z:
				pitch = minf(pitch + 0.06, PITCH_MAX)
				_apply()
			KEY_X:
				pitch = maxf(pitch - 0.06, PITCH_MIN)
				_apply()
			KEY_SPACE:
				focus = Vector3(1200.0, 0.0, 800.0)
				_apply()

func _process(delta: float) -> void:
	## WASD pans the focus across the field plane
	var f := 900.0 * delta * (dist / 1500.0)
	var move := Vector3.ZERO
	if Input.is_key_pressed(KEY_W):
		move.z -= f
	if Input.is_key_pressed(KEY_S):
		move.z += f
	if Input.is_key_pressed(KEY_A):
		move.x -= f
	if Input.is_key_pressed(KEY_D):
		move.x += f
	if move != Vector3.ZERO:
		var turn := Basis(Vector3.UP, yaw)
		focus += turn * move
		focus.x = clampf(focus.x, -400.0, 2800.0)
		focus.z = clampf(focus.z, -400.0, 2000.0)
		_apply()

func _apply() -> void:
	## the camera orbits the focus at (yaw, pitch, dist)
	_cam.position = focus + Vector3(
		dist * cos(pitch) * sin(yaw),
		dist * sin(pitch),
		dist * cos(pitch) * cos(yaw)
	)
	_cam.look_at_from_position(_cam.position, focus, Vector3.UP)