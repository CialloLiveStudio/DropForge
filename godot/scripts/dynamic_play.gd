extends "res://scripts/forge_art.gd"

var pool:=preload("res://scripts/animated_unit_pool.gd").new()
var trail:=preload("res://scripts/sandevistan_trail.gd").new()
var breach_frame:=[-100,-100]
var last_whoosh:=-60
var registry=pool.registry
var units:Array[AnimatedSprite2D]=pool.units
var bumpers:Array[Sprite2D]=[]
var tails:Dictionary={}
var death_frames:Dictionary={}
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
	for p in host.table.pops:
		bumpers.append(sprite("prop_bumper_idle",point(p),Vector2.ONE,self))

func unit_details(s:PackedFloat32Array)->int:
	var rewards:=cabinet_offset(s)+14+3*int(s[11])
	var embers:=rewards+1+3*int(s[rewards])
	return embers+1+3*int(s[embers])

func update_effects()->void:
	var s:PackedFloat32Array=host.data
	var sample_trail:=trail.sample(int(s[0]))
	var seen:Dictionary={}
	for i in int(s[11]):
		var j:=17+9*i
		var id:=int(s[j])
		var pos:=Vector2(s[j+1],s[j+2])
		var tail:PackedVector2Array=tails.get(id,PackedVector2Array())
		if tail.size()>0 and tail[-1].distance_to(pos)>45:tail.clear()
		if sample_trail and tail.size()>0:
			var core:int=host.ball_core(i)
			var speed:=pos.distance_to(tail[-1])
			if speed>(2.0 if core==0 or host.cyber[10]>0 else 7.0):
				var image:=tex(CORES[core])
				trail.emit(image,tail[-1],ball_size()/image.get_size())
				if core==0 and s[0]-last_whoosh>=42:
					last_whoosh=int(s[0])
					host.audio.play_cue("Sandy")
		tail.append(pos)
		if tail.size()>6:tail.remove_at(0)
		seen[id]=tail
	tails=seen
	var bays:=29+int(s[11])*9
	for bumper in bumpers:
		var hit:=s[bays+1]/14 if bumper.position.distance_to(Vector2(s[bays+4],s[bays+5]))<2 else 0.
		bumper.texture=tex("prop_bumper_lit" if hit>0 else "prop_bumper_idle")
		var radius:float=[15.,13.,17.][int(s[bays])]
		bumper.scale=(2*radius*Vector2(1.8,1.25)+Vector2(7,-6)*hit)/bumper.texture.get_size()
		bumper.material=pool.flash if hit>=0.90 else null
	var unit_start:=bays+24
	var count:=int(s[12])
	var anim:=forge_offset(s)+5
	remember_deaths(s,anim+6*count)
	fragments.queue_redraw()
	pool.resize_active(count)
	for i in count:
		var j:=unit_start+i*9
		pool.pose(i,int(s[j+2]),Vector2(s[j],s[j+1]),s[j+3]>0,int(s[anim+2]),s[anim+3],s[j+5]>0)
		anim+=6
	var tail:=unit_details(s)+12*count
	for k in int(s[tail+3]):
		var z:=tail+4+8*k
		if int(s[z])!=1 or int(s[z+7])<0:continue
		var path:=jaunt_path(int(s[z+1]),s[z+2],s[z+3],s[z+4])
		var progress:=(1-s[z+5]/s[z+6])*(path.size()-1)
		var segment:=mini(int(progress),path.size()-2)
		units[int(s[z+7])].position=path[segment].lerp(path[segment+1],fmod(progress,1))

	for k in int(s[tail+3]):
		var zone:=tail+4+k*8
		var caster:=int(s[zone+7])
		var casting:=int(s[zone])==1 or s[zone+6]-s[zone+5]<14
		if sample_trail and casting and caster>=0 and caster<count:
			var body:=units[caster]
			var image:=body.sprite_frames.get_frame_texture(body.animation,body.frame)
			var center:=body.position+((body.offset+image.get_size()/2)*body.scale).rotated(body.rotation)
			trail.emit(image,center,body.scale,body.rotation)

