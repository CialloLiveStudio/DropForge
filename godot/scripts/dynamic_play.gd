extends "res://scripts/forge_art.gd"

var pool:=preload("res://scripts/animated_unit_pool.gd").new()
var trail:=preload("res://scripts/sandevistan_trail.gd").new()
var breach_frame:=[-100,-100]
var registry=pool.registry
var units:Array[AnimatedSprite2D]=pool.units
var tails:Dictionary={}
var shattered:Dictionary={}
var alive_ids:Dictionary={}
var last_pose_frame:=-1
var image_count:=0
var last_ghost_beat:=-2
var lock_frame:=-1
var shadow:=GradientTexture2D.new()
var fragments:=Node2D.new()

func _ready()->void:
	add_child(trail)
	add_child(pool)
	add_child(fragments)
	fragments.z_index=4
	fragments.draw.connect(draw_fragments)
	var gradient:=Gradient.new()
	gradient.colors=PackedColorArray([Color(1,1,1,0.62),Color(1,1,1,0)])
	shadow.gradient=gradient
	shadow.fill=GradientTexture2D.FILL_RADIAL
	shadow.fill_from=Vector2(0.5,0.5)
	shadow.fill_to=Vector2(1,0.5)

func reset()->void:
	tails.clear()
	trail.reset()
	breach_frame.fill(-100)
	last_ghost_beat=-2
	shattered.clear()
	alive_ids.clear()
	last_pose_frame=-1
	lock_frame=-1
	image_count=0

func update_effects()->void:
	var s:PackedFloat32Array=host.data
	var r:RoundView=host.round_state
	var frame:=int(s[0])
	var seen:Dictionary={}
	var locked:=false
	for i in r.balls:
		var j:=17+9*i
		var id:=int(r.ball(i,RoundView.Ball.ID))
		var pos:=Vector2(s[j+1],s[j+2])
		var tail:PackedVector2Array=tails.get(id,PackedVector2Array())
		if not tail.is_empty() and tail[-1].distance_to(pos)>45:tail.clear()
		if frame!=last_pose_frame or tail.is_empty():tail.append(pos)
		if tail.size()>5:tail.remove_at(0)
		seen[id]=tail
		locked = locked or int(s[j+7])==EJECTOR_MODE
	tails=seen
	if not locked:lock_frame=-1
	elif lock_frame<0:lock_frame=frame
	pool.resize_active(r.heroes+r.enemies)
	for i in r.heroes:
		var lane:=int(r.hero(i,RoundView.Hero.LANE))
		var foot:=pool.foot_point(r.hero(i,RoundView.Hero.X),r.hero(i,RoundView.Hero.Y),lane,true)
		var start:int=[1,72,24,49][i]
		var attack:=r.resolving and r.hero(i,RoundView.Hero.ANIM)>0 and r.beat<start+38
		if i==1:
			foot.y-=dash_lift(r.beat)
		pool.pose(i,RoundView.HERO_KINDS[i],foot,lane,host.bridge_time,attack,r.hero(i,RoundView.Hero.DOWN)>0,0)
	var dash:=r.resolving and r.beat>=72 and r.beat<129 and r.hero(1,RoundView.Hero.DOWN)==0
	if dash and frame!=last_pose_frame:
		if r.beat-last_ghost_beat>=2:
			last_ghost_beat=r.beat
			trail.emit_pose(units[1],units[1].position)
		for i in range(image_count,r.images):
			var p:=r.afterimage(i)
			trail.emit_pose(units[1],pool.foot_point(p.x,p.y,2,true)-Vector2(0,dash_lift(r.beat)))
	elif not dash and last_ghost_beat>=0:
		trail.reset()
		last_ghost_beat=-2
	image_count=r.images
	last_pose_frame=frame
	for i in r.enemies:
		var slot:=r.heroes+i
		var kind:=int(r.enemy(i,RoundView.Enemy.KIND))
		var id:=int(r.enemy(i,RoundView.Enemy.ID))
		var lane:=int(r.enemy(i,RoundView.Enemy.LANE))
		var foot:=pool.foot_point(r.enemy(i,RoundView.Enemy.X),r.enemy(i,RoundView.Enemy.Y),lane,false)
		var alive:=r.enemy(i,RoundView.Enemy.HP)>0
		var body:=units[slot]
		if not alive and alive_ids.get(id,false):
			shattered[id]=[frame,body.position,body.sprite_frames.get_frame_texture(body.animation,body.frame),registry.heights[kind]]
		alive_ids[id]=alive
		var attack_beat:=136+16*i
		var attack:=r.beat>=attack_beat and r.beat<attack_beat+16 and r.enemy(i,RoundView.Enemy.STUN)==0
		var recoil:=0.0
		if r.resolving:
			if r.beat>=49 and r.enemy(i,RoundView.Enemy.ARMOR_BREAK)>0:recoil=1-smoothstep(49,60,r.beat)
			if r.enemy(i,RoundView.Enemy.STUN)>0 and r.beat<36:recoil=1-smoothstep(24,36,r.beat)
		if kind in [19,20]:foot.y-=9.0+3.0*sin(host.bridge_time*3+i)
		pool.pose(slot,kind,foot,lane,host.bridge_time,attack,false,recoil)
		body.visible=alive
	for id in shattered.keys():
		if frame-int(shattered[id][0])>=48:shattered.erase(id)
	fragments.queue_redraw()

