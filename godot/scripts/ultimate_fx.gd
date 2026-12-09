extends "res://scripts/forge_art.gd"

const E = RoundView.Enemy
const H = RoundView.Hero
const FIELD = preload("res://shaders/vfx_field.gdshader")
const SLASH = preload("res://shaders/vfx_slash.gdshader")
var ults: Array[ColorRect] = []

func _ready() -> void:
	for slot in 4:
		var node := ColorRect.new()
		var mat := ShaderMaterial.new()
		mat.shader = SLASH if slot==1 else FIELD
		if slot==1:
			mat.set_shader_parameter("grain",preload("res://assets/vfx/noise_perlin.png"))
			mat.set_shader_parameter("arc_mask",preload("res://assets/vfx/vfx_slash_arc.png"))
		else:
			mat.set_shader_parameter("kind",[4,1,3,2][slot])
			mat.set_shader_parameter("cells",preload("res://assets/vfx/noise_voronoi.png"))
			mat.set_shader_parameter("ring_mask",preload("res://assets/vfx/vfx_ring_mask.png"))
		node.material=mat
		node.mouse_filter=Control.MOUSE_FILTER_IGNORE
		node.hide()
		add_child(node)
		ults.append(node)

func sync() -> void:
	var r:RoundView=host.round_state
	for slot in r.heroes:
		var node:=ults[slot]
		var start:int=[1,72,24,49][slot]
		var duration:float=[36.0,40.0,28.0,38.0][slot]
		var age:=(r.beat-start)/duration
		node.visible=r.resolving and r.hero(slot,H.TIER)>=3 and r.hero(slot,H.DOWN)==0 and age>=0 and age<1
		if not node.visible:continue
		var at:=Vector2(r.target_x,868)
		match slot:
			0:
				at=host.play.units[0].position-Vector2(0,42)
				node.size=Vector2(220,118)
			1:
				at=host.play.units[1].position-Vector2(0,51)
				node.size=Vector2(155,70)
			2:node.size=Vector2(128,72)
			3:node.size=Vector2(170,66)
		node.position=at-node.size/2
		node.material.set_shader_parameter("age",age)
		node.material.set_shader_parameter("phase",host.bridge_time)
	queue_redraw()

func _draw() -> void:
	var r:RoundView=host.round_state
	if r.resolving:
		box(0,68,720,592,Color("#070A16",0.45))
		draw_volley(r)
	for i in r.enemies:
		if r.enemy(i,E.HP)<=0:continue
		draw_intent(r,i)
	for i in r.heroes:draw_hero_status(r,i)

func draw_hero_status(r:RoundView,i:int)->void:
	var foot:Vector2=host.play.units[i].position
	var hp:=r.hero(i,H.HP)
	var maximum:=r.hero(i,H.MAX_HP)
	var tint:Color=RoundView.COLORS[i]
	var x:=clampf(foot.x-45,1,629)
	box(x,foot.y+1,90,18,INK)
	box(x+3,foot.y+14,84,3,Color("#44495E"))
	box(x+3,foot.y+14,84*hp/maximum,3,tint)
	label(x+3,foot.y+11,"DOWNED" if hp<=0 else RoundView.NAMES[i],9,RED if hp<=0 else PAPER)
	draw_string(FONT,Vector2(x+68,foot.y+11),str(ceili(hp)),HORIZONTAL_ALIGNMENT_RIGHT,19,9,tint)

