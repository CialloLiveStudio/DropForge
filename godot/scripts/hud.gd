extends "res://scripts/forge_art.gd"

func _draw()->void:
	var s:PackedFloat32Array=host.data
	var forge:=forge_offset(s)
	var hero:=int(s[forge])
	var pips:=int(s[forge+1])
	var c:=cabinet_offset(s)
	var pulse:=0.5+0.5*cos(s[0]*0.13)
	for y in [12,616]:
		stamp("hud_panel",Vector2(902,y+46),Vector2(732,92))
	label(552,36,"CLOUDBANK   /   FLAG %02d"%int(s[2]),14,GOLD)
	label(552,64,"BASE  %03d"%int(s[3]),20,PAPER)
	box(553,75,119,4,STEEL)
	box(553,75,119*s[3]/100,4,MINT)
	for i in 2:
		draw_circle(Vector2(689+i*14,77),4,GOLD if i<int(s[-5]) else STEEL)
	var portrait:Texture2D=host.play.registry.textures[8+hero]
	var size:=portrait.get_size()*74.0/portrait.get_height()
	draw_texture_rect(portrait,Rect2(Vector2(770-size.x/2,18),size),false)
	label(817,36,"HERO FORGE   /   "+CLASSES[hero],15,CLASS_COLORS[hero])
	for i in 3:
		draw_circle(Vector2(824+18*i,55),5,GOLD if i<pips else STEEL)
	if pips==3:
		var details:int=host.play.unit_details(s)+5*int(s[12])
		for i in int(s[12]):
			var star:=int(s[details+7*i])
			if star>0 and int(s[details+7*i+1])==hero:
				stamp("crown_%d"%mini(3,star+1),Vector2(923,55),Vector2(25,10))
				break
		stamp("glow_gold",Vector2(773,55),Vector2(88,88),Color(1,1,1,pulse*0.4))
		label(817,82,CLASSES[hero]+"就绪 · 打入空投口或按 [S/SPACE] 出击",12,GOLD)
	else: label(817,82,"%d / 3"%pips,14,PAPER)
	label(1116,39,"COMBO   ×%d"%int(s[6]),18,GOLD)
	for i in 6:
		var x:=1123+i*23
		draw_circle(Vector2(x,69),7,PANEL)
		if i<int(s[c+7]):stamp("ball_t%d"%(1+int(s[c+8+i])),Vector2(x,69),Vector2(14,14))
	for i in 4:
		var m:=int(host.installed[i])
		var x:=548+126*i
		stamp("upgrade_card",Vector2(x+61,660),Vector2(122,69))
		stamp("module_%02d"%m,Vector2(x+20,657),Vector2(30,30))
		label(x+40,655,SHORT_NAMES[m],14,PAPER)
		label(x+40,678,CLASSES[int(host.table.classes[m])],12,GOLD)
	line(1060,645,1248,645,BRASS,2)
	for i in 5:
		var x:=1060+i*46
		var color:=MINT if i<int(s[2]) else STEEL
		line(x,651,x,635,color,1.5)
		draw_colored_polygon(PackedVector2Array([Vector2(x,635),Vector2(x+10,638),Vector2(x,641)]),color)
	label(1057,682,"[A/D]  [W]  [SPACE]  [S]",15,PAPER)
	var phase:=int(s[1])
	if phase==1:
		for i in host.offers.size():
			var rect:=card_rect(i)
			var m:=int(host.offers[i])
			stamp("upgrade_card",rect.get_center(),rect.size)
			stamp("module_%02d"%m,rect.get_center()-Vector2(0,16),Vector2(48,48))
			label(rect.position.x+14,rect.end.y-20,"[%d]  %s · %s"%[i+1,SHORT_NAMES[m],CLASSES[int(host.table.classes[m])]],15,GOLD)
	elif phase>1:
		stamp("upgrade_card",Vector2(910,321),Vector2(330,110))
		label(810,318,"VICTORY" if phase==2 else "BASE LOST",32,GOLD)
		label(810,352,"[ENTER]  重新开始",16,PAPER)