func dash_lift(beat:int)->float:
	return 75.0*smoothstep(72,83,beat)*(1.0-smoothstep(110,128,beat))

func draw_ice()->void:
	var f:PackedFloat32Array=host.field
	for i in int(f[0]):
		var j:=1+i*5
		var kind:=int(f[j])
		var p:=Vector2(f[j+1],f[j+2])
		prop(ICE[kind],p,Vector2(61,53) if kind==1 else Vector2(44,44))
		if kind==0:
			draw_arc(p,24,-PI/2,-PI/2+TAU*f[j+3]/300,40,RED,3)
			label(p.x-15,p.y-29,"%.1fs"%(f[j+3]/60),12,PAPER)
		elif kind==1:
			box(p.x-30,p.y+17,66,15,INK)
			label(p.x-25,p.y+29,"ICE LOCK",11,RED)
		elif kind==2:
			draw_arc(p,26+5*sin(host.data[0]*0.12),0,TAU,32,MINT,2)
	var arcs:=1+5*int(f[0])
	for i in int(f[arcs]):
		var j:=arcs+1+i*7
		draw_line(Vector2(f[j+1],f[j+2]),Vector2(f[j+3],f[j+4]),RED if f[j+6]==0 else MINT,2)

func soft(pos:Vector2,size:Vector2,tint:Color)->void:
	draw_texture_rect(shadow,Rect2(pos-size/2,size),false,tint)

func prop(key:String,pos:Vector2,size:Vector2)->void:
	soft(pos+Vector2(1,size.y*0.34),size*Vector2(1.1,0.58),Color.BLACK)
	stamp(key,pos,size)

