extends "res://scripts/forge_art.gd"

func _draw()->void:
	var t:Dictionary=host.table
	box(0,0,960,540,INK)
	box(0,0,162,540,PANEL)
	box(798,0,162,540,PANEL)
	for x in [12,810]:
		line(x,77,x+138,77,STEEL)
		line(x,505,x+138,505,STEEL)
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
	label(14,526,"DROP FORGE     /     V0.4",11,STEEL)
	label(807,28,"BAY CONTROL",20,MINT)
	label(807,53,"机台模块",15)
	for i in 4:
		var y:=89+74*i
		var m:int=host.installed[i]
		box(805,y,147,66,INK)
		box(805,y,3,66,COLORS[m])
		label(813,y+16,"%02d  /  %s"%[i+1,BAYS[i]],10,COLORS[m])
		label(813,y+38,NAMES[m],16)
		label(813,y+55,MINIONS[m]+"  ·  "+TRAITS[AFFIX[m]],11)
	label(807,416,"CHAIN  /  全局倍率",12,MINT)
	label(807,479,"MULTIBALL",12)
	label(807,526,"ORBITAL SYSTEMS",11,STEEL)
	box(256,4,448,372,Color("#243d46"))
	for y in range(18,360,14):
		for x in range(265,672,14):
			box(x,y,1,1,STEEL)
	var orbit:=PackedVector2Array()
	for v in [Vector2(44,254),Vector2(32,185),Vector2(42,100),Vector2(96,66),Vector2(142,66),Vector2(139,100)]:
		orbit.append(point({"x":v.x,"y":v.y}))
	draw_polyline(orbit,STEEL,2)
	for wall in t.walls:
		draw_line(point(wall[0]),point(wall[1]),PAPER,3)
	box(679,100,24,274,INK)
	line(703,65,703,374,STEEL,3)
	draw_line(point(t.gate[0]),point(t.gate[1]),GOLD,3)
	for k in 8:
		line(682,337-k*3,699,334-k*3,STEEL,1)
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
	var rail:=Curve2D.new()
	var nodes:=[Vector2(82,246),Vector2(54,186),Vector2(47,117),Vector2(32,164),Vector2(40,374),Vector2(98,433)]
	for i in nodes.size():
		var v:Vector2=nodes[i]
		var tangent:Vector2=(nodes[mini(i+1,5)]-nodes[maxi(0,i-1)])/6.0
		rail.add_point(v,-tangent,tangent)
	for side in [-1,1]:
		var strip:=PackedVector2Array()
		for v in rail.get_baked_points():strip.append(point({"x":v.x,"y":v.y})+Vector2(side*3,0))
		draw_polyline(strip,PAPER,1.5)
	draw_circle(p,7,COLORS[host.installed[1]])
	label(p.x+10,p.y+4,"WIRE",10,PAPER)
	p=point(t.saucer)
	draw_circle(p,12,INK)
	draw_arc(p,13,0,TAU,24,MINT,2)
	label(p.x-18,p.y+26,"SAUCER",9,MINT)
	# Numbered shot guides converge on the lower bats and fan toward each device.
	for i in 5:
		var base:=Vector2(465+(i-2)*19,287)
		var crest:=Vector2([294,335,468,565,635][i],[188,195,153,187,164][i])
		draw_dashed_line(base,crest,STEEL,1,4)
		draw_circle(crest+Vector2(0,10),7,PANEL)
		label(crest.x-3,crest.y+13,str(i+1),10,GOLD)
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
	for i in 3: label([306,487,651][i],368,["L","FRONT","R"][i],10,MINT)
	for i in 4: box(178,35+i*7,38,3,STEEL)
	for i in 3: box(725,35+i*7,38,3,STEEL)
	label(175,24,"BALL SAVE",11,MINT)
	label(715,24,"INTERCEPT",11,MINT)
	label(177,106,"SHOT MAP",11,MINT)
	for i in 5:
		label(178,127+19*i,str(i+1),10,GOLD)
		label(193,127+19*i,["风车","高架","核心","停球","分流"][i],11)
	label(715,106,"MAGAZINE",11,MINT)
	for i in 3:
		draw_circle(Vector2(720,123+i*18),3,AMMO_COLORS[i])
		label(730,127+i*18,["铁球","重金球","火焰球"][i],11)
	label(275,349,"KICK",9,MINT)
	box(168,376,624,160,Color("#263c47"))
	for i in 33:
		var h:=(i*37+15)%53+8
		box(168+i*19,486-h,17,h,Color("#304c55"))
	line(168,376,792,376,MINT,3)
	label(180,394,"FIELD  /  战壕",11,PAPER)
	box(168,497,624,39,INK)
	for x in range(173,788,18): line(x,504,x+8,504,STEEL)
	for x in [225,735]:
		var c:=MINT if x==225 else ORANGE
		box(x-13,466,26,30,STEEL)
		box(x-8,450,16,21,PANEL)
		box(x-5,455,10,4,c)
	label(208,526,"营地",11,MINT)
	label(718,526,"前哨",11,ORANGE)
