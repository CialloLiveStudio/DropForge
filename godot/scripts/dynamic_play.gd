extends "res://scripts/forge_art.gd"

var registry:=preload("res://scripts/sprite_registry.gd").new()
var sparks:=PackedVector2Array()
var speed:=PackedVector2Array()
var life:=PackedByteArray()
var cursor:=0
var tails:Dictionary={}
var arrows:Array[Sprite2D]=[]
var halos:Array[Sprite2D]=[]
var rift:Array[Sprite2D]=[]
var charged:Sprite2D
var wave:Sprite2D
var units:Array[Sprite2D]=[]
var flashes:Array[Sprite2D]=[]
var pulse:=ShaderMaterial.new()
var flash:=ShaderMaterial.new()
var add:=CanvasItemMaterial.new()

func _ready()->void:
	sparks.resize(64)
	speed.resize(64)
	life.resize(64)
	pulse.shader=preload("res://shaders/glass_pulse.gdshader")
	flash.shader=preload("res://shaders/hit_flash.gdshader")
	add.blend_mode=CanvasItemMaterial.BLEND_MODE_ADD
	for item in host.table.chevrons:
		var p:=point(item)
		var glow:=sprite("glow_gold",p,Vector2(54,32),self)
		glow.material=add
		glow.show_behind_parent=true
		halos.append(glow)
		var arrow:=sprite("chevron_idle",p,Vector2(44,21),self)
		arrow.show_behind_parent=true
		arrows.append(arrow)
	charged=sprite("lock",point(host.table.lock),Vector2(25,20),self)
	charged.material=pulse
	charged.show_behind_parent=true
	for c:Color in [MINT,RED]:
		var bar:=sprite("rift",Vector2.ZERO,Vector2.ONE,self)
		bar.modulate=c
		bar.material=pulse
		rift.append(bar)
	wave=sprite("glow_emerald",Vector2.ZERO,Vector2(104,94),self)
	wave.material=add
	for i in 4:
		var f:=sprite("module_00",Vector2.ZERO,Vector2.ONE,self)
		f.material=flash
		flashes.append(f)

func update_effects()->void:
	var s:PackedFloat32Array=host.data
	pulse.set_shader_parameter("phase",s[0]*0.078)
	for i in arrows.size():
		var lit:=int(s[SPOTLIGHT])&(1<<i)
		arrows[i].texture=tex("chevron_lit" if lit else "chevron_idle")
		arrows[i].material=pulse if lit else null
		halos[i].visible=lit!=0 or s[SURGE_TIME]>0
		halos[i].modulate.a=0.40 if lit else 0.20
	charged.visible=s[7]>0
	var split:=clampf(s[-2],536,1268)
	for i in 2:
		var width:=split-536 if i==0 else 1268-split
		rift[i].position=Vector2(536+width/2 if i==0 else split+width/2,537)
		rift[i].scale=Vector2(width,5)/rift[i].texture.get_size()
	wave.visible=s[SURGE_TIME]>0
	wave.position=Vector2(lerpf(548,1250,1-s[SURGE_TIME]/60),503)
	var seen:=PackedInt32Array()
	for i in int(s[11]):
		var j:=17+9*i
		var id:=int(s[j])
		var pos:=Vector2(s[j+1],s[j+2])
		var tail:PackedVector2Array=tails.get(id,PackedVector2Array())
		if tail.size()>0 and tail[-1].distance_to(pos)>45:tail.clear()
		tail.append(pos)
		if tail.size()>6:tail.remove_at(0)
		tails[id]=tail
		seen.append(id)
	for id in tails.keys():
		if not seen.has(id):tails.erase(id)
	for i in life.size():
		if life[i]>0:
			life[i]-=1
			sparks[i]+=speed[i]
			speed[i].y+=0.10
	var bays:=29+int(s[11])*9
	for i in 4:
		var j:=bays+6*i
		var f:=flashes[i]
		f.visible=s[j+1]>=12
		if f.visible:
			f.position=Vector2(s[j+4],s[j+5])
			f.texture=tex("module_%02d"%int(s[j]))
			f.scale=Vector2(18,13)/f.texture.get_size()
	var n:=bays+24
	var burst:=n+int(s[12])*9+int(s[13])*4
	for i in int(s[14]):
		if int(s[burst+2]) in [12,22]:
			for k in 6:
				sparks[cursor]=Vector2(s[burst],514)
				speed[cursor]=Vector2(k-2.5,-1-float(k%3)*0.7)
				life[cursor]=12
				cursor=(cursor+1)%life.size()
		burst+=3
	var extra:=unit_details(s)
	while units.size()<int(s[12]):
		var body:=Sprite2D.new()
		add_child(body)
		units.append(body)
	for i in units.size():
		var u:=units[i]
		u.visible=i<int(s[12])
		if not u.visible:continue
		var j:=n+9*i
		var kind:=int(s[j+2])
		var tier:=int(s[j+5])
		var rank_bonus:=maxf(0,s[extra+5*int(s[12])+7*i]-1)*0.025
		registry.apply(u,kind,1.0+rank_bonus)
		u.z_index=3 if tier>0 else 2
		var stride:=absf(sin(s[j]*0.35))*1.8 if s[j+6]==0 and s[j+8]==0 else 0.0
		u.position=Vector2(s[j],s[j+1]-stride)
		var state:=extra+5*int(s[12])+7*i
		if kind in [4,6,11]:u.position.y-=3+2*sin(s[0]*0.08+i)
		if kind==10 and s[state+3]>0:
			u.position.y-=12*sin(PI*s[state+3]/22)
		u.position.x+=sin(s[0]*2.2+i)*minf(2,s[extra+5*i+3])
		var cool:=s[forge_offset(s)+5+2*i]
		var slash:=s[extra+5*i+4]
		var dir:=1 if s[j+3]>0 else -1
		var wind:=clampf((10-cool)/9,0,1) if cool>0 and cool<10 else 0.0
		u.rotation=deg_to_rad(dir*(18*slash/6-14*wind+stride))
		u.scale*=Vector2(1+0.035*stride-0.12*wind,1-0.025*stride+0.055*wind)
		u.position.x+=dir*(slash*1.5-3*s[extra+5*i+3])
		u.material=flash if s[extra+5*i+3]>0 else null

	# Move the caster sprite along the slash path. The simulation reserves its safe return point.
	var tail:=extra+12*int(s[12])
	for k in int(s[tail+3]):
		var z:=tail+4+8*k
		if int(s[z])!=1 or int(s[z+7])<0:continue
		var path:=jaunt_path(int(s[z+1]),s[z+2],s[z+3],s[z+4])
		var progress:=(1-s[z+5]/s[z+6])*(path.size()-1)
		var j:=mini(int(progress),path.size()-2)
		units[int(s[z+7])].position=path[j].lerp(path[j+1],fmod(progress,1))

