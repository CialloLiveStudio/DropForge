extends "res://scripts/forge_art.gd"

const SHEETS:=["enemy_heavy_sheet","enemy_archer_sheet","enemy_hound_sheet","enemy_boss_walk"]
const NAMES:=["HEAVY","LASER DRONE","HOUND","ADAM","L / CANNON","R / SHIELD CORE"]
var tails:Dictionary={}
var ghosts:=PackedVector2Array()

func _ready()->void:
	var mat:=ShaderMaterial.new()
	mat.shader=preload("res://shaders/combat_sprite.gdshader")
	material=mat

func reset()->void:
	tails.clear()
	ghosts.clear()

func sample()->void:
	var next:Dictionary={}
	for j in range(0,host.balls.size(),B.STRIDE):
		var id:=int(host.balls[j+B.ID])
		var points:PackedVector2Array=tails.get(id,PackedVector2Array())
		var p:=vec(host.balls,j+B.X)
		if points.is_empty() or points[-1]!=p:
			points.append(p)
			if points.size()>5:points.remove_at(0)
		next[id]=points
	tails=next
	if host.state[R.DASH]>0:
		ghosts.append(vec(host.balls,B.X))
		if ghosts.size()>8:ghosts.remove_at(0)
	else:ghosts.clear()

func _draw()->void:
	if host.state.is_empty():return
	var t:Dictionary=host.table
	var s:PackedFloat32Array=host.state
	var alive:=0
	for j in range(0,host.enemies.size(),E.STRIDE):
		if host.enemies[j+E.HP]>0:alive+=1
	label(177,104,"TACTICAL PINBALL",12,STEEL)
	label(175,137,"NEUTRALIZE "+("ADAM" if int(s[R.FLAG])==5 else "FORMATION"),23,PAPER)
	label(501,106,"CONTACTS",11,STEEL)
	label(501,135,"%02d"%alive,24,RED)
	box(177,149,380,1,EDGE)
	for i in 3:
		var down:=s[R.DROPS+i]>0
		stamp("prop_drop_target",t.drops[i],Vector2(42,30),STEEL.darkened(.5) if down else PAPER)
	for i in 3:
		var pivot:Vector2=[t.pivot_l,t.pivot_r,t.pivot_u][i]
		var tip:=vec(s,R.TIPS+i*2)
		draw_set_transform(pivot,(tip-pivot).angle(),Vector2.ONE)
		draw_texture_rect(tex("prop_flipper_cyber"),Rect2(-9,-10,pivot.distance_to(tip)+18,20),false)
		draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	draw_set_transform(t.spinner,s[R.SPINNER],Vector2.ONE)
	box(-15,-3,30,6,MINT)
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	# Kickback sensor at Rust table position (32,465), relative to FEED.
	var kicker:Vector2=t.feed+Vector2(32-392,465-458)*1.8
	draw_arc(kicker,7,PI,TAU,24,MINT if s[R.KICKBACK]>0 else EDGE,2,true)
	if int(host.balls[B.MODE])==0:
		for i in 3:
			var p:Vector2=t.feed-Vector2(0,33+i*15)
			draw_polyline(PackedVector2Array([p+Vector2(-9,5),p+Vector2(0,-3),p+Vector2(9,5)]),GOLD,2,true)
		draw_set_transform(t.feed+Vector2(6,-91),-PI/2,Vector2.ONE)
		label(0,0,"NEW BALL READY",13,GOLD)
		draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	box(t.feed.x-10,t.feed.y+20,20,6+s[R.POWER]*16,STEEL)
	var anchors:=[t.drops[2]+Vector2(18,-12),t.pod+Vector2(-45,-45),t.pops[1]+Vector2(21,-21),t.ramp+Vector2(-39,16)]
	for i in 4:
		var p:Vector2=anchors[i]
		label(p.x,p.y,["DROP BANK","HACK NODE","BUMPER NEST","POWER RAMP"][i],11,TINTS[i])
		pips(p+Vector2(0,5),i,10)
	for i in range(0,host.field.size(),I.STRIDE):
		var p:=vec(host.field,i+I.X)
		stamp("prop_ice_bomb" if host.field[i]==0 else "prop_em_well",p,Vector2.ONE*host.field[i+I.RADIUS]*2)
		label(p.x+16,p.y,"%.1fs"%host.field[i+I.LIFE],11,MINT)
	for j in range(0,host.enemies.size(),E.STRIDE):
		draw_enemy(j)
	if s[R.BARRIER]>0:
		draw_line(t.barrier_l,t.barrier_r,Color(GOLD,.19),12,true)
		draw_line(t.barrier_l,t.barrier_r,GOLD,3,true)
		for i in int(s[R.BOUNCES]):box(t.barrier_l.x+44+14*i,t.barrier_l.y+6,10,3,GOLD)
	if s[R.AIM]>0:
		box(0,76,720,900,Color(MINT,.055))
		var start:=vec(host.balls,B.X)
		var dir:=Vector2.from_angle(s[R.ANGLE])
		var distance:=146.0
		for j in range(0,host.enemies.size(),E.STRIDE):
			var offset:=vec(host.enemies,j+E.X)-start
			if host.enemies[j+E.HP]>0 and offset.dot(dir)>0 and absf(offset.cross(dir))<host.enemies[j+E.RADIUS]:
				distance=minf(distance,offset.dot(dir)-host.enemies[j+E.RADIUS])
				break
		var end:=start+dir*maxf(25,distance)
		draw_line(start,end,GOLD,2,true)
		draw_colored_polygon(PackedVector2Array([end,end-dir*16+dir.orthogonal()*6,end-dir*16-dir.orthogonal()*6]),GOLD)
	draw_balls()