func draw_intent(r:RoundView,i:int)->void:
	var body:AnimatedSprite2D=host.play.units[r.heroes+i]
	var kind:=int(r.enemy(i,E.KIND))
	var action:=int(r.enemy(i,E.INTENT))
	var stunned:=r.enemy(i,E.STUN)>0
	var column:=int(r.enemy(i,E.COLUMN))
	var tint:=MINT if stunned else Color("#FF627F")
	var foot:=body.position
	var height:float=host.play.registry.textures[kind].get_height()*body.scale.y*0.86
	var icon:=foot-Vector2(0,height+17)
	# The boss silhouette fills its lane; hang its intent beside the shoulder.
	if kind==18:icon=foot+Vector2(100,-155)
	icon.y=clampf(icon.y,714,852)
	icon.x=clampf(icon.x,52,664)
	var end:=Vector2(120+240*column,936)
	var from:=foot+Vector2(0,2)
	if not stunned:
		draw_line(from,end,Color(INK,0.69),3,true)
		draw_dashed_line(from,end,Color(tint,0.95),1.8,7,true)
		draw_polyline(PackedVector2Array([end-Vector2(6,4),end,end+Vector2(6,-4)]),tint,2,true)
	var w:=110 if r.enemy(i,E.INTERRUPTIBLE)>0 else 78
	var left:=icon.x-w/2.0
	box(left,icon.y-18,w,26,Color(INK,0.96))
	box(left,icon.y-18,3,26,tint)
	var glyph:=Vector2(left+16,icon.y-5)
	if action==2:
		draw_colored_polygon(PackedVector2Array([glyph+Vector2(0,-8),glyph+Vector2(8,6),glyph+Vector2(-8,6)]),tint)
		line(glyph.x,glyph.y-3,glyph.x,glyph.y+1,INK,2)
		draw_circle(glyph+Vector2(0,4),1,INK)
	elif action==1:
		draw_arc(glyph,6,0,TAU,24,tint,1.6,true)
		draw_circle(glyph,2,tint)
	else:
		line(glyph.x-5,glyph.y+5,glyph.x+6,glyph.y-6,tint,2.5)
		line(glyph.x-5,glyph.y-1,glyph.x+1,glyph.y+5,tint,2)
	label(left+29,icon.y-3,"HACKED" if stunned else ("ULT / BREAK" if action==2 else ["MELEE","RANGED"][action]),10,tint)
	label(left+29,icon.y+6,"%d  /  %s"%[ceili(r.enemy(i,E.DAMAGE)),RoundView.COLUMNS[column]],9,PAPER)
	if kind==20:
		draw_arc(foot-Vector2(0,18),34,0,TAU,40,Color(MINT,0.65),1.6,true)
	if kind>=18:
		var title:String={18:"ADAM",19:"SHOULDER",20:"SHIELD"}[kind]
		box(left,icon.y-31,w,13,INK)
		label(left+6,icon.y-21,title if kind==18 else title+" DRONE",10,GOLD)
	box(left,icon.y+8,w,2,Color("#5D3348"))
	box(left,icon.y+8,w*r.enemy(i,E.HP)/r.enemy(i,E.MAX_HP),2,tint)

func draw_volley(r:RoundView)->void:
	var t:=r.beat
	if r.shield>0 and r.hero(0,H.DOWN)==0:
		var foot:Vector2=host.play.units[0].position
		var strength:=0.48*(1.0-smoothstep(12,100,t))+0.14
		draw_arc(foot-Vector2(0,38),59,-PI,0.1,48,Color(MINT,strength),2.5,true)
	if r.shield>0 and (t<46 or (t>=136 and t<188)):
		for i in r.heroes:
			if r.hero(i,H.DOWN)>0:continue
			var center:Vector2=host.play.units[i].position-Vector2(0,38)
			draw_arc(center,43,-2.8,-0.2,28,Color(MINT,0.52),2,true)
	if t>=24 and t<98 and r.hero(2,H.DOWN)==0:
		var hand:Vector2=host.play.units[2].position+Vector2(-12,-45)
		for i in r.enemies:
			if r.enemy(i,E.HP)<=0:continue
			var hacked:=r.enemy(i,E.STUN)>0
			if not hacked and t>45:continue
			var mark:Vector2=host.play.units[r.heroes+i].position-Vector2(0,32)
			var elbow:=hand.lerp(mark,0.45)-Vector2(0,22)
			var wire:=PackedVector2Array([hand,elbow,mark])
			draw_polyline(wire,Color(MINT,0.16),5,true)
			draw_polyline(wire,Color(MINT,0.85),1.4,true)
			if hacked:
				draw_arc(mark,13+2*sin(t*0.18),0,TAU,28,MINT,1.5,true)
				if t<32:draw_arc(mark,8+(t-24)*3,0,TAU,32,Color.WHITE,2,true)
	if t>=49 and t<94 and r.hero(3,H.DOWN)==0:
		var col_x:=clampf(r.target_x,240*r.column+28,240*r.column+212)
		for n in 5:
			var progress:=clampf((t-49-n*4)/34.0,0,1)
			if progress<=0 or progress>=1:continue
			var p:=Vector2(col_x+(n-2)*15,lerpf(710,886,progress))
			draw_line(p-Vector2(0,36),p,Color(ORANGE,0.5),5,true)
			draw_line(p-Vector2(0,25),p,GOLD,2,true)
			draw_colored_polygon(PackedVector2Array([p+Vector2(-5,-13),p+Vector2(0,-10),p+Vector2(5,-13),p+Vector2(3,3),p+Vector2(0,8),p+Vector2(-3,3)]),ORANGE)
			draw_line(p-Vector2(0,8),p+Vector2(0,4),PAPER,2,true)
	if t>=76 and t<=111 and r.hero(1,H.DOWN)==0:
		var p:Vector2=host.play.units[1].position-Vector2(0,49)
		var cut:=posmod(t-78,12)/12.0
		for n in 3:
			var at:=p+Vector2(10*n-7,6*n)
			draw_arc(at,29+cut*17,-1.4+cut+n*0.14,0.65+cut,24,Color(PAPER,0.8-n*0.18),2,true)
