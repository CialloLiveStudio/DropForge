extends "res://scripts/forge_art.gd"

var bay_art:=Node2D.new()
var last_install:=PackedInt32Array()

func caption(parent:Node,x:float,baseline:float,title:String,px:int,color:=PAPER)->void:
	var l:=Label.new()
	l.text=title
	l.add_theme_font_override("font",FONT)
	l.add_theme_font_size_override("font_size",px)
	l.add_theme_color_override("font_color",color)
	l.position=Vector2(x,baseline-FONT.get_ascent(px))
	l.mouse_filter=Control.MOUSE_FILTER_IGNORE
	parent.add_child(l)

func _ready()->void:
	sprite("hud_panel",Vector2(80,270),Vector2(159,538),self)
	sprite("hud_panel",Vector2(880,270),Vector2(159,538),self)
	sprite("playfield_base",Vector2(480,195),Vector2(464,390),self)
	sprite("cabinet_frame_glass",Vector2(480,195),Vector2(464,390),self)
	sprite("trench_bridge_bg",Vector2(480,465),Vector2(624,150),self)
	sprite("palmette",Vector2(205,309),Vector2(58,80),self)
	sprite("palmette",Vector2(753,211),Vector2(36,50),self)
	sprite("drop_pod",point(host.table.pod),Vector2(1.18,0.805)*float(host.table.pod_mouth)*64/27,self)
	sprite("magnet_disc",point(host.table.saucer),Vector2(1.18,0.805)*13*64/27,self)
	sprite("lock",point(host.table.lock),Vector2(25,20),self)
	for entry in [[host.table.pod,"DROP POD",-24,-17],[host.table.saucer,"MAGNET",-16,18],
			[host.table.lock,"LOCK",-11,-14],[host.table.ramp,"WIRE",13,-12]]:
		var at:=point(entry[0])
		caption(self,at.x+entry[2],at.y+entry[3],entry[1],8,BRASS)
	for entry in [
		[14,24,"DROP FORGE",20,BRASS],[14,49,"弹珠铸造战线",14,PAPER],
		[14,91,"CAMPAIGN   /   战况",11,BRASS],[14,160,"我方营地",12,PAPER],[14,204,"本旗敌军",12,PAPER],
		[14,263,"FORGE   /   主球监视器",11,BRASS],[14,398,"CONTROL   /   操作",11,BRASS],
		[14,420,"[A/←]  左摆臂",12,PAPER],[14,441,"[D/→]  右摆臂",12,PAPER],
		[14,463,"[SPACE]  按住蓄力",12,PAPER],[14,485,"[W] 轻推   [S] 空投",12,PAPER],
		[14,521,"CLOUDBANK  /  V0.9.0",10,BRASS],
		[811,24,"BAY CONTROL",19,BRASS],[811,49,"机台模块",14,PAPER],
		[811,411,"CHAIN   /   全局倍率",11,BRASS],[811,476,"MULTIBALL",11,PAPER],
		[811,520,"ORBITAL SYSTEMS",10,BRASS],
		[173,30,"BALL SAVE",10,BRASS],[173,107,"SHOT MAP",10,BRASS],
		[173,130,"I     风车",11,PAPER],[173,150,"II    高架",11,PAPER],[173,170,"III   核心",11,PAPER],
		[173,190,"IV   空投",11,PAPER],[173,210,"V    分流",11,PAPER],
		[721,30,"SPOTLIGHT",10,BRASS],[721,109,"MAGAZINE",10,BRASS],
		[721,133,"铁球",11,PAPER],[721,153,"重金球",11,GOLD],[721,173,"火焰球",11,ORANGE],
		[721,252,"PLUNGER",10,BRASS],[721,277,"I     96%",11,PAPER],[721,297,"II    55%",11,PAPER],[721,317,"III   75%",11,PAPER],
		[179,407,"VIADUCT   /   战壕",11,BRASS],[204,518,"营地",10,MINT],[735,518,"入侵",10,RED]]:
		caption(self,entry[0],entry[1],entry[2],entry[3],entry[4])
	add_child(bay_art)

func install(mods:PackedInt32Array)->void:
	if mods==last_install:return
	last_install=mods.duplicate()
	for child in bay_art.get_children():
		bay_art.remove_child(child)
		child.queue_free()
	for i in 4:
		var m:=mods[i]
		var y:=81+74*i
		sprite("upgrade_card",Vector2(879,y+33),Vector2(143,66),bay_art)
		sprite("module_%02d"%m,Vector2(932,y+35),Vector2(21,21),bay_art)
		caption(bay_art,817,y+15,BAYS[i],10,BRASS)
		caption(bay_art,817,y+36,NAMES[m],14)
		caption(bay_art,817,y+53,MINIONS[m]+" · "+TRAITS[AFFIX[m]],10,MINT)
	for v in host.table.pops:
		sprite("module_%02d"%mods[0],point(v),Vector2(1.18,0.805)*float([15,13,17][mods[0]])*64/26,bay_art)
	sprite("module_%02d"%mods[1],point(host.table.ramp),Vector2(34,18),bay_art)
	for side in 2:
		var key:="sling_%d_%d"%[side,mods[3]-9]
		var dim:=tex(key).get_size()
		var tri:PackedVector2Array=host.table.slings[side]
		var a:=point(tri[0])
		var b:=point(tri[2])
		sprite(key,Vector2(minf(a.x,b.x),a.y)-Vector2(3,3)+dim/2,dim,bay_art)
