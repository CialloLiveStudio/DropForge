extends Node2D

const COLORS := [Color("#65FF39"), Color("#00F0FF"), Color("#FCEE0A"), Color("#FF3070")]
const LIFE := 0.30
var ghosts: Array[Sprite2D] = []
var remaining := PackedFloat32Array()
var cursor := 0

func _ready() -> void:
	var ink := ShaderMaterial.new()
	ink.shader = preload("res://shaders/afterimage.gdshader")
	for i in 16:
		var ghost := Sprite2D.new()
		ghost.material = ink
		ghost.centered = false
		ghost.hide()
		add_child(ghost)
		ghosts.append(ghost)
		remaining.append(0.0)

func reset() -> void:
	cursor = 0
	remaining.fill(0)
	for ghost in ghosts: ghost.hide()

func advance(delta: float) -> void:
	for i in ghosts.size():
		if remaining[i]<=0: continue
		remaining[i] = maxf(0,remaining[i]-delta)
		ghosts[i].modulate.a = 0.86*sqrt(remaining[i]/LIFE)
		ghosts[i].visible = remaining[i]>0

func emit_pose(body: AnimatedSprite2D, foot: Vector2) -> void:
	var ghost := ghosts[cursor]
	ghost.texture = body.sprite_frames.get_frame_texture(body.animation,body.frame)
	ghost.offset = body.offset
	ghost.position = foot
	ghost.scale = body.scale
	ghost.rotation = body.rotation
	ghost.modulate = Color(COLORS[cursor%COLORS.size()],0.68)
	remaining[cursor] = LIFE
	ghost.show()
	cursor = (cursor+1)%ghosts.size()
