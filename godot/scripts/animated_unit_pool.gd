extends Node2D

const Registry = preload("res://scripts/sprite_registry.gd")
var registry := Registry.new()
var units: Array[AnimatedSprite2D] = []
var flash := ShaderMaterial.new()

func _ready() -> void:
	y_sort_enabled = true
	flash.shader = preload("res://shaders/hit_flash.gdshader")

func resize_active(count: int) -> void:
	while units.size() < count:
		var body := AnimatedSprite2D.new()
		body.centered = false
		add_child(body)
		units.append(body)
	for i in units.size():
		units[i].visible = i < count

# Draw the two sides of the deck in perspective. Preserve the airborne Y offset.
func foot_point(x: float, y: float, lane: int, ally: bool) -> Vector2:
	var plane := (980.0 if ally else 896.0) - 12.0*lane
	return Vector2(x, plane + y - (946.0 - 40.0*lane))

func pose(i: int, kind: int, foot: Vector2, lane: int, clock: float,
		attack: bool, down: bool, recoil: float) -> void:
	var body := units[i]
	body.sprite_frames = registry.frames[kind]
	var split := body.sprite_frames.has_animation(&"walk")
	body.animation = (&"attack" if attack else &"walk") if split else &"sheet"
	body.frame = posmod(floori(clock*(12 if attack else 6)) + i, 4)
	if down: body.frame = 0
	var side := float(registry.textures[kind].get_height())
	body.offset = Vector2(-side/2, 8-side)
	body.position = foot + Vector2(recoil*7, -sin(recoil*PI)*3)
	var depth := 1.06 - lane*0.06
	body.scale = Vector2.ONE * registry.heights[kind] * depth / (side*0.86)
	body.rotation = 0.07*recoil
	body.material = flash if recoil>0.72 else null
	body.modulate = Color.WHITE
	if down:
		body.scale.y *= 0.54
		body.rotation = -0.22
		body.modulate = Color("#8F94AA")