func draw_enemy(j:int)->void:
	var e:PackedFloat32Array=host.enemies
	if e[j+E.HP]<=0:return
	var p:=vec(e,j+E.X)
	var radius:=e[j+E.RADIUS]
	var kind:=int(e[j])
	var part:=kind>=4
	var danger:=e[j+E.RED]>0
	var tint:=MINT if part else (RED if danger else Color("#E6989B"))
	var pulse:=.76+.24*cos(e[j+E.COUNTDOWN]*7) if danger else .65
	draw_circle(p,radius,Color(tint,.12),true,-1,true)
	draw_arc(p,radius,0,TAU,72,Color(tint,pulse),2,true)
	if not part:
		draw_arc(p,radius+5,-PI/2,-PI/2+TAU*clampf(e[j+E.COUNTDOWN]/e[j+E.PERIOD],0.001,1),64,tint,2.5,true)
	var side:=radius*(2.95 if kind==3 else 2.55)
	var rect:=Rect2(p-Vector2(side/2,side*.83),Vector2.ONE*side)
	var hit:bool=host.fx.flashes.get(j,0.0)>0
	var color:=Color(1,0,1,1) if hit else Color.WHITE
	if part:
		stamp("prop_swivel_cannon" if kind==4 else CORES[2],p-Vector2(0,6),Vector2.ONE*(radius*2),color)
	else:cell(SHEETS[kind],rect,0,color)
	if e[j+E.SHIELD]>0:
		draw_arc(p,radius+1,PI/6,5*PI/6,34,MINT if kind==0 else RED,5,true)
	var y:=p.y+radius+11
	var x:=p.x-radius
	box(x,y,radius*2,3,EDGE)
	box(x,y,radius*2*e[j+E.HP]/e[j+E.MAX_HP],3,tint)
	if e[j+E.STUN]>0 or e[j+E.VULNERABLE]>0:
		box(x,y+4,radius*2,2,MINT)
	var text:String=NAMES[kind]
	if kind==1:
		y=p.y-radius-28
	if not part:text+="  /  %02ds"%ceili(e[j+E.COUNTDOWN])
	var w:=FONT.get_string_size(text,HORIZONTAL_ALIGNMENT_LEFT,-1,10).x
	label(p.x-w/2,y+15,text,10,PAPER)
	if not part:
		var attack:="-%d"%int(e[j+E.DAMAGE]) if int(e[j+E.ATTACK])==0 else "ICE"
		label(p.x+radius+8,p.y+3,attack,11,tint)

func draw_balls()->void:
	var colors:=[Color("#9DFF38"),MINT,GOLD,Color("#FF49C6")]
	for k in ghosts.size():
		draw_circle(ghosts[k],host.balls[B.RADIUS],Color(colors[mini(3,k*4/maxi(1,ghosts.size()-1))],.48+.04*k),true,-1,true)
	for j in range(0,host.balls.size(),B.STRIDE):
		var b:PackedFloat32Array=host.balls
		var pts:PackedVector2Array=tails[int(b[j])]
		var tint:Color=CORE_COLORS[int(b[j+B.CORE])]
		var micro:=b[j+B.MICRO]>0
		for k in range(1,pts.size()):
			draw_line(pts[k-1],pts[k],Color(MINT if micro else tint,.055*k*b[j+B.OPACITY]),2,true)
		var p:=vec(b,j+B.X)
		var r:=b[j+B.RADIUS]
		if micro:draw_circle(p,r+1.44,Color(MINT,.68*b[j+B.OPACITY]),true,-1,true)
		else:
			draw_circle(p,r,Color.WHITE,true,-1,true)
			draw_arc(p,r,0,TAU,48,Color.BLACK,2.5,true)
			draw_arc(p,r+2,0,TAU,48,tint,1,true)
