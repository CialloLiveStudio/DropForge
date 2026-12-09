extends "res://scripts/forge_art.gd"

const DAEMONS:=["ARC JUMP","SANDY RESONANCE","NO SAFETY","SHIELD COUNTER","ICE FEEDBACK","SHATTER SPLIT","HIGH VOLTAGE","PSYCHO SURGE"]
const TAGS:=["AJ","SR","NS","SC","IF","SS","HV","PS"]
const CORE_NAMES:=["SANDEVISTAN","NANOSPLIT","BLACKWALL","GORILLA"]
const DESCRIPTIONS:=["Chain bumper hits to targets","Overclock spawns a core","Boost damage, disable post","Reflect blocked damage","ICE breach grants shield","Split cores on shatter","Charge heroes on combos","Overclock grants frenzy"]

func panel(r:Rect2,color:Color,cut:=9.0)->void:
	var a:=r.position
	var b:=r.end
	draw_colored_polygon(PackedVector2Array([a,Vector2(b.x-cut,a.y),Vector2(b.x,a.y+cut),b,Vector2(a.x+cut,b.y),Vector2(a.x,b.y-cut)]),color)

func hazard(x:float,y:float,count:int,color:Color)->void:
	for i in count:
		line(x+i*8,y+6,x+5+i*8,y,color,3)

func _draw()->void:
	var s:PackedFloat32Array=host.data
	var c:PackedInt32Array=host.cyber
	var r:RoundView=host.round_state
	box(0,0,720,68,INK)
	box(0,66,720,2,GOLD)
	panel(Rect2(0,0,90,66),GOLD)
	label(12,21,"FLAG",12,INK)
	label(10,51,"%02d / 05"%int(s[2]),20,INK)
	label(104,17,"CORE   /   NEXT 3",11,MINT)
	for i in 4:
		var x:=118+36*i
		stamp(CORES[c[i]],Vector2(x,41),Vector2.ONE*(35 if i==0 else 25))
		if i==0:box(x-14,60,28,2,CORE_COLORS[c[i]])
	line(254,11,254,56,Color("#384155"))
	label(269,20,"SPINE LOAD",13,PAPER)
	label(387,20,"%.1f / 14s"%(r.load_fraction*14),12,GOLD)
	box(269,29,193,6,Color("#32394A"))
	if r.load_fraction>0:box(269,29,193*r.load_fraction,6,GOLD)
	label(269,55,"%s    /    %02d%%"%["RESOLUTION" if r.resolving else "BULLET TIME",roundi(r.speed*100)],13,ORANGE if r.resolving else MINT)
	label(487,18,"CYBERWARE   /   DAEMONS",12,GOLD)
	var equipped:PackedStringArray=[]
	for i in DAEMONS.size():
		if c[4]&(1<<i):equipped.append(TAGS[i])
	for i in 5:
		var x:=487+44*i
		var filled:=i<equipped.size()
		panel(Rect2(x,27,36,27),Color("#19424B") if filled else Color("#242A3E"),4)
		label(x+7,46,equipped[i] if filled else "--",12,MINT if filled else STEEL)
	box(0,660,720,32,INK)
	box(0,660,720,1,Color("#5C5963"))
	for i in 3:
		var x:=240*i
		var active:=i==r.column
		var tint:=GOLD if active else STEEL
		if active:box(x,661,240,29,Color("#272719"))
		box(x,690,240,2,tint if active else Color("#363D50"))
		label(x+12,681,"%02d   %s"%[i+1,RoundView.COLUMNS[i]],13,tint)
		if active:
			label(x+183,680,"LOCK",11,GOLD)
			line(r.target_x,661,r.target_x,666,GOLD,2)
			line(r.target_x,685,r.target_x,691,GOLD,2)
	box(0,1000,720,40,INK)
	box(0,1000,720,2,MINT)
	label(13,1017,"TEAM ENERGY SHIELD",11,MINT)
	label(179,1028,"%03d"%ceili(r.shield),19,PAPER)
	box(14,1024,150,6,Color("#2E4653"))
	if r.shield>0:box(14,1024,150*r.shield/maxf(60,r.shield),6,MINT)
	line(234,1009,234,1032,Color("#3C4953"))
	label(255,1026,"[A/D]  FLIP",14,PAPER)
	label(394,1026,"[W]  NUDGE",14,PAPER)
	label(536,1026,"[SPACE]  PLUNGE",14,MINT)
	if int(s[1])==1:draw_rewards()
	elif int(s[1])>1:
		panel(Rect2(195,782,330,110),INK)
		label(260,838,"VICTORY" if int(s[1])==2 else "SQUAD DOWN",32,GOLD)
		label(260,872,"[ENTER]  重新开始",16,PAPER)

func draw_rewards()->void:
	box(0,692,720,308,Color(INK,0.76))
	panel(Rect2(24,713,427,34),GOLD)
	label(39,737,"CYBERWARE EXCHANGE    /    SELECT ONE",17,INK)
	hazard(638,729,7,GOLD)
	for i in host.rewards.size():
		var r:=card_rect(i)
		var x:=r.position.x
		var y:=r.position.y
		var reward:int=host.rewards[i]
		panel(r,GOLD)
		panel(r.grow(-2),INK)
		panel(Rect2(x+2,y+2,43,31),GOLD,6)
		label(x+11,y+25,"%02d"%(i+1),19,INK)
		label(x+59,y+23,"DAEMON" if reward<8 else "CORE EXPANSION",12,MINT)
		var name_text:String=DAEMONS[reward] if reward<8 else CORE_NAMES[reward-8]
		label(x+14,y+61,name_text,19,GOLD)
		label(x+14,y+84,DESCRIPTIONS[reward] if reward<8 else "Add to your core queue",13,PAPER)
		line(x+14,y+100,x+201,y+100,STEEL)
		label(x+14,y+127,"INSTALL" if reward<8 else "EXPAND",13,PAPER)
		label(x+168,y+128,"[%d]"%(i+1),16,MINT)