func _draw()->void:
	var s:PackedFloat32Array=host.data
	var bats:=17+9*int(s[11])
	var bays:=bats+12
	var c:=cabinet_offset(s)
	var forge:=forge_index(s)
	# The painted flipper's pivot is (44,48), and its nose is at (247,49).
	for i in 3:
		var j:=bats+4*i
		var pivot:=Vector2(s[j],s[j+1])
		var axis:=Vector2(s[j+2],s[j+3])-pivot
		var across:=axis.normalized().orthogonal()*(1 if i==0 else -1)
		draw_set_transform_matrix(Transform2D(axis/203.,across*0.29,pivot+Vector2(1,4)))
		draw_texture(tex("prop_flipper_cyber"),Vector2(-44,-48),Color(0,0,0,0.35))
		draw_set_transform_matrix(Transform2D(axis/203.,across*0.29,pivot))
		draw_texture(tex("prop_flipper_cyber"),Vector2(-44,-48))
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	for i in 3:
		var p:Vector2=host.lane_points[i]
		var lit:=int(s[-1])&(1<<i)
		stamp("prop_bumper_lit" if lit else "prop_bumper_idle",p,Vector2(17,9))
		if int(s[16])==i:label(p.x-5,p.y-8,"v",13,GOLD)
		if not int(s[bays+15])&(1<<i):prop("prop_drop_target",host.target_points[i],Vector2(40,33))
	for i in 2:
		var tri:PackedVector2Array=host.table.slings[i]
		var a:=point(tri[0])
		var b:=point(tri[2])
		var hit:=s[bays+19]/14 if absf(s[bays+22]-a.x)<85 else 0.
		var corner:=point(tri[1])
		var across:=(b-corner)/182.*(1+hit*0.08)
		var down:=((corner+b)/2-a)/164.*(1-hit*0.06)
		var origin:=a-across*96-down*13
		draw_set_transform_matrix(Transform2D(across,down,origin+Vector2(1,3)))
		draw_texture(tex("prop_slingshot"),Vector2.ZERO,Color(0,0,0,0.38))
		draw_set_transform_matrix(Transform2D(across,down,origin))
		draw_texture(tex("prop_slingshot"),Vector2.ZERO)
		draw_set_transform(Vector2.ZERO,0,Vector2.ONE)

	for v in host.table.pops:
		var p:=point(v)
		var hit:=s[bays+1]/14 if p.distance_to(Vector2(s[bays+4],s[bays+5]))<2 else 0.
		var radius:float=[15.,13.,17.][int(s[bays])]
		prop("prop_bumper_lit" if hit>0 else "prop_bumper_idle",p,2*radius*Vector2(1.8,1.25)+Vector2(7,-6)*hit)
	var ejector:=point(host.table.pod)
	prop("prop_drop_pod",ejector,Vector2(43,35))
	draw_arc(ejector,22,0,TAU,56,MINT,2,true)
	draw_arc(ejector,25,-PI/2,PI/3,48,GOLD,2,true)
	if lock_frame>=0:
		var charge:=clampf((s[0]-lock_frame+1)/15,0,1)
		soft(ejector,Vector2.ONE*(50+22*charge),Color(MINT,0.6))
		draw_arc(ejector,27,-PI/2,-PI/2+TAU*charge,48,GOLD,3,true)
	for key:String in ["lock","saucer","ramp"]:
		var p:=point(host.table[key])
		prop("prop_drop_pod",p,Vector2(31,23))
		if key=="saucer":label(p.x-16,p.y-16,"SAUCER",10,PAPER)
	var at:=point(host.table.swivel)
	draw_set_transform(at,s[forge+3]+PI/2,Vector2.ONE)
	draw_texture_rect(tex("prop_swivel_cannon"),Rect2(-30,-45,60,60),false)
	if s[forge+4]>0:draw_dashed_line(Vector2(0,-46),Vector2(0,-136),GOLD,2,7)
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	draw_set_transform(point(host.table.spinner),s[c],Vector2.ONE)
	stamp("prop_bumper_idle",Vector2.ZERO,Vector2(25,25))
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	var angle:=float(host.table.arm.x)+s[c+2]*float(host.table.arm.y)
	draw_set_transform(point(host.table.hinge),Vector2(-cos(angle)*1.8,sin(angle)*1.25).angle(),Vector2.ONE)
	draw_texture_rect(tex("prop_flipper_cyber"),Rect2(-6,-5,38,11),false)
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	prop("prop_bumper_idle",point(host.table.post),Vector2(21,16) if s[c+3]>0 else Vector2(8,6))
	prop("prop_drop_target",point(Vector2(32,465)),Vector2(22,17))
	for i:int in host.table.chevrons.size():
		var p:=point(host.table.chevrons[i])
		var lit:=int(host.cyber[12])&(1<<i)
		label(p.x-9,p.y+4,"^",24,MINT if lit else BRASS)
	draw_ice()
	draw_lock_beam()
	draw_bindings()
	draw_revive()
	draw_balls()
	for body in units:
		if body.visible:soft(body.position+Vector2(0,2),Vector2(62,12),Color.BLACK)

