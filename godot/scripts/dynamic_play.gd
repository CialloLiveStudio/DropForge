extends "res://scripts/forge_art.gd"

# Fixed particle storage. A new landing reuses the oldest entries.
var sparks:=PackedVector2Array()
var speed:=PackedVector2Array()
var life:=PackedByteArray()
var cursor:=0
var tails:Dictionary={}
func _ready()->void:
	sparks.resize(64)
	speed.resize(64)
	life.resize(64)

func update_effects()->void:
	var s:PackedFloat32Array=host.data
	var seen:Array[int]=[]
	for i in int(s[11]):
		var j:=17+9*i
		var id:=int(s[j])
		var pos:=Vector2(s[j+1],s[j+2])
		var tail:PackedVector2Array=tails.get(id,PackedVector2Array())
		if tail.size()>0 and tail[-1].distance_to(pos)>45: tail.clear()
		tail.append(pos)
		if tail.size()>6: tail.remove_at(0)
		tails[id]=tail
		seen.append(id)
	for id in tails.keys():
		if not seen.has(id): tails.erase(id)
	for i in 64:
		if life[i]>0:
			life[i]-=1
			sparks[i]+=speed[i]
			speed[i]+=Vector2(0,0.1)
	var j:=17+int(s[11])*9+36+int(s[12])*9+int(s[13])*4
	for i in int(s[14]):
		if int(s[j+2]) in [12,22]:
			for k in 6:
				sparks[cursor]=Vector2(s[j],493)
				speed[cursor]=Vector2(k-2.5,-1.0-float(k%3)*0.7)
				life[cursor]=12
				cursor=(cursor+1)%64
		j+=3

