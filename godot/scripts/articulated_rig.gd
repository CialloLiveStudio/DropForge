class_name ArticulatedUnitRig
extends Node2D

const IDS := ["unit_shield","unit_lancer","unit_striker","unit_archer","unit_frost_mage","unit_mortar","unit_cleric","unit_storm","hero_sniper","hero_berserker","hero_demolisher","hero_frost","hero_paladin","hero_alchemist","enemy_process","enemy_elite","enemy_archer","enemy_berserker","siege_troll","enemy_prism"]
const PARTS := ["cape","legs","torso","offhand","weapon_arm"]
const JOINTS := ["CapeBackPivot","LegsPivot","TorsoPivot","OffhandPivot","WeaponArmPivot"]
const ANCHORS := [Vector2(29,25),Vector2(35,42),Vector2(35,42),Vector2(26,25),Vector2(43,25)]
const FOOT := Vector2(35,61)
const FLASH = preload("res://shaders/hit_flash.gdshader")
const ARC = preload("res://assets/vfx/vfx_slash_arc.png")
var pivots:Array[Node2D]=[]
var parts:Array[Sprite2D]=[]
var kind:=-1
var blocking:=false
var rest_height:=61.0
var height:=80.0
var insignia:=Polygon2D.new()
var far_leg:=Sprite2D.new()
var trail:=Sprite2D.new()
static var flash:=ShaderMaterial.new()
static var additive:=CanvasItemMaterial.new()
static var library:Dictionary={}
static var rest_heights:=PackedFloat32Array()

static func warm_parts()->void:
	if not rest_heights.is_empty():return
	flash.shader=FLASH
	additive.blend_mode=CanvasItemMaterial.BLEND_MODE_ADD
	for id in IDS.size():
		for key:String in PARTS:part_texture(id,key)
		# The baker also trims the rest-pose composite to its alpha bounds.
		var composite:=load("res://assets/art_deco/%s.png"%IDS[id]) as Texture2D
		rest_heights.append(composite.get_height()-3.0)

static func part_texture(id:int,part:String)->Texture2D:
	var path:="res://assets/rig_parts/%s/%s.png"%[IDS[id],part]
	if not library.has(path):library[path]=load(path)
	return library[path]

func _ready()->void:
	for i in PARTS.size():
		var pivot:=Node2D.new()
		pivot.name=JOINTS[i]
		if i<3:
			add_child(pivot)
			pivot.position=ANCHORS[i]-FOOT
		else:
			pivots[2].add_child(pivot)
			pivot.position=ANCHORS[i]-ANCHORS[2]
		pivots.append(pivot)
		var part:=Sprite2D.new()
		part.centered=false
		part.scale=Vector2.ONE/3
		part.position=-ANCHORS[i]
		pivot.add_child(part)
		parts.append(part)
	parts[1].region_enabled=true
	parts[1].region_rect=Rect2(0,0,105,192)
	far_leg.centered=false
	far_leg.scale=Vector2.ONE/3
	far_leg.region_enabled=true
	far_leg.region_rect=Rect2(105,0,147,192)
	pivots[1].add_child(far_leg)
	insignia.polygon=PackedVector2Array([Vector2(-10,-15),Vector2(-4,-13),Vector2(-8,-9)])
	insignia.color=Color("#D9B36C")
	pivots[2].add_child(insignia)
	trail.material=additive
	trail.texture=ARC
	trail.scale=Vector2(34,31)/ARC.get_size()
	trail.position=Vector2(22,0)
	pivots[4].add_child(trail)

func pose(id:int,h:float,ally:bool,state:int,phase:float,block:float,rank:int,tick:float)->void:
	if id!=kind:
		kind=id
		rest_height=rest_heights[id]
		for i in PARTS.size():parts[i].texture=part_texture(id,PARTS[i])
		trail.texture=preload("res://assets/art_deco/glow_gold.png") if id in [3,4,5,6,7,8,11,13,16,19] else ARC
		trail.scale=Vector2(34,31)/trail.texture.get_size()
		far_leg.texture=parts[1].texture
	height=h
	scale=Vector2(1 if ally else -1,1)*h/rest_height
	var swing:=sin(TAU*phase) if state==1 else 0.0
	var breath:=sin(tick*0.065)
	var hover:=id in [4,6,11,19]
	if hover:position.y+=3*breath-4
	pivots[0].rotation=tick*0.022 if id in [11,18,19] else 0.10*swing-0.15*float(state==4)
	pivots[1].rotation=0.06*swing
	parts[1].position=-ANCHORS[1]+Vector2(3*swing,-maxf(0,swing)*3)
	far_leg.position=-ANCHORS[1]+Vector2(35-3*swing,minf(0,swing)*3)
	pivots[2].position.y=-19+breath-absf(swing)*1.4
	pivots[2].rotation=deg_to_rad(-22.0 if state==4 else 11.0*float(state==3)+2*breath)
	pivots[2].modulate=Color.WHITE
	parts[2].material=flash if state==4 else null
	var angle:=3.0*breath
	match state:
		2,5:angle=-65*phase
		3:angle=lerpf(-65,78,smoothstep(0,0.4,phase)) if phase<0.4 else lerpf(78,0,smoothstep(0.4,1,phase))
		1:angle=8*swing
	pivots[4].rotation=deg_to_rad(angle)
	parts[4].modulate=Color(1.5,1.35,0.8) if state in [2,5] else Color.WHITE
	pivots[3].rotation=-pivots[4].rotation if id==9 else -0.10*swing
	pivots[3].position.x=-9+block*1.3
	insignia.visible=rank>0
	trail.visible=state==3 and phase>=0.2 and phase<=0.65
	if block>0 or blocking:queue_redraw()
	blocking=block>0
	trail.modulate=Color(0.38,1,0.83,0.64)

func _draw()->void:
	if blocking:
		for i in 5:
			var ray:=Vector2.RIGHT.rotated(-1.5+i*0.6)
			draw_line(Vector2(21,-29)+ray*6,Vector2(21,-29)+ray*12,Color("#D9B36C"),1.4)