func unit_details(s:PackedFloat32Array)->int:
	var rewards:=cabinet_offset(s)+14+3*int(s[11])
	var embers:=rewards+1+3*int(s[rewards])
	return embers+1+3*int(s[embers])

func _draw()->void:
	var s:PackedFloat32Array=host.data
	var c:=cabinet_offset(s)
	var bats:=17+9*int(s[11])
	var proj:=Vector2(1.25,1.45)
	for i in 3:
		var j:=bats+4*i
		var a:=Vector2(s[j],s[j+1])
		var axis:=((Vector2(s[j+2],s[j+3])-a)/proj).normalized()
		draw_set_transform_matrix(Transform2D(axis*proj,axis.orthogonal()*proj,a))
		draw_texture(tex(["flipper_left","flipper_right","flipper_upper"][i]),Vector2(-8,-10))
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	var bays:=bats+12
	for k in 3:
		var d:=bays+12
		var v:Vector2=host.target_points[k]
		if not int(s[d+3])&(1<<k):
			stamp("drop_target",v+Vector2(0,3),Vector2(25,32))
		stamp("ball_t3" if int(s[-1])&(1<<k) else "center_post",host.lane_points[k],Vector2(8,7),MINT if int(s[-1])&(1<<k) else BRASS)
		if int(s[16])==k:stamp("chevron_lit",host.lane_points[k]-Vector2(0,13),Vector2(13,8))
	draw_set_transform(point(host.table.spinner),s[c],Vector2.ONE*0.77)
	draw_texture(tex("windmill"),Vector2(-24,-24))
	var angle:=float(host.table.arm.x)+s[c+2]*float(host.table.arm.y)
	var axis:=Vector2(-cos(angle),sin(angle))
	draw_set_transform_matrix(Transform2D(axis*proj,axis.orthogonal()*proj,point(host.table.hinge)))
	draw_texture(tex("diverter_gate"),Vector2(-8,-10))
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	stamp("center_post",point(host.table.post),Vector2(22,15) if s[c+3]>0 else Vector2(8,5))
	stamp("kickback",project_point(Vector2(32,465)),Vector2(16,17),Color.WHITE if s[c+4]>0 else STEEL)
	for i in 2:
		if not int(s[c+6])&(1<<i):stamp("supply_crate",Vector2([833,1021][i],511),Vector2(32,32))
	draw_fortress(s,bays)
	var rewards:=c+14+3*int(s[11])
	for i in int(s[rewards]):
		var n:=rewards+1+i*3
		var t:=s[n+1]/54
		var pos:=Vector2(s[n],508).lerp(Vector2(1150,66),t)-Vector2(0,38*sin(PI*t))
		stamp("ball_t4",pos,Vector2(8,8))
	var embers:=rewards+1+3*int(s[rewards])
	for i in int(s[embers]):
		var n:=embers+1+i*3
		stamp("glow_crimson",Vector2(s[n],lerpf(s[n+1],524,pow(s[n+2]/20,1.5))),Vector2(12,27))
	var j:=bays+24
	var extra:=unit_details(s)
	for i in int(s[12]):
		var pos:=Vector2(s[j],s[j+1])
		var ally:=s[j+3]>0
		var tier:=int(s[j+5])
		var status:=extra+5*i
		if s[j+6]>0 and int(s[j+7]) in [1,TACTICAL_METEOR]:
			var height:=clampf(pos.y-s[status+2],8,90)
			stamp("glow_gold",pos-Vector2(0,height/2),Vector2(22,height))
			stamp("slash_emerald",pos-Vector2(2,height/2),Vector2(12,height))
		if s[status+4]>0 and int(s[j+2])==9:
			stamp("slash_emerald",pos+Vector2(18,-20),Vector2(27,16))
		if s[status+4]>0:
			stamp("slash_emerald" if ally else "slash_crimson",pos+Vector2(12 if ally else -12,-10),Vector2(22,16))
		if not tier and s[j+4]<0.65:
			var size:=registry.heights[int(s[j+2])]/40.
			var bar:=pos-Vector2(11*size,42*size+2)
			box(bar.x,bar.y,22*size,1.5,INK)
			box(bar.x,bar.y,22*size*clampf(s[j+4],0,1),1.5,STEEL if ally else Color("#a37976"))
		j+=9
	for i in int(s[13]):
		var t:=1-s[j+2]/12
		var style:=int(s[j+3])
		var start:=Vector2(s[j],488)
		var end:=Vector2(s[j+1],488)
		if style in [7,8]:
			stamp("rift",(start+end)/2,Vector2(maxf(2,start.distance_to(end)),3 if style==7 else 1.8),MINT)
		else:
			var arc:=42 if style in [5,13,18] else 5
			draw_set_transform(start.lerp(end,t)-Vector2(0,arc*sin(PI*t)),0 if start.x<end.x else PI,Vector2.ONE)
			var key:="ball_t2" if style in [4,11] else "ball_t1" if style in [5,13,18] else "arrow"
			stamp(key,Vector2.ZERO,Vector2(18,5) if key=="arrow" else Vector2(8,8),MINT if style<14 else RED)
			draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
		j+=4
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	for i in int(s[14]):
		var extent:=maxf(8,s[j+1]*(1-s[j+2]/24))
		stamp("glow_gold",Vector2(s[j],517),Vector2(extent*2,extent*0.55))
		j+=3
	for i in life.size():
		if life[i]>0:stamp("ball_t4",sparks[i],Vector2(2,3))
	if s[-4]>0:
		stamp("glow_emerald",Vector2(550+(36-s[-4])*15,501),Vector2(100,82))
	for i in int(s[11]):
		j=17+9*i
		var pos:=Vector2(s[j+1],s[j+2])
		var tail:PackedVector2Array=tails[int(s[j])]
		if int(s[j+7])==MAGNETIC_MODE:
			stamp("glow_emerald",point(host.table.pod),Vector2(78,50))
		var hold:=s[c+16+3*i]
		if hold>=0:
			draw_arc(point(host.table.saucer),15,-PI/2,-PI/2+TAU*hold,18,GOLD,1.2)
		for k in range(1,tail.size()):
			draw_line(tail[k-1],tail[k],Color(MINT,0.06+k*0.055),1+k*0.4)
		if int(s[j+7])==0 and s[extra+12*int(s[12])]>0:
			draw_ready_lane(pos,s[extra+12*int(s[12])+1])
			pos.y-=1.5+1.5*sin(s[0]*0.08)
		var size:=float(host.table.ball_radius)*2*Vector2(1.25,1.45)
		stamp("glow_emerald",pos,size*1.9,CLASS_COLORS[int(s[j+8])])
		stamp("ball_shadow",pos+Vector2(2,3),size*1.6)
		stamp("ball_t%d"%int(s[j+3]),pos,size*32/30)