func _draw()->void:
	var s:PackedFloat32Array=host.data
	var j:=17
	var armed:=false
	var cabinet:=cabinet_offset(s)
	for i in int(s[11]):
		if s[cabinet+15+3*i]>0:draw_polyline(host.rail,MINT,3)
		armed=armed or s[j+3]>=2
		j+=9
	var alarm:=Color("#ff3344") if int(s[0]/12)%2==0 else Color("#ff815a")
	if s[-3]>0:line(256,389,704,389,alarm,4)
	if armed:
		var center:=point(host.table.pod)
		var reach:=float(host.table.pod_mouth)+float(host.table.pod_field)
		draw_set_transform(center,0,Vector2(1.18,0.805))
		for k in 4:
			var angle:=k*PI/2+s[0]*0.022
			draw_arc(Vector2.ZERO,reach,angle,angle+0.66,10,Color(MINT,0.65),1.25)
		draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	for i in 3:
		var a:=Vector2(s[j],s[j+1])
		var b:=Vector2(s[j+2],s[j+3])
		var origin:=Vector2(678,4)
		var scale_xy:=Vector2(1.18,0.805)
		var offset:=Vector2(370,48)
		capsule((a-origin)/scale_xy+offset,(b-origin)/scale_xy+offset,5.5,ORANGE)
		draw_circle(a,5,alarm if s[-3]>0 else PAPER)
		j+=4
	for i in 4:
		if s[j+1]>0:
			var p:Vector2=Vector2(s[j+4],s[j+5])
			draw_arc(p,12+(14-s[j+1])*1.3,0,TAU,18,GOLD,2)
			label(p.x+10,p.y-13,"+"+MINIONS[int(s[j])],10,PAPER)
			if s[j+1]>=13:
				match i:
					0:
						for v in host.table.pops:capsule(xy(v),xy(v),float([15,13,17][int(s[j])]),Color.WHITE)
					1:draw_circle(point(host.table.ramp),8,Color.WHITE)
					2:
						for v in host.target_points:draw_rect(Rect2(v-Vector2(6,3),Vector2(12,6)),Color.WHITE)
					3:
						for tri in host.table.slings:
							var shape:=PackedVector2Array()
							for v in tri:shape.append(point(v))
							shape[1].y-=(host.installed[3]-9)*6.0*0.805
							draw_colored_polygon(shape,Color.WHITE)
		if i==3:
			for k in int(s[j+2]/20):box(433+k*12,316,8,2,GOLD)
		if i==2:
			for k in 3:
				if int(s[j+3])&(1<<k): draw_circle(host.target_points[k],2,STEEL)
				else:
					var center:=xy(host.table.drops[k])
					var half:=Vector2(5+int(s[j])%3,4)
					capsule(center-half,center+half,2.,COLORS[int(s[j])])
		j+=6
	for k in 3:
		if int(s[-1])&(1<<k):draw_circle(host.lane_points[k],4,MINT)
		elif int(s[16])==k:draw_arc(host.lane_points[k],6,0,TAU,16,GOLD,1)
	var blade:=Vector2.from_angle(s[cabinet])*13
	var hub:=point(host.table.spinner)
	draw_line(hub-blade,hub+blade,GOLD,3)
	draw_line(hub-blade.rotated(PI/2)*0.65,hub+blade.rotated(PI/2)*0.65,ORANGE,3)
	draw_circle(hub,3,PAPER)
	var hinge:=point(host.table.hinge)
	var arm:Array=host.table.arm
	var angle:=float(arm[1])+s[cabinet+2]*float(arm[2])
	var base:=xy(host.table.hinge)
	capsule(base,base+Vector2(-cos(angle),sin(angle))*float(arm[0]),2.,PAPER)
	draw_circle(hinge,4,MINT if s[7]>0 else ORANGE)
	var post:=point(host.table.post)
	if s[cabinet+3]>0:
		capsule(xy(host.table.post),xy(host.table.post),8.,GOLD)
	else:draw_circle(post,3,STEEL)
	if s[cabinet+3]>0:draw_arc(post,10,-PI/2,-PI/2+TAU*s[cabinet+3]/330,28,MINT,2)
	line(274,337,285,329,MINT if s[cabinet+4]>0 else STEEL,3)
	for i in int(s[11]):
		var hold:=s[cabinet+16+3*i]
		if hold>=0:draw_arc(point(host.table.saucer),16,-PI/2,-PI/2+hold*TAU,24,GOLD,2)
	for i in 2:
		if (int(s[cabinet+6])&(1<<i))==0:
			var cx:float=[453,605][i]
			box(cx-7,480,14,14,GOLD)
			line(cx-6,481,cx+6,493,INK,2)
	var orb:=cabinet+14+3*int(s[11])
	for k in int(s[orb]):
		var n:=orb+1+3*k
		var t:=s[n+1]/54.0
		var pos:=Vector2(s[n],482).lerp(Vector2(692,350),t)-Vector2(0,38*sin(PI*t))
		draw_circle(pos,5,ORANGE)
		draw_circle(pos,3,GOLD)
	var ember:=orb+1+3*int(s[orb])
	for i in int(s[ember]):
		var n:=ember+1+i*3
		var y:=lerpf(s[n+1],493,pow(s[n+2]/20,1.5))
		line(s[n],y-9,s[n],y,ORANGE,3)
		draw_circle(Vector2(s[n],y),3,GOLD)
	var status:=ember+1+3*int(s[ember])
	if s[-8]>0:line(278,338,300,264,MINT,2)
	var split:=clampf(s[-2],168,792)
	box(168,497,split-168,4,CYAN)
	box(split,497,792-split,4,RED)
	draw_colored_polygon(PackedVector2Array([Vector2(split-4,503),Vector2(split+4,503),Vector2(split,497)]),Color.WHITE)
	var units:=j
	for heroes in [false,true]:
		for i in int(s[12]):
			var n:=units+i*9
			if (s[n+5]>0)!=heroes:continue
			if s[n+6]>0 and int(s[n+7])==TACTICAL_METEOR:
				var origin:=s[status+3*i+2]
				var x:=s[n]
				var y:=s[n+1]
				line(x,y,x,493,Color(CYAN,0.3),1)
				var tail:=maxf(origin-8,y-110)
				draw_colored_polygon(PackedVector2Array([Vector2(x,tail),Vector2(x+5,y-8),Vector2(x,y+4),Vector2(x-5,y-8)]),CYAN)
				line(x,lerpf(tail,y,0.45),x,y,GOLD,3)
				draw_arc(Vector2(x,origin),5+(30-s[n+6])*0.7,0,TAU,20,Color(GOLD,s[n+6]/30),1.5)
			if s[status+3*i]>0:draw_arc(Vector2(s[n],s[n+1]-8),19,0,TAU,24,GOLD,2)
			draw_unit(s,n,int(s[status+3*i+1]))
	j+=9*int(s[12])
	for i in int(s[13]):
		var t:=clampf(1-s[j+2]/12.0,0,1)
		var x:=lerpf(s[j],s[j+1],t)
		var y:=477-28*sin(t*PI)
		if s[j+3]>0:
			line(x-8,y+1,x+4,y,CYAN,2)
			line(x,y,x+4,y,WHITE,1)
		else:
			line(x-5,y,x,y-2,RED,2)
			line(x,y-2,x+6,y+2,RED,2)
		j+=4
	for i in int(s[14]):
		var r:=maxf(2,s[j+1]*(1-s[j+2]/24.0))
		draw_arc(Vector2(s[j],493),r,PI,TAU,30,GOLD,2)
		j+=3
	for i in 64:
		if life[i]>0: draw_rect(Rect2(sparks[i],Vector2(2,2)),PAPER)
	var shock:=s[-4]
	if shock>0:
		var r:=8+(36-shock)*8
		draw_arc(Vector2(225,490),r,-asin(minf(1.0,72.0/r)),0.05,32,CYAN,5)
		if shock>=34:box(0,0,960,540,Color(1,0.72,0.74,0.23))
	j=17
	for i in int(s[11]):
		var pos:=Vector2(s[j+1],s[j+2])
		var tier:=int(s[j+3])
		armed=armed or tier>=2
		var tail:PackedVector2Array=tails.get(int(s[j]),PackedVector2Array())
		if int(s[j+7])==MAGNETIC_MODE:
			var mouth:=point(host.table.pod)
			var delta:=mouth-pos
			var arc:=PackedVector2Array()
			for k in 13:
				var t:=float(k)/12.
				arc.append(pos+delta*t+delta.orthogonal()*sin(PI*t)*0.35)
			draw_polyline(arc,Color(CYAN,0.4),5)
			draw_polyline(arc,GOLD,1.5)
		if tail.size()>1: draw_polyline(tail,STEEL,2)
		# Use the same projected ball diameter as the flipper collision geometry.
		var radius:=float(host.table.ball_radius)
		draw_set_transform(pos,0,Vector2(0.65 if pos.x>678 else 1.18,0.805))
		draw_circle(Vector2.ZERO,radius,Color.WHITE)
		draw_arc(Vector2.ZERO,radius-0.75,0,TAU,24,TIERS[tier-1],1.5)
		draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
		j+=9