func forge_index(s:PackedFloat32Array)->int:
	var rewards:=cabinet_offset(s)+14+3*int(s[11])
	var embers:=rewards+1+3*int(s[rewards])
	return embers+1+3*int(s[embers])+12*int(s[12])+6

func draw_balls()->void:
	var s:PackedFloat32Array=host.data
	var r:RoundView=host.round_state
	for i in r.balls:
		var j:=17+9*i
		var pos:=Vector2(s[j+1],s[j+2])
		var micro:=r.ball(i,RoundView.Ball.MICRO)>0
		var fade:=r.ball(i,RoundView.Ball.FADE)
		var radius:=r.ball(i,RoundView.Ball.RADIUS)*1.8
		var tint:Color=CORE_COLORS[host.ball_core(i)]
		var tail:PackedVector2Array=tails[int(s[j])]
		for k in range(1,tail.size()):
			var strength:=k/4.0*fade
			var trail_color:Color=MINT if micro else tint
			draw_line(tail[k-1],tail[k],Color(trail_color,0.06*strength),4,true)
			draw_line(tail[k-1],tail[k],Color(trail_color,0.23*strength),1.8,true)
		if micro:
			# Include the main ball's outline and ring in the displayed diameter.
			radius+=2.0*0.72
			var blink:=1.0-(1.0-fade)*0.32*(1.0+cos(TAU*fade*2.0))
			draw_circle(pos,radius,Color(MINT,0.67*fade*blink),true,-1,true)
			draw_arc(pos,radius,0,TAU,32,Color(Color.WHITE,0.54*fade),1,true)
		else:
			draw_circle(pos,radius,Color.WHITE,true,-1,true)
			draw_arc(pos,radius,0,TAU,64,Color.BLACK,2.5,true)
			draw_arc(pos,radius+2.0,0,TAU,64,tint,1.25,true)

func draw_lock_beam()->void:
	var r:RoundView=host.round_state
	var x:=r.target_x
	draw_line(Vector2(x,103),Vector2(x,927),Color(GOLD,0.08),7)
	draw_line(Vector2(x,103),Vector2(x,927),Color(GOLD,0.40),1.4,true)
	draw_dashed_line(Vector2(x,103),Vector2(x,927),Color(GOLD,0.85),1.5,12,true)
	for y in [105,650,925]:
		draw_polyline(PackedVector2Array([Vector2(x-6,y-4),Vector2(x,y+2),Vector2(x+6,y-4)]),GOLD,1.8,true)
	draw_arc(Vector2(x,927),8,0,TAU,32,GOLD,1.5,true)

func draw_bindings()->void:
	var r:RoundView=host.round_state
	var anchors:=[point(host.table.drops[1])+Vector2(-3,33),point(host.table.swivel)+Vector2(-51,42),
		point(host.table.pod)+Vector2(30,-24),point(host.table.pops[2])+Vector2(-73,23)]
	var names:=["DROP BANK","RAMP / CANNON","BOOST EJECTOR","BUMPER NEST"]
	for i in r.heroes:
		var p:Vector2=anchors[i]
		var charge:=int(r.hero(i,RoundView.Hero.CHARGE))
		var tint:Color=RoundView.COLORS[i]
		if charge>=5:tint=RED.lerp(GOLD,0.5+0.5*sin(host.data[0]*0.075))
		box(p.x-11,p.y-17,115,38,Color(INK,0.95))
		draw_circle(p,13,INK)
		draw_arc(p,13,0,TAU,40,tint,2,true)
		var icon:Texture2D=registry.textures[RoundView.HERO_KINDS[i]]
		draw_texture_rect(icon,Rect2(p-Vector2(13,14),Vector2(26,27)),false)
		label(p.x+18,p.y-4,RoundView.NAMES[i],11,tint)
		label(p.x+18,p.y+7,"OVERCLOCK" if charge>=5 else names[i],10,PAPER)
		for k in 5:box(p.x+18+k*15,p.y+12,12,4,tint if k<charge else Color("#50556A"))

