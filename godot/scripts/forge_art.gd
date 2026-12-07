extends Node2D

const FONT = preload("res://assets/DropForgeSansSC.ttf")
const INK := Color("#080f19")
const DEEP := Color("#111f2c")
const LINE := Color("#334959")
const WHITE := Color("#edeee3")
const MUTE := Color("#96abae")
const ICE := Color("#4ce2cb")
const AMBER := Color("#ffb44f")
const RED := Color("#ff6962")
const BLUE := Color("#8caefb")
const LILAC := Color("#d198f6")
const M_NAMES := ["剧毒蘑菇","双生蘑菇","狂战蘑菇","烈焰重骑坡","爆破工兵坡","齐射箭雨道","重型钨钢珠","过载炮火靶","四球大狂欢"]
const M_KEYS := ["Venom","Twin","Rage","Fire","Sapper","Volley","Tungsten","Overload","Carnival"]
const M_DESC := [
	"先锋攻击叠加中毒，敌人减速 30%","每三次碰撞额外召集一名先锋","先锋攻速与移速提升 35%",
	"盾骑士落地引发火焰冲击和灼烧","坡道额外派出一名自爆工兵","穿甲弓手发射三箭扇形齐射",
	"增强弹跳，全军生命与攻击提升 25%","炮击增强 60%，两靶点亮锁孔","释放四球，获得八秒救球保护"]
const WAVES := ["哥布林群","重盾来袭","后排弓手","狂战军团","攻城巨魔"]
const COLORS := {"Sapper":RED,"Skill":AMBER,"Multiplier":AMBER,"Lane":AMBER,"Pop":ICE,"Ramp":AMBER,"Orbit":BLUE,"Barrage":RED,"Pulse":LILAC,"Multi":LILAC,"Lit":LILAC,"Charge":LILAC,"Flip":WHITE,"Drop":RED,"Sling":LILAC}
const CALLS := {"Skill":"SKILL SHOT!","Multiplier":"倍率提升","Barrage":"ARTILLERY!","Pulse":"SHIELD PULSE!","Multi":"MULTIBALL!","Lit":"LOCK LIT!"}

var state: Dictionary
var table: Dictionary
var effects: Array = []
var trails := {}
var feed_log: Array = []
var banner := ""
var banner_life := 0.0
var banner_color := WHITE

func p(a: Dictionary) -> Vector2:
	return Vector2(a.x,a.y)

func rect(x:float,y:float,w:float,h:float,c:Color) -> void:
	draw_rect(Rect2(x,y,w,h),c)

func line(a:Vector2,b:Vector2,c:Color,w:=1.0) -> void:
	draw_line(a,b,c,w,true)

func path(pts:Array,c:Color,w:=1.0) -> void:
	draw_polyline(PackedVector2Array(pts),c,w,true)

func face(pts:Array,c:Color) -> void:
	draw_colored_polygon(PackedVector2Array(pts),c)

func txt(x:float,y:float,s:String,size:=11,c:=WHITE) -> void:
	draw_string(FONT,Vector2(x,y).round(),s,HORIZONTAL_ALIGNMENT_LEFT,-1,size,c)

func center(x:float,y:float,s:String,size:=11,c:=WHITE) -> void:
	txt(x-FONT.get_string_size(s,HORIZONTAL_ALIGNMENT_LEFT,-1,size).x*0.5,y,s,size,c)

func ring(at:Vector2,r:float,c:Color,w:=1.0) -> void:
	draw_arc(at,r,0,TAU,48,c,w,true)

func glow(pts:Array,c:Color,w:float) -> void:
	path(pts,Color(c,0.09),w+7.0)
	path(pts,Color(c,0.26),w+2.5)
	path(pts,c,w)

func rails(points:Array,c:Color,width:float) -> void:
	var curve:=Curve2D.new()
	for i in points.size():
		var prev:Vector2=points[maxi(i-1,0)]
		var after:Vector2=points[mini(i+1,points.size()-1)]
		var tangent:Vector2=(after-prev)/7.0
		curve.add_point(points[i],-tangent,tangent)
	var route:=Array(curve.get_baked_points())
	path(route,c.darkened(0.40),width)
	path(route,Color("#152632"),width-2.0)
	path(route,Color(c,0.40),1.0)

func hexagon(at:Vector2,r:float,c:Color) -> void:
	var pts:=[]
	for i in 6: pts.append(at+Vector2.from_angle(i*TAU/6.0)*r)
	face(pts,c)

