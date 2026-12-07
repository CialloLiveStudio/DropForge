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
		if tail.size()>7: tail.remove_at(0)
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
		var pos:=Vector2(s[j+1],s[j+2])
		var tier:=int(s[j+3])
		armed=armed or tier>=2
		var tail:PackedVector2Array=tails.get(int(s[j]),PackedVector2Array())
		if tail.size()>1: draw_polyline(tail,STEEL,2)
		draw_circle(pos,3.2+tier,MINT if s[cabinet+15+3*i]>0 else AMMO_COLORS[int(s[cabinet+14+3*i])])
		draw_arc(pos,3.2+tier,0,TAU,20,TIERS[tier-1],2)
		j+=9
	if armed: draw_arc(point(host.table.pod),18+sin(s[0]*0.14)*2,0,TAU,28,GOLD,2)
	for i in 3:
		var a:=Vector2(s[j],s[j+1])
		var b:=Vector2(s[j+2],s[j+3])
		draw_line(a,b,ORANGE,8)
		draw_circle(a,5,PAPER)
		j+=4
	for i in 4:
		if s[j+1]>0:
			var p:Vector2=Vector2(s[j+4],s[j+5])
			draw_arc(p,18+(14-s[j+1])*0.4,0,TAU,18,GOLD,2)
		if i==3:
			for k in int(s[j+2]/20):box(433+k*12,316,8,2,GOLD)
		if i==2:
			for k in 3:
				if int(s[j+3])&(1<<k): draw_circle(host.target_points[k],3,MINT)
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
	var angle:=0.45+s[cabinet+2]*1.48
	draw_line(hinge,hinge+Vector2(-cos(angle)*40,sin(angle)*27),PAPER,4)
	draw_circle(hinge,4,MINT if s[7]>0 else ORANGE)
	var post:=point(host.table.post)
	draw_circle(post,7,GOLD if s[cabinet+3]>0 else STEEL)
	if s[cabinet+3]>0:draw_arc(post,10,-PI/2,-PI/2+TAU*s[cabinet+3]/600,28,MINT,2)
	line(274,337,285,329,MINT if s[cabinet+4]>0 else STEEL,3)
	for i in int(s[11]):
		var hold:=s[cabinet+16+3*i]
		if hold>=0:draw_arc(point(host.table.saucer),16,-PI/2,-PI/2+hold*TAU,24,GOLD,2)
	for i in 2:
		if (int(s[cabinet+6])&(1<<i))==0:
			var cx:float=225+510*[0.45,0.75][i]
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
	if s[-3]>0:line(278,338,300,264,MINT,2)
	for i in int(s[12]):
		var x:=s[j]
		var y:=s[j+1]
		var kind:=int(s[j+2])
		var ally:=s[j+3]>0
		var c:=COLORS[[0,0,3,6,10,0,0,0,0,0,1,2,4,5,7,8,9,11][kind]] as Color if ally else ORANGE
		var tier:=int(s[j+5])
		if s[j+6]>0:
			if s[j+7]>0:
				draw_colored_polygon(PackedVector2Array([Vector2(x-15,y-41),Vector2(x+5,y-7),Vector2(x-5,y-4)]),GOLD)
				draw_arc(Vector2(x,y-6),10,0,TAU,20,ORANGE,2)
			else: line(x,y-22,x,y-4,c,2)
		var w:=7 if tier else 5
		draw_colored_polygon(PackedVector2Array([Vector2(x-w,y),Vector2(x-w+1,y-8),Vector2(x+2,y-12),Vector2(x+w,y-6),Vector2(x+w,y)]),c)
		if kind in [2,6,11,14,17]: box(x-w-2,y-8,4,8,PAPER)
		elif kind in [3,7,12,13]: line(x+4,y-2,x+9,y-13,PAPER,2)
		else: line(x+2,y-5,x+7,y-8,INK,2)
		box(x-w,y-15,2*w*clampf(s[j+4],0,1),2,MINT if ally else ORANGE)
		if tier: draw_arc(Vector2(x,y-8),10,-PI,0,14,TIERS[tier-1],2)
		if s[status+2*i]>0:
			draw_arc(Vector2(x,y-6),14,-PI/2,-PI/2+TAU*s[status+2*i]/300,24,GOLD,2)
		if s[status+2*i+1]>0:draw_arc(Vector2(x,y),22,PI,TAU,24,ORANGE,1)
		if s[j+8]>0: box(x-2,y-19,4,2,GOLD)
		j+=9
	for i in int(s[13]):
		var t:=clampf(1-s[j+2]/(12.0 if s[j+3]>0 else 18.0),0,1)
		var x:=lerpf(s[j],s[j+1],t)
		var y:=477-28*sin(t*PI)
		line(x-4,y,x+4,y,GOLD,2)
		j+=4
	for i in int(s[14]):
		var r:=maxf(2,s[j+1]*(1-s[j+2]/24.0))
		draw_arc(Vector2(s[j],493),r,PI,TAU,30,GOLD,2)
		j+=3
	for i in 64:
		if life[i]>0: draw_rect(Rect2(sparks[i],Vector2(2,2)),PAPER)
