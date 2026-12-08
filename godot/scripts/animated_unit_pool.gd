extends Node2D

const Registry=preload("res://scripts/sprite_registry.gd")
const CAPACITY:=39 # Ten elites, four heroes and all 25 flag-five enemies.
const ARC=preload("res://assets/vfx/vfx_slash_arc.png")
var units:Array[AnimatedSprite2D]=[]
var accents:Array[Sprite2D]=[]
var registry:=Registry.new()
var flash:=ShaderMaterial.new()
var used:=0

func _ready()->void:
	flash.shader=preload("res://shaders/hit_flash.gdshader")
	var additive:=CanvasItemMaterial.new()
	additive.blend_mode=CanvasItemMaterial.BLEND_MODE_ADD
	for i in CAPACITY:
		var body:=AnimatedSprite2D.new()
		body.centered=false
		body.hide()
		add_child(body)
		units.append(body)
		var accent:=Sprite2D.new()
		accent.material=additive
		body.add_child(accent)
		accents.append(accent)

func resize_active(count:int)->void:
	assert(count<=CAPACITY)
	for i in range(count,used):units[i].hide()
	for i in range(used,count):units[i].show()
	used=count

func pose(i:int,kind:int,foot:Vector2,ally:bool,state:int,phase:float,hero:bool)->void:
	var body:=units[i]
	var accent:=accents[i]
	body.sprite_frames=registry.frames[kind]
	var split:=body.sprite_frames.has_animation(&"walk")
	body.animation=(&"attack" if state in [2,3,5] else &"walk") if split else &"sheet"
	var steps:=4 if split else 2
	body.frame=mini(steps-1,int(phase*steps))
	if state in [2,5]:body.frame=0 if split else 2
	if state==3:body.frame=1+mini(2,int(phase*3)) if split else 3
	var side:=float(registry.textures[kind].get_height())
	body.offset=Vector2(-side/2,8-side)
	body.position=foot
	var zoom:float=registry.heights[kind]/(side*0.86)
	body.scale=Vector2.ONE*zoom
	if not split and state<=1:body.scale.y*=1+0.018*sin(TAU*phase)
	if state==2:body.position.x+=sin(phase*TAU*3)*0.9
	body.rotation=(-1 if ally else 1)*0.14*phase if state==4 else 0.
	body.material=flash if state==4 else null
	body.z_index=3 if hero else 2
	accent.visible=state in [2,3,5]
	accent.texture=ARC if state==3 else preload("res://assets/vfx/vfx_ring_mask.png")
	accent.position=Vector2(side*(0.26 if ally else -0.26),-side*0.43)
	accent.flip_h=not ally
	accent.scale=Vector2.ONE*side*(0.52 if state==3 else 0.13+0.09*phase)/accent.texture.get_width()
	accent.modulate=Color(1,0.88,0.52,1) if ally else Color(1,0.4,0.32,1)