func hot(at:Vector2) -> float:
	var result:=0.0
	for fx in effects:
		if at.distance_to(fx.a)<9.0: result=maxf(result,fx.life/fx.duration)
	return result

func draw_table() -> void:
	rect(0,0,420,540,Color("#0c1822"))
	rect(8,35,402,473,Color("#172d38"))
	for x in range(16,407,12):
		for y in range(42,508,12):
			rect(x,y,1,1,Color("#30434a"))
	# Stamped copper sunburst under the playfield hardware.
	for i in 36:
		var direction:=Vector2.from_angle(i*TAU/36.0)
		line(Vector2(193,280)+direction*38,Vector2(193,280)+direction*(67+i%3*7),Color("#36444a"))
	var cog:=Vector2(193,280)
	ring(cog,43,Color("#716149"),1)
	ring(cog,39,Color("#665943"),1)
	anvil(cog,0.90,Color("#b69c71"))
	center(193,337,"F O R G E",12,Color("#caba96"))
	for wall in table.walls:
		var a:=p(wall[0])
		var b:=p(wall[1])
		line(a,b,Color("#09151e"),8)
		line(a,b,Color("#54767e"),3.5)
		line(a,b,Color("#a0ccd0"),1.0)
	rails([Vector2(82,246),Vector2(54,186),Vector2(47,117),Vector2(32,164),Vector2(40,374),Vector2(98,433)],AMBER,11)
	rails([Vector2(323,202),Vector2(346,137),Vector2(303,80),Vector2(162,68),Vector2(71,104),Vector2(54,209)],BLUE,9)
	rails([Vector2(392,457),Vector2(392,253),Vector2(390,111),Vector2(351,62),Vector2(305,52)],ICE,22)
	for pos in [Vector2(82,246),Vector2(323,202)]:
		var c:= AMBER if pos.x<100 else BLUE
		for i in 3:
			path([pos+Vector2(-10,8-i*6),pos+Vector2(0,2-i*6),pos+Vector2(10,8-i*6)],Color(c,1-i*0.22),2.5)
	txt(49,268,"RAMP",10,AMBER)
	txt(303,225,"ORBIT",10,BLUE)
	path([p(table.gate[0]),p(table.gate[1])],AMBER,2)
	center(391,150,"▲",10,ICE)
	for i in 3:
		var lane:=p(table.lanes[i])
		var lit:bool=state.lanes[i]
		var flash:bool=i==int(state.flashing)
		var col:=AMBER if lit or flash else MUTE
		draw_rect(Rect2(lane-Vector2(13,14),Vector2(26,30)),col.darkened(0.72))
		for side in [-1,1]:
			line(lane+Vector2(side*15,-13),lane+Vector2(side*15,15),col,2)
		center(lane.x,lane.y+4,["I","II","III"][i],11,col)
		draw_circle(lane+Vector2(0,21),3.5,col if lit or (flash and int(state.frame/14)%2==0) else LINE)
	var lock:=p(table.lock)
	ring(lock,15, LILAC if state.lock_lit else MUTE,2)
	draw_circle(lock,11,INK)
	for i in 3: line(lock+Vector2(-5+i*4,-3),lock+Vector2(-5+i*4,4),LILAC if state.lock_lit else LINE,1.5)
	center(lock.x,lock.y+27,"LOCK LIT" if state.lock_lit else "LOCK",9,LILAC)
	for i in 3:
		var at:=p(table.pops[i])
		var r:=15.0+hot(at)*3.5
		draw_circle(at+Vector2(0,3),r+5,INK)
		ring(at,r+4,Color(ICE,0.3),2)
		hexagon(at,r+1,ICE)
		hexagon(at,r-2,Color("#286269"))
		ring(at,r-5,ICE,2)
		draw_circle(at,4,WHITE)
	for i in 3:
		var at:=p(table.drops[i])
		draw_set_transform(at,0.65,Vector2.ONE)
		rect(-8,-4,16,8,RED.darkened(0.68))
		rect(-7,-4,14,3,LINE if state.drops[i] else RED)
		draw_set_transform(Vector2.ZERO)
	txt(36,326,"炮击靶",10,RED)
	for s in table.slings:
		var a:=p(s[0])
		var b:=p(s[1])
		var c:=p(s[2])
		face([a,b,c],Color("#553c56"))
		glow([a,b,c,a],LILAC,1.5)
		for i in range(2,7): line(a.lerp(b,i/8.0),a.lerp(c,i/8.0),Color(LILAC,0.30),1)
	for i in 3:
		var at:=p(table.pivots[i])
		var theta:float=0.41-1.02*state.lift[i]
		var end:=at+Vector2(cos(theta)*(1 if i==0 else -1),sin(theta))*(54.0 if i==2 else 73.0)
		var col:=WHITE if hot(end)>0.3 else AMBER
		line(at+Vector2(0,3),end+Vector2(0,3),INK,13)
		line(at,end,col.darkened(0.42),11)
		line(at,end,col,7)
		line(at,end,WHITE,2)
		draw_circle(end,4,col)
		draw_circle(at,7,col)
		draw_circle(at,3.5,INK)
		draw_circle(at,1.5,WHITE)
	var spring_y:float=state.power*22.0
	rect(381,465+spring_y,22,6,AMBER)
	var spring:=[]
	for i in 13: spring.append(Vector2(392+(5 if i%2==0 else -5),lerpf(471+spring_y,501,i/12.0)))
	path(spring,AMBER,2)
	rect(404,374,3,83,LINE)
	rect(404,457-state.power*83,3,state.power*83,AMBER)
	for threshold in [0.39,0.73]:
		var mark:float=457.0-threshold*83.0
		line(Vector2(401,mark),Vector2(408,mark),MUTE)
	var save:bool=state.save>0
	center(191,491,"● BALL SAVE" if save else ("装填 %.1fs" % (state.reload/60.0) if state.reload>0 else "◇  DRAIN  ◇"),10,ICE if save else MUTE)
	for slot in state.balls.size():
		var b:Dictionary=state.balls[slot]
		var at:=p(b.p)
		var col:Color=[ICE,AMBER,LILAC,BLUE][slot%4] if state.multiball else WHITE
		var tail:Array=trails.get(int(b.id),[])
		for i in range(1,tail.size()):
			line(tail[i-1],tail[i],Color(col,i/float(tail.size())*0.6),i/float(tail.size())*5.0)
		draw_circle(at,9,Color(col,0.12))
		draw_circle(at,5.0,col)
		draw_circle(at+Vector2(-1.3,-1.8),2,Color.WHITE)
	rect(0,0,420,32,INK)
	rect(13,9,4,16,AMBER)
	txt(24,23,"THE FORGE TABLE",17)
	txt(242,22,"锻炉弹台",12,MUTE)
	txt(345,22,"%d×" % int(state.multiplier),17,AMBER)
	rect(0,509,420,31,INK)
	txt(13,529,"[A/←]  [D/→]   [SPACE 发球]   [W 震台]",11,MUTE)
	center(387,529,"%d%%" % roundi(state.power*100),11,AMBER)
	rect(417,0,3,540,Color("#48616b"))