func draw_ready_lane(seat:Vector2,age:float)->void:
	var breath:=0.5+0.5*cos(age*0.08)
	box(seat.x-8,seat.y-155,16,153,Color(MINT.lerp(GOLD,breath),0.12+0.1*breath))
	stamp("glow_emerald",seat-Vector2(0,75),Vector2(21,152),Color(1,1,1,0.48+0.3*breath))
	stamp("glow_gold",seat-Vector2(0,57),Vector2(16,125))
	for i in 4:
		stamp("plunger_chevron",seat-Vector2(0,16+fmod(age*0.73+i*33,132)),Vector2(15,9))
	stamp("glow_gold",seat,Vector2.ONE*(27+9*breath))
	if age<33:
		draw_arc(seat,6+age*0.75,0,TAU,32,Color(GOLD,1-age/33),2)

func draw_fortress(s:PackedFloat32Array,bays:int)->void:
	var f:=forge_offset(s)
	var recoil:=Vector3.ZERO
	var angle:=s[f+3]
	var at:=point(host.table.swivel)
	draw_set_transform(at,angle,Vector2.ONE)
	draw_texture_rect(tex("swivel_barrel"),Rect2(-9,-11,49,25),false)
	if s[f+4]>0:draw_dashed_line(Vector2(41,0),Vector2(137,0),GOLD,2,7)
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	for k in 2:
		if int(s[f+2])&(1<<k):
			var pos:=point([host.table.crystal_left,host.table.crystal_right][k])
			stamp("glow_crimson",pos,Vector2(52,58))
			stamp("siege_crystal",pos,Vector2(27,38))
	for item in host.table.pops:
		var pos:=point(item)
		var squash:=s[bays+1]/14 if pos.distance_to(Vector2(s[bays+4],s[bays+5]))<2 else 0.0
		stamp("module_%02d"%int(s[bays]),pos,Vector2(47+6*squash,52-7*squash))
	for i in int(s[12]):
		if s[f+6+2*i]>=0:
			var j:=bays+24+9*i
			var height:=registry.heights[int(s[j+2])]
			var pos:=Vector2(s[j],s[j+1]-height*0.49)
			draw_arc(pos,height*0.54,0,TAU,12,Color(RED,0.65),3)
	var events:=f+5+2*int(s[12])
	var mounts:=[Vector2(522,214),Vector2(522,463),Vector2(522,554)]
	for i in int(s[events]):
		var j:=events+1+5*i
		var kind:=int(s[j])
		var age:=s[j+4]
		var target:=Vector2(s[j+3],524 if kind>=3 else 502)
		if kind==4 and age<14:
			stamp("glow_gold",target,Vector2(180,120)*(1-age/14))
		if kind==6:
			label(157,434,"BANK CLEAR  /  JACKPOT",16,GOLD)
			continue
		if kind>=3:
			shards(target,age)
			if kind==5:shards(Vector2(s[j+1],s[j+2]),age)
			continue
		var barrel:=mini(kind,1)
		var mount:Vector2=mounts[barrel]
		var muzzle:=mount+Vector2(50,0).rotated(-0.22 if barrel==0 else 0.04)
		var t:=age/18
		recoil[barrel]=maxf(recoil[barrel],1-t)
		draw_line(Vector2(s[j+1],s[j+2]),mount,Color(GOLD,(1-t)*0.7),2)
		stamp("glow_gold",muzzle,Vector2(58,42)*(1-t))
		if kind==0:
			stamp("mortar_shell",muzzle.lerp(target,t)-Vector2(0,96*sin(PI*t)),Vector2(22,27))
		else:
			var end:=Vector2(1262,target.y-22)
			draw_line(muzzle,end,Color(MINT,(1-t)*0.48),(10 if kind==1 else 25)*(1-t)+1)
			draw_line(muzzle,end,Color(PAPER,1-t),2)
		shards(target,age)
	if s[-4]>0:
		recoil.z=s[-4]/36
		stamp("surge_wave",mounts[2]+Vector2(50+(36-s[-4])*14,-32),Vector2(84,110))
	for k in 3:
		draw_set_transform(mounts[k]-Vector2(recoil[k]*8,0),[-0.22,0.04,-0.12][k]+0.08*recoil[k],Vector2.ONE)
		draw_texture_rect(tex(["mortar_barrel","pulse_barrel","shock_barrel"][k]),Rect2(-9,-16,61,32),false)
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)

func shards(at:Vector2,age:float)->void:
	for i in 8:
		var t:=age/60.0
		var vy:=105+17*(i%4)
		var period:=2*vy/600.0
		var u:=minf(t,period)
		var y:float=-vy*u+300*u*u
		if t>period:
			u=minf(t-period,period*0.48)
			y=-vy*0.48*u+300*u*u
		var pos:=at+Vector2((i-3.5)*28*t,y)
		stamp("shard",pos,Vector2(8,12),Color(0.36,0.40,0.45,1-age/48) if i%2 else Color(1,1,1,1-age/48))
