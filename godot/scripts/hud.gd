extends "res://scripts/forge_art.gd"

const DAEMONS:=["ARC JUMP","SANDY RESONANCE","NO SAFETY","NEURAL RECYCLE","ICE FEEDBACK","SHATTER SPLIT","HIGH VOLTAGE","PSYCHO SURGE"]
const TAGS:=["AJ","SR","NS","NR","IF","SS","HV","PS"]
const CORE_NAMES:=["SANDEVISTAN","NANOSPLIT","BLACKWALL","GORILLA"]
const DESCRIPTIONS:=["Chain bumper hits to targets","Spawn a core on hero ult","Deploy with overdrive","Gain charge on hero loss","Repair on ICE breach","Split cores on shatter","Charge heroes on combos","Extend frenzy on overload"]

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
	var energy:=c[5]
	var pulse:=0.5+0.5*sin(s[0]*0.16)
	var accent:=RED.lerp(Color("#FF9050"),pulse) if energy>=4 else Color("#BAFF45")
	box(0,0,720,68,INK)
	box(0,66,720,2,GOLD)
	panel(Rect2(0,0,106,65),GOLD)
	label(10,24,"FLAG   %02d / 05"%int(s[2]),13,INK)
	label(10,52,"HP  %03d"%int(s[3]),19,INK)
	label(118,17,"CORE   /   NEXT 3",11,MINT)
	for i in 4:
		var x:=132+i*37
		stamp(CORES[c[i]],Vector2(x,43),Vector2.ONE*(39 if i==0 else 28))
		if i==0:box(x-16,62,32,2,MINT)
	line(275,8,275,58,STEEL)
	label(287,21,"CYBERPSYCHOSIS" if energy>=4 else "FORGE CHARGE",14,accent)
	label(438,22,"%d/%d"%[energy,5 if energy>=4 else 3],16,accent)
	for i in 5:
		panel(Rect2(287+i*36,29,32,10),accent if i<energy else Color("#34374C"),3)
	if energy>=3:label(287,58,"[S/SPACE]  DROP",13,accent)
	else:label(287,58,CLASSES[int(s[forge_offset(s)])],12,PAPER)
	label(497,20,"CYBERWARE  /  DAEMONS",12,GOLD)
	var slot:=0
	for i in 5:
		panel(Rect2(496+i*44,28,36,28),Color("#30344D"),5)
		label(508+i*44,47,"-",13,STEEL)
	for i in DAEMONS.size():
		if c[4]&(1<<i):
			panel(Rect2(496+slot*44,28,36,28),MINT,5)
			label(503+slot*44,47,TAGS[i],13,INK)
			slot+=1
	if energy>=4:
		for i in 8:
			var y:=80+fmod(i*127+s[0]*3,898)
			var w:=3+9*pulse
			box(0,y,w,19,accent)
			box(720-w,y+25,w,23,accent)
	panel(Rect2(461,72,216,24),INK,6)
	label(470,89,"COMBO x%d"%int(s[6]),12,GOLD)
	var cabinet:=cabinet_offset(s)
	for i in 6:
		var p:=Vector2(557+i*20,84)
		draw_circle(p,5,Color("#30344D"))
		if i<int(s[cabinet+7]):
			stamp("prop_ball_chrome",p,Vector2(12,12),AMMO_COLORS[int(s[cabinet+8+i])])
	if c[10]>0:
		panel(Rect2(42,77,224 if c[11]>0 else 128,29),GOLD)
		label(54,97,"OVERDRIVE x MULTIBALL" if c[11]>0 else "OVERDRIVE",16,INK)
	for i in 3:
		var x:=68+240*i
		panel(Rect2(x,668,112,21),INK,5)
		label(x+9,683,["SHIELD","SHOCKWAVE","DEEP STRIKE"][i],12,GOLD)
	box(0,1000,720,40,INK)
	box(0,1000,720,2,GOLD)
	hazard(8,1016,3,GOLD)
	for i in 4:
		label(41+88*i,1026,SHORT_NAMES[host.installed[i]],13,PAPER)
	label(405,1026,"[A/D] FLIP     [W] NUDGE     [SPACE] FIRE",14,MINT)
	if int(s[1])==1:draw_rewards()
	elif int(s[1])>1:
		panel(Rect2(195,782,330,110),INK)
		label(260,838,"VICTORY" if int(s[1])==2 else "BASE LOST",32,GOLD)
		label(260,872,"[ENTER]  重新开始",16,PAPER)

func draw_rewards()->void:
	box(0,692,720,308,Color(INK,0.76))
	panel(Rect2(24,713,427,34),GOLD)
	label(39,737,"CYBERWARE EXCHANGE    /    SELECT ONE",17,INK)
	hazard(638,729,7,GOLD)
	for i in host.offers.size():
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
		label(x+14,y+127,SHORT_NAMES[host.offers[i]],16,PAPER)
		label(x+168,y+128,"[%d]"%(i+1),16,MINT)