func ball_size()->Vector2:
	return float(host.table.ball_radius)*2*Vector2(1.8,1.25)+Vector2(8,8)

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
		elif kind==2:
			draw_arc(p,26+5*sin(host.data[0]*0.12),0,TAU,32,MINT,2)
	var arcs:=1+5*int(f[0])
	for i in int(f[arcs]):
		var j:=arcs+1+i*7
		draw_line(Vector2(f[j+1],f[j+2]),Vector2(f[j+3],f[j+4]),RED if f[j+6]==0 else MINT,2)

func death_key(s:PackedFloat32Array,j:int)->Vector3:
	return Vector3(s[0]-s[j+4],s[j+1],s[j+3])

func remember_deaths(s:PackedFloat32Array,events:int)->void:
	var active:Dictionary={}
	for i in int(s[events]):
		var j:=events+1+5*i
		if int(s[j])!=3:continue
		var key:=death_key(s,j)
		var kind:=int(s[j+1])
		if death_frames.has(key):
			active[key]=death_frames[key]
			continue
		# Death carries archetype and X but no entity ID. Resolve the closest
		# previous pose before compacted FFI rows reuse those pool slots.
		var frame:AtlasTexture=registry.textures[kind]
		var ground:=946.
		var nearest:=INF
		for k in pool.used:
			var body:=units[k]
			var distance:=absf(body.position.x-s[j+3])
			if body.sprite_frames==registry.frames[kind] and distance<nearest:
				frame=body.sprite_frames.get_frame_texture(body.animation,body.frame)
				ground=body.position.y
				nearest=distance
		active[key]=[frame,ground]
	death_frames=active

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
	var forge:=forge_offset(s)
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
		if int(s[forge+2])&(1<<i):
			prop("prop_siege_crystal",point([host.table.crystal_left,host.table.crystal_right][i]),Vector2(58,46))
	for p in bumpers:soft(p.position+Vector2(1,7),p.scale*p.texture.get_size(),Color.BLACK)
	prop("prop_drop_pod",point(host.table.pod),Vector2(52,45))
	for key:String in ["lock","saucer","ramp"]:
		var p:=point(host.table[key])
		var active:=key=="lock" and s[7]>0
		prop("prop_drop_pod",p,Vector2(31,23))
		label(p.x-16,p.y-16,key.to_upper(),10,MINT if active else PAPER)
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
	draw_triggers(s,c,bays)
	draw_battle(s,bays,forge)
	for i in int(s[11]):
		var j:=17+9*i
		var pos:=Vector2(s[j+1],s[j+2])
		var tail:PackedVector2Array=tails[int(s[j])]
		for k in range(1,tail.size()):draw_line(tail[k-1],tail[k],Color(MINT,0.08*k),1+k*0.4)
		if int(s[j+7])==MAGNETIC_MODE:soft(point(host.table.pod),Vector2(78,50),MINT)
		var hold:=s[c+16+3*i]
		if hold>=0:draw_arc(point(host.table.saucer),15,-PI/2,-PI/2+TAU*hold,18,GOLD,1.2)
		if int(s[j+7])==0:
			soft(pos-Vector2(0,58),Vector2(21,125),MINT)
			for k in 3:label(pos.x-5,pos.y-fmod(s[0]*0.7+k*32,96),"^",17,GOLD)
		prop(CORES[host.ball_core(i)],pos,ball_size())