func anvil(at:Vector2,s:float,c:Color) -> void:
	draw_set_transform(at,0,Vector2.ONE*s)
	face([Vector2(-26,-10),Vector2(-7,-10),Vector2(-7,-15),Vector2(24,-15),Vector2(24,-7),Vector2(9,-3),Vector2(4,4),Vector2(7,11),Vector2(16,13),Vector2(16,17),Vector2(-17,17),Vector2(-17,13),Vector2(-8,10),Vector2(-5,3),Vector2(-10,-2),Vector2(-19,-4)],c)
	draw_set_transform(Vector2.ZERO)

func mountain(base_y:int,amplitude:float,frequency:float,c:Color) -> void:
	var pts:=[Vector2(421,382)]
	for i in range(0,31):
		pts.append(Vector2(420+i*18,base_y+amplitude*(sin(i*frequency)+0.5*sin(i*frequency*2.2))))
	pts.append(Vector2(960,382))
	face(pts,c)

func tower(x:float,ally:bool) -> void:
	draw_set_transform(Vector2(x,345),0,Vector2(1 if ally else -1,1))
	var c:=ICE if ally else RED
	face([Vector2(-31,0),Vector2(-28,-53),Vector2(-17,-60),Vector2(-17,-76),Vector2(-10,-76),Vector2(-10,-62),Vector2(0,-69),Vector2(14,-61),Vector2(14,-54),Vector2(25,-48),Vector2(28,0)],Color("#172a35"))
	path([Vector2(-30,-49),Vector2(-18,-58),Vector2(5,-58),Vector2(20,-48)],c,2)
	face([Vector2(-13,-48),Vector2(0,-56),Vector2(13,-48),Vector2(13,-29),Vector2(0,-22),Vector2(-13,-29)],c.darkened(0.55))
	path([Vector2(-7,-40),Vector2(0,-46),Vector2(7,-40),Vector2(0,-31),Vector2(-7,-40)],c,2)
	for i in 3: rect(-19+i*14,-16,6,16,c.darkened(0.56))
	rect(-22,-98,2,45,c)
	face([Vector2(-20,-98),Vector2(7,-94),Vector2(-4,-88),Vector2(-20,-89)],c)
	draw_set_transform(Vector2.ZERO)