const WHITE:=Color("#F4FBFF")
const CYAN:=Color("#38E8FF")
const RED:=Color("#FF3344")
const COAL:=Color("#1E1418")

func draw_unit(s:PackedFloat32Array,j:int,affix:int)->void:
	var x:=s[j]
	var y:=s[j+1]
	var kind:=int(s[j+2])
	var tier:=int(s[j+5])
	var ally:=s[j+3]>0
	var elite:=kind in [6,9]
	var scale_factor:=1.8 if tier else (2.35 if kind==9 else (1.45 if elite else 1.0))
	draw_set_transform(Vector2(x,y),0,Vector2.ONE*scale_factor)
	if ally:
		if tier:
			draw_arc(Vector2(0,-8),10,0,TAU,20,TIERS[tier-1],1)
			draw_colored_polygon(PackedVector2Array([Vector2(-3,-11),Vector2(-11,-3),Vector2(-5,-5),Vector2(-8,0),Vector2(1,-3)]),CYAN)
		box(-4,-8,8,8,WHITE)
		if kind in [2,11,14,17]:box(4,-8,3,7,CYAN)
		draw_circle(Vector2(0,-10),4,WHITE)
		box(0,-11,5,2,CYAN)
		if kind in [3,12,13]:
			draw_arc(Vector2(3,-7),5,-1.4,1.4,8,CYAN,2)
		else:line(2,-4,9,-9,CYAN,2)
		if tier:
			var crown:=PackedVector2Array([Vector2(-4,-14),Vector2(-5,-18),Vector2(-2,-16),Vector2(0,-19),Vector2(2,-16),Vector2(5,-18),Vector2(4,-14)])
			draw_colored_polygon(crown,TIERS[tier-1])
			for gem in tier:box(-3+gem*2,-15,1,1,INK)
		if affix & (4|8|1024):draw_circle(Vector2(8,-9),1.2,Color("#8def77") if affix&4 else ORANGE)
	else:
		var body:=PackedVector2Array([Vector2(-7,-5),Vector2(-4,-10),Vector2(-5,-14),Vector2(0,-10),Vector2(5,-12),Vector2(4,-7),Vector2(7,-3),Vector2(3,0),Vector2(-3,-1),Vector2(-7,-5)])
		draw_colored_polygon(body,COAL)
		draw_polyline(body,RED,1.5)
		box(-6,-8,3,2,Color("#ffb32b"))
		line(-3,-4,-10,-6,Color("#ff6b2b"),2)
		if kind==18:
			draw_circle(Vector2(-10,-8),2,RED)
		if elite:
			line(-4,-9,-7,-15,RED,2)
			line(3,-10,7,-15,RED,2)
			draw_polyline(PackedVector2Array([Vector2(-8,-5),Vector2(-5,-11),Vector2(3,-12),Vector2(7,-6),Vector2(5,0),Vector2(-4,0),Vector2(-8,-5)]),GOLD,1)
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
	if s[j+8]>0:line(x-3,y-20*scale_factor,x+3,y-20*scale_factor,GOLD,2)
	if s[j+6]>0 and s[j+7]==1:line(x-8,y-28,x,y-13,CYAN,3)
	if tier or elite or s[j+4]<1.0:
		var w:=13*scale_factor
		var h:=3 if tier or elite else 2
		var top:=y-(21 if tier else 16)*scale_factor
		box(x-w/2,top,w,h,STEEL if ally else COAL)
		box(x-w/2,top,w*clampf(s[j+4],0,1),h,CYAN if ally else RED)