func draw_revive()->void:
	var r:RoundView=host.round_state
	if r.revive_hits==0:return
	var p:=r.revive_pos
	var green:=Color("#87FFB5")
	soft(p,Vector2.ONE*64,green)
	draw_circle(p,14,INK)
	draw_arc(p,16,0,TAU,42,green,2,true)
	box(p.x-8,p.y-2,16,4,Color.WHITE)
	box(p.x-2,p.y-8,4,16,Color.WHITE)
	box(p.x-54,p.y-42,108,17,INK)
	label(p.x-49,p.y-29,"TRAUMA REVIVE",12,green)
	var hits:=r.revive_hits
	for i in r.balls:
		if not r.ball(i,RoundView.Ball.MICRO) and host.ball_core(i)==3:hits=1
	for i in hits:box(p.x-5*hits+i*10,p.y+20,8,4,green)

func breach(kind:int)->void:
	breach_frame[kind]=int(host.data[0])

func draw_fragments()->void:
	var s:PackedFloat32Array=host.data
	if s.is_empty():return
	for kind in 2:
		var age:=s[0]-int(breach_frame[kind])
		if age>=0 and age<32:
			var center:=point(host.table.crystal_left if kind==0 else host.table.ramp+Vector2(0,9))
			draw_shards(center+Vector2(0,20),age,null,41,tex(ICE[kind]))
	for entry:Array in shattered.values():
		draw_shards(entry[1],s[0]-int(entry[0]),entry[2],entry[3])

# Seven triangles tile the frame exactly. UVs stay in the source strip as
# each piece moves and spins about its own centroid.
const BORDER:=[Vector2(0,0),Vector2(0.56,0),Vector2(1,0),Vector2(1,0.62),Vector2(1,1),Vector2(0,1),Vector2(0,0.53)]
func draw_shards(foot:Vector2,age:float,cell:AtlasTexture,h:float,prop_texture:Texture2D=null)->void:
	var texture:=cell.atlas if cell else (prop_texture if prop_texture else tex(ICE[0]))
	var region:=cell.region if cell else Rect2(Vector2.ZERO,texture.get_size())
	var size:=h/0.86
	var t:=age/60.
	var center:=Vector2(0.49,0.56)
	for i in BORDER.size():
		var a:Vector2=BORDER[i]
		var b:Vector2=BORDER[(i+1)%BORDER.size()]
		var pivot:Vector2=(a+b+center)/3
		var direction:Vector2=(pivot-center).normalized()
		var velocity:=direction*(90.+16.*(i%3))-Vector2(0,140)
		var pos:=foot+(pivot-Vector2(0.5,1-8/region.size.y))*size+velocity*t+Vector2(0,260*t*t)
		fragments.draw_set_transform(pos,t*(2+i%3)*(1 if i%2 else -1),Vector2.ONE)
		var vertices:=PackedVector2Array()
		var uv:=PackedVector2Array()
		for p:Vector2 in [center,a,b]:
			vertices.append((p-pivot)*size)
			uv.append((region.position+p*region.size)/texture.get_size())
		fragments.draw_polygon(vertices,PackedColorArray([Color(1,1,1,1-smoothstep(20,48,age))]),uv,texture)
	fragments.draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