func soldier(u:Dictionary) -> void:
	var side:=1.0 if u.ally else -1.0
	var col:Color=ICE if u.ally else RED
	var k:String=u.kind
	var size:=1.8 if k=="Troll" else (1.2 if k in ["Knight","Guard","Elite"] else 1.0)
	var y:=345.0+(int(u.id)%5-2)*4.0
	var x:float=u.x
	draw_set_transform(Vector2(x,y),0,Vector2(side*size,size))
	draw_ellipse(Vector2(0,1),8,2,Color("#10202a"))
	var gait:=sin(float(state.frame)*0.15+u.id)*2.0 if int(u.cooldown)==0 else 0.0
	line(Vector2(-2,-6),Vector2(-4-gait,0),col.darkened(0.35),3)
	line(Vector2(2,-6),Vector2(4+gait,0),col.darkened(0.15),3)
	face([Vector2(-6,-16),Vector2(4,-16),Vector2(6,-7),Vector2(-4,-5)],col.darkened(0.35))
	rect(-4,-23,8,7,col)
	rect(1,-21,4,2,INK)
	match k:
		"Ranger","Archer":
			path([Vector2(6,-19),Vector2(12,-13),Vector2(7,-6),Vector2(6,-19)],AMBER,1.4)
			line(Vector2(0,-13),Vector2(15,-13),WHITE)
		"Knight","Guard":
			face([Vector2(4,-18),Vector2(13,-17),Vector2(12,-8),Vector2(8,-4),Vector2(4,-8)],col)
			line(Vector2(8,-16),Vector2(8,-8),WHITE,1.4)
		"Troll","Berserker":
			line(Vector2(2,-10),Vector2(10,-24),AMBER,2)
			rect(6,-26,10,6,RED)
		_:
			line(Vector2(3,-10),Vector2(12,-21),WHITE,2)
	if u.shield>0: ring(Vector2(0,-12),15,Color(LILAC,0.7))
	if u.burn>0: draw_circle(Vector2(0,-26),2.6,AMBER)
	if not u.poison.is_empty(): draw_circle(Vector2(4,-26),2.3,Color.GREEN_YELLOW)
	draw_set_transform(Vector2.ZERO)
	if u.hp<u.max_hp:
		rect(x-7,y-27*size,14,2,INK)
		rect(x-7,y-27*size,14*maxf(0,u.hp)/u.max_hp,2,col)