func draw_battle(s:PackedFloat32Array,bays:int,forge:int)->void:
	var j:=bays+24
	for i in int(s[12]):
		var foot:=units[i].position
		var h:float=registry.heights[int(s[j+2])]
		soft(Vector2(foot.x,clampf(foot.y,935,957)),Vector2(h*0.7,14),Color.BLACK)
		if s[j+6]>0:soft(foot-Vector2(0,80),Vector2(24,200),MINT if foot.x<480 else ORANGE)
		if not int(s[j+5]) and s[j+4]<0.65:
			var top:=foot-Vector2(12,h+3)
			draw_line(top,top+Vector2(24,0),INK,2)
			draw_line(top,top+Vector2(24*s[j+4],0),MINT if s[j+3]>0 else RED,2)
		j+=9
	for i in int(s[13]):
		var t:=1-s[j+2]/12
		var arc:=42 if int(s[j+3]) in [5,13,18] else 5
		var from:=Vector2(s[j],898)
		var to:=Vector2(s[j+1],898)
		var p:=from.lerp(to,t)-Vector2(0,arc*sin(PI*t))
		if int(s[j+3]) in [7,8]:draw_line(from,to,MINT,2)
		else:stamp("prop_ball_chrome",p,Vector2(10,7))
		j+=4
	for i in int(s[14]):
		var extent:=maxf(8,s[j+1]*(1-s[j+2]/24))
		soft(Vector2(s[j],945),Vector2(extent*2,extent*0.55),GOLD)
		j+=3
	var events:=forge+5+6*int(s[12])
	for i in int(s[events]):
		j=events+1+5*i
		var kind:=int(s[j])
		var age:=s[j+4]
		var target:=Vector2(s[j+3],946)
		var origin:=Vector2(target.x,s[j+2])
		var t:=clampf(age/18,0,1)
		match kind:
			0,8:
				var landing:=clampf(age/30,0,1) if kind==8 else t
				draw_line(origin,target,Color(ORANGE if target.x>480 else MINT,0.3),4)
				stamp("prop_drop_pod",origin.lerp(target,landing*landing),Vector2(22,32))
			1,2:
				draw_line(origin,target,Color(MINT,0.55*(1-t)),(14 if kind==1 else 38)*(1-t)+1)
				draw_line(origin,target,Color(PAPER,1-t),2)
			6:label(302,412,"BANK CLEAR",15,GOLD)
			7:soft(Vector2(s[j+1],936).lerp(target-Vector2(0,38),t),Vector2(70,58)*(1-t*0.8),MINT)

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
	var events:=forge_offset(s)+5+6*int(s[12])
	for i in int(s[events]):
		var j:=events+1+5*i
		if int(s[j])==3:
			var pose:Array=death_frames[death_key(s,j)]
			draw_shards(Vector2(s[j+3],pose[1]),s[j+4],pose[0],registry.heights[int(s[j+1])])
		elif int(s[j])==5:
			draw_shards(Vector2(s[j+1],s[j+2]),s[j+4],null,46)

# Seven triangles tile the frame exactly. UVs stay in the source strip as
# each piece moves and spins about its own centroid.
const BORDER:=[Vector2(0,0),Vector2(0.56,0),Vector2(1,0),Vector2(1,0.62),Vector2(1,1),Vector2(0,1),Vector2(0,0.53)]
func draw_shards(foot:Vector2,age:float,cell:AtlasTexture,h:float,prop_texture:Texture2D=null)->void:
	var texture:=cell.atlas if cell else (prop_texture if prop_texture else tex("prop_siege_crystal"))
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


func draw_triggers(s:PackedFloat32Array,c:int,bays:int)->void:
	for i in 2:
		if not int(s[c+6])&(1<<i):prop("prop_drop_pod",Vector2([300,484][i],939),Vector2(25,19))
	var split:=clampf(s[-2],4,716)
	draw_line(Vector2(4,961),Vector2(split,961),Color(MINT,0.55),2)
	draw_line(Vector2(split,961),Vector2(716,961),Color(RED,0.55),2)
	if s[SURGE_TIME]>0:soft(Vector2(lerpf(24,696,1-s[SURGE_TIME]/60),927),Vector2(104,94),MINT)
	if s[-4]>0:soft(Vector2(24+(36-s[-4])*18,912),Vector2(100,82),MINT)
	var rewards:=c+14+3*int(s[11])
	for i in int(s[rewards]):
		var j:=rewards+1+i*3
		var t:=s[j+1]/54
		var pos:=Vector2(s[j],938).lerp(Vector2(650,38),t)-Vector2(0,38*sin(PI*t))
		stamp("prop_ball_chrome",pos,Vector2(8,8),GOLD)
	var embers:=rewards+1+3*int(s[rewards])
	for i in int(s[embers]):
		var j:=embers+1+i*3
		soft(Vector2(s[j],lerpf(s[j+1],946,pow(s[j+2]/20,1.5))),Vector2(12,27),RED)
	for i in range(1,4):
		var j:=bays+6*i
		if s[j+1]>0:soft(Vector2(s[j+4],s[j+5]),Vector2(40,38)*s[j+1]/14,GOLD)
	var forge:=forge_offset(s)
	for i in int(s[12]):
		if s[forge+6+6*i]>=0:
			var foot:=units[i].position
			var h:float=registry.heights[int(s[bays+26+9*i])]
			draw_arc(foot-Vector2(0,h*0.49),h*0.54,0,TAU,40,Color(RED,0.65),2)
