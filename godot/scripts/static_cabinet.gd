extends "res://scripts/forge_art.gd"

func _draw()->void:
	var t:Dictionary=host.table
	box(0,0,960,540,INK)
	box(0,0,194,540,PANEL)
	box(766,0,194,540,PANEL)
	for x in [12,778]:
		line(x,77,x+168,77,STEEL)
		line(x,505,x+168,505,STEEL)
	label(14,28,"DROP / FORGE",21,MINT)
	label(14,53,"弹珠铸造战线",15)
	label(14,99,"CAMPAIGN    /    战况",12,MINT)
	label(14,161,"我方营地",12)
	label(14,205,"敌方前哨",12)
	label(14,268,"FORGE    /    主球监视器",12,MINT)
	label(14,393,"CONTROL    /    操作",12,MINT)
	label(14,419,"[A/←] 左摆臂",12)
	label(14,442,"[D/→] 右摆臂",12)
	label(14,465,"[SPACE 发球]  按住蓄力",12)
	label(14,488,"[W 轻推]",12)
	label(14,526,"DROP FORGE     /     V0.3",11,STEEL)
	label(780,28,"BAY CONTROL",20,MINT)
	label(780,53,"机台模块",15)
	for i in 4:
		var y:=89+74*i
		var m:int=host.installed[i]
		box(779,y,167,66,INK)
		box(779,y,3,66,COLORS[m])
		label(790,y+16,"%02d  /  %s"%[i+1,BAYS[i]],10,COLORS[m])
		label(790,y+38,NAMES[m],16)
		label(790,y+55,MINIONS[m]+"  ·  "+TRAITS[AFFIX[m]],11)
	label(780,416,"CHAIN  /  全局倍率",12,MINT)
	label(780,479,"MULTIBALL",12)
	label(780,526,"ORBITAL SYSTEMS",11,STEEL)
	box(300,6,360,368,Color("#243d46"))
	for y in range(18,360,14):
		for x in range(313,631,14):
			box(x,y,1,1,STEEL)
	for wall in t.walls:
		draw_line(point(wall[0]),point(wall[1]),PAPER,3)
	box(636,100,22,269,INK)
	line(659,68,659,371,STEEL,3)
	draw_line(point(t.gate[0]),point(t.gate[1]),GOLD,3)
	for k in 8:
		line(638,360-k*3,655,357-k*3,STEEL,1)
	for v in t.lanes: draw_circle(point(v),4,STEEL)
	var p:=point(t.lock)
	draw_circle(p,12,INK)
	draw_arc(p,13,0,TAU,24,GOLD,2)
	label(p.x-18,p.y-18,"MB LOCK",10,GOLD)
	p=point(t.pod)
	draw_circle(p,14,INK)
	draw_arc(p,16,0,TAU,24,MINT,2)
	label(p.x-25,p.y-20,"DROP POD",10,MINT)
	for offset in [-1,1]:
		line(p.x+offset*20,p.y-4,p.x+offset*26,p.y-4,MINT,1)
		line(p.x+offset*20,p.y+4,p.x+offset*26,p.y+4,MINT,1)
	for v in t.pops:
		p=point(v)
		var radius:=float([15,13,17][host.installed[0]])*0.9
		draw_circle(p,radius,COLORS[host.installed[0]])
		draw_arc(p,radius,0,TAU,20,PAPER,1)
		draw_circle(p,5,INK)
	p=point(t.ramp)
	if host.installed[1]==3:
		draw_polyline(PackedVector2Array([p+Vector2(18,4),p,p+Vector2(-20,-65),point(t.lock)+Vector2(-26,-12)]),COLORS[host.installed[1]],4)
	else:
		draw_circle(p,16,COLORS[host.installed[1]])
		draw_circle(p,9,INK)
		if host.installed[1]==4:draw_line(p,p+Vector2(12,-12),PAPER,5)
	p=point(t.orbit)
	draw_polyline(PackedVector2Array([p,p+Vector2(14,-55),p+Vector2(-12,-92)]),STEEL,3)
	for v in t.drops:
		p=point(v)
		draw_rect(Rect2(p-Vector2(6,3),Vector2(12,6)),COLORS[host.installed[2]])
	for tri in t.slings:
		var verts:=PackedVector2Array()
		for v in tri: verts.append(point(v))
		verts[1].y-=float(host.installed[3]-9)*4.8
		draw_colored_polygon(verts,COLORS[host.installed[3]])
	for k in 5:box(433+k*12,316,8,2,STEEL)
	for i in 3: label([311,447,592][i],368,["L","FRONT","R"][i],10,MINT)
	for i in 4: box(213,35+i*7,38,3,STEEL)
	for i in 3: box(680,35+i*7,38,3,STEEL)
	label(210,24,"BALL SAVE",11,MINT)
	label(679,24,"INTERCEPT",11,MINT)
	box(200,374,560,160,Color("#263c47"))
	for i in 30:
		var h:=(i*37+15)%53+8
		box(200+i*19,486-h,17,h,Color("#304c55"))
	line(200,374,760,374,MINT,3)
	label(212,394,"FIELD  /  战壕",11,PAPER)
	box(200,497,560,37,INK)
	for x in range(205,750,18): line(x,504,x+8,504,STEEL)
	for x in [225,735]:
		var c:=MINT if x==225 else ORANGE
		box(x-13,466,26,30,STEEL)
		box(x-8,450,16,21,PANEL)
		box(x-5,455,10,4,c)
	label(208,526,"营地",11,MINT)
	label(718,526,"前哨",11,ORANGE)