func draw_battle() -> void:
	var bt:Dictionary=state.battle
	rect(420,0,540,540,INK)
	# Layered foundry skyline, molten sun and a perspective service road.
	for i in 130:
		rect(421,98+i*2,539,2,Color("#182c3c").lerp(Color("#bc7058"),i/129.0))
	var sun:=Vector2(807,214)
	draw_circle(sun,71,Color(AMBER,0.07))
	draw_circle(sun,58,Color(AMBER,0.12))
	draw_circle(sun,47,Color("#ffc27a"))
	for i in 6:
		var dy:=10+i*6
		var span:=sqrt(47.*47.-dy*dy)
		line(sun+Vector2(-span,dy),sun+Vector2(span,dy),Color("#c38770"),1+i*0.45)
	for i in 38:
		var x:=428+(i*97)%524
		var y:=113+(i*37)%92
		draw_circle(Vector2(x,y),0.8,Color(WHITE,0.52))
	mountain(241,23,0.65,Color("#5b5360"))
	mountain(265,18,0.92,Color("#444451"))
	for i in 15:
		var x:=421+(i*47)%539
		var h:=16+(i*31)%52
		rect(x,289-h,8,h,Color("#394553"))
		rect(x-2,289-h,12,3,Color("#56616a"))
		rect(x+2,294-h,2,2,AMBER)
	mountain(291,12,1.1,Color("#293d48"))
	rect(421,315,539,67,Color("#243844"))
	for i in 12:
		line(Vector2(560+i*22,315),Vector2(300+i*75,382).clamp(Vector2(421,0),Vector2(960,382)),Color("#344957"))
	for y in [321,330,345,365,378]: line(Vector2(421,y),Vector2(960,y),Color("#40505a"))
	line(Vector2(421,350),Vector2(960,350),Color("#81918d"),1)
	tower(465,true)
	tower(916,false)
	for u in bt.units: soldier(u)
	for burst in bt.bursts:
		var life:float=burst.ticks/22.0
		var color:=AMBER if burst.fire else RED
		draw_ellipse(Vector2(burst.x,343),maxf(1,burst.radius*(1-life)),8+10*(1-life),Color(color,life),false,2,true)
	for shot in bt.shots:
		var f:=1.0-float(shot.ticks)/float(18 if shot.fan==0 else 12)
		var at:=Vector2(lerpf(shot.from,shot.to,f),322-sin(f*PI)*(85 if shot.fan==0 else 22))
		var c:=ICE if shot.ally else RED
		for n in maxi(1,int(shot.fan)):
			var offset:=Vector2(0,(n-(maxi(1,int(shot.fan))-1)*0.5)*8*sin(f*PI))
			line(at+offset,at+offset-Vector2(signf(shot.to-shot.from)*10,2),c,2)
	# Top console
	rect(420,0,540,104,INK)
	rect(435,13,26,23,AMBER)
	anvil(Vector2(448,24),0.39,INK)
	txt(470,32,"DROP FORGE",24)
	txt(813,29,"自动战场   /   ONLINE",12,ICE)
	line(Vector2(435,46),Vector2(944,46),LINE)
	txt(436,70,"我方营地",12,ICE)
	txt(524,71,"%03d" % ceili(bt.camp_hp),16)
	rect(436,81,125,4,LINE)
	rect(436,81,125*bt.camp_hp/100.0,4,ICE)
	center(690,69,"WAVE  %02d / 05" % int(state.wave),16,AMBER)
	center(690,90,"%s   ·   敌军 %d" % [WAVES[int(state.wave)-1],int(bt.remaining)],11,MUTE)
	var hp:float=bt.outpost_hp
	var maximum:float=bt.max_hp
	var title:="敌方前哨"
	for u in bt.units:
		if u.kind=="Troll":
			hp=u.hp
			maximum=u.max_hp
			title="攻城巨魔"
	txt(816,70,title,12,RED)
	txt(886,71,"%03d" % ceili(hp),16)
	rect(816,81,124,4,LINE)
	rect(816,81,124*clampf(hp/maximum,0,1),4,RED)
	# Operations readout
	rect(420,383,540,157,INK)
	line(Vector2(420,383),Vector2(960,383),LINE,2)
	txt(436,404,"战场调度  /  DISPATCH",12,MUTE)
	txt(820,404,"弹射能量",11,LILAC)
	for i in 5: rect(880+i*12,396,9,7,LILAC if state.energy>i*20 else LINE)
	for i in 3:
		var x:=437+i*171
		rect(x,417,159,51,DEEP)
		rect(x,417,3,51,[ICE,AMBER,BLUE][i])
		txt(x+12,437,["碰撞先锋","坡道重骑","环轨弓手"][i],11,MUTE)
		txt(x+11,460,"%03d" % int([state.metrics.bumpers,state.metrics.ramps,state.metrics.orbits][i]),20,[ICE,AMBER,BLUE][i])
		draw_emblem(Vector2(x+126,443),i,[ICE,AMBER,BLUE][i])
	line(Vector2(436,483),Vector2(943,483),LINE)
	txt(436,507,"调度记录",11,MUTE)
	txt(508,507,feed_log.back() if not feed_log.is_empty() else "弹簧就绪  ·  按住并松开发球键",13,WHITE)
	txt(436,527,"连击 %02d     多球 %02d     派遣 %03d" % [int(state.combo),int(state.metrics.multiballs),int(state.metrics.units)],10,MUTE)
	txt(837,527,"DF  /  v0.2.0",10,MUTE)

