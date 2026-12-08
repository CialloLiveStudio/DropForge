extends "res://scripts/forge_art.gd"

func _draw()->void:
	var s:PackedFloat32Array=host.data
	var forge:=forge_offset(s)
	var hero:=int(s[forge])
	var pips:=int(s[forge+1])
	var c:=cabinet_offset(s)
	var pulse:=0.5+0.5*cos(s[0]*0.13)
	box(0,0,720,64,Color(INK,0.92))
	label(16,25,"FLAG  %d / 5"%int(s[2]),15,GOLD)
	label(16,49,"BASE  %03d"%int(s[3]),16)
	box(109,38,72,4,STEEL)
	box(109,38,72*s[3]/100,4,MINT)
	for i in 2:draw_circle(Vector2(120+i*19,21),5,GOLD if i<int(s[-5]) else STEEL)
	var portrait:Texture2D=host.play.registry.textures[8+hero]
	var size:=portrait.get_size()*56.0/portrait.get_height()
	draw_texture_rect(portrait,Rect2(Vector2(250-size.x/2,4),size),false)
	label(292,25,"HERO FORGE   /   "+CLASSES[hero],15,CLASS_COLORS[hero])
	for i in 3:draw_circle(Vector2(298+18*i,44),5,GOLD if i<pips else STEEL)
	if pips==3:label(354,49,"[S/SPACE]",14,GOLD.lerp(PAPER,pulse))
	label(540,24,"COMBO   ×%d"%int(s[6]),16,GOLD)
	for i in 6:
		var p:=Vector2(550+i*24,44)
		draw_circle(p,6,PANEL)
		if i<int(s[c+7]):stamp("prop_ball_chrome",p,Vector2(13,13),AMMO_COLORS[int(s[c+8+i])])
	for i in 3:
		var title:String=["SHIELD","SHOCKWAVE","DEEP STRIKE"][i]
		box(78+i*240,670,85,17,INK)
		label(80+i*240,683,title,12,GOLD)
	box(0,1000,720,40,Color(INK,0.92))
	for i in 4:
		var m:=int(host.installed[i])
		stamp(["prop_bumper_idle","prop_drop_pod","prop_drop_target","prop_slingshot"][i],Vector2(19+i*84,1020),Vector2(20,21))
		label(31+i*84,1025,SHORT_NAMES[m],11)
	line(351,1024,466,1024,BRASS)
	for i in 5:
		var x:=353+27*i
		var color:=MINT if i<int(s[2]) else STEEL
		line(x,1028,x,1011,color,1.5)
		draw_colored_polygon(PackedVector2Array([Vector2(x,1011),Vector2(x+9,1013),Vector2(x,1017)]),color)
	label(500,1026,"[A/D]   [W]   [SPACE]   [S]",15)
	var phase:=int(s[1])
	if phase==1:
		for i in host.offers.size():
			var rect:=card_rect(i)
			var m:=int(host.offers[i])
			draw_rect(rect,Color(INK,0.94))
			draw_rect(rect,BRASS,false,2)
			var image:Texture2D=host.play.registry.textures[8+int(host.table.classes[m])]
			var dims:=image.get_size()*78/image.get_height()
			draw_texture_rect(image,Rect2(rect.get_center()-dims/2-Vector2(0,9),dims),false)
			label(rect.position.x+14,rect.end.y-20,"[%d]  %s · %s"%[i+1,SHORT_NAMES[m],CLASSES[int(host.table.classes[m])]],15,GOLD)
	elif phase>1:
		box(195,782,330,110,Color(INK,0.94))
		label(260,838,"VICTORY" if phase==2 else "BASE LOST",32,GOLD)
		label(260,872,"[ENTER]  重新开始",16,PAPER)