func draw_emblem(at:Vector2,k:int,c:Color) -> void:
	draw_set_transform(at,0,Vector2.ONE)
	match k%3:
		0:
			for i in 3:
				var x:=(i-1)*8
				path([Vector2(x-3,5),Vector2(x,-6),Vector2(x+2,1)],c,2)
		1:
			face([Vector2(-10,-8),Vector2(10,-8),Vector2(8,5),Vector2(0,12),Vector2(-8,5)],c.darkened(0.55))
			path([Vector2(-10,-8),Vector2(10,-8),Vector2(8,5),Vector2(0,12),Vector2(-8,5),Vector2(-10,-8)],c,1.6)
		2:
			for i in 3:
				var y:=(i-1)*5
				line(Vector2(-10,y+4),Vector2(10,y-4),c,1.5)
				path([Vector2(5,y-5),Vector2(11,y-4),Vector2(8,y)],c,1.4)
	draw_set_transform(Vector2.ZERO)

func draw_effects() -> void:
	for fx in effects:
		var f:float=1.0-fx.life/fx.duration
		var col:Color=fx.color
		ring(fx.a,6+f*18,Color(col,1.0-f),2)
		if fx.b!=null:
			var a:Vector2=fx.a
			var b:Vector2=fx.b
			var elbow:=Vector2(422,a.y*0.65+b.y*0.35)
			var rail:=[a,elbow,b]
			glow(rail,Color(col,(1.0-f)*0.76),1.4)
			var spark:=a.lerp(elbow,f*2) if f<0.5 else elbow.lerp(b,f*2-1)
			draw_circle(spark,3,col)
			ring(b,5+f*26,Color(col,1.0-f))
		if fx.kind=="Barrage":
			rect(0,0,960,540,Color(RED,0.12*(1-f)))
			for i in 7:
				var x:=482+i*67
				line(Vector2(x+34,140+f*160),Vector2(x,190+f*160),Color(AMBER,1.0-f),3)
	if banner_life>0:
		rect(519,135,340,43,Color(INK,0.88))
		rect(519,135,3,43,banner_color)
		center(689,165,banner,23,banner_color)

func card_rect(i:int) -> Rect2:
	return Rect2(117+i*246,202,232,162)

func draw_overlay() -> void:
	if state.phase=="Battle": return
	rect(0,0,960,540,Color(INK,0.89))
	if state.phase=="Upgrade":
		txt(117,136,"WAVE %02d  /  CLEAR" % int(state.wave),15,AMBER)
		txt(116,177,"选择锻炉模块",32)
		txt(610,173,"安装后进入下一波   ·   三选一",15,MUTE)
		for i in 3:
			var r:=card_rect(i)
			var idx:=M_KEYS.find(state.offers[i])
			var col:Color=[ICE,AMBER,LILAC][i]
			draw_rect(r,DEEP)
			draw_rect(r,Color(col,0.55),false,1)
			rect(r.position.x,r.position.y,232,3,col)
			txt(r.position.x+15,229,"MOD  /  %02d" % (idx+1),12,col)
			draw_emblem(r.position+Vector2(202,25),idx,col)
			txt(r.position.x+15,269,M_NAMES[idx],22)
			draw_multiline_string(FONT,r.position+Vector2(15,94),M_DESC[idx],HORIZONTAL_ALIGNMENT_LEFT,202,12,-1,MUTE)
			txt(r.position.x+15,348,"[%d]  安装" % (i+1),13,col)
	else:
		txt(201,143,"DROP FORGE    /    %02d : 05" % int(state.wave),15,AMBER)
		txt(199,194,"战役胜利" if state.phase=="Victory" else "营地失守",39,WHITE)
		var m:Dictionary=state.metrics
		txt(201,242,"最高倍率  %d×       多球启动  %d       派遣部队  %d       漏球  %d" % [int(m.max_multiplier),int(m.multiballs),int(m.units),int(m.drains)],16,ICE)
		var installed:=[]
		for i in 9:
			if state.modules[i]>0: installed.append("%s ×%d" % [M_NAMES[i],int(state.modules[i])])
		txt(201,285,"已装模块",13,MUTE)
		txt(201,313,"  /  ".join(installed) if installed else "无",15)
		rect(201,347,185,39,AMBER)
		txt(216,373,"重新开始   [ENTER]",16,INK)

func _draw() -> void:
	if state.is_empty(): return
	draw_table()
	draw_battle()
	draw_effects()
	draw_overlay()
