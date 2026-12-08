extends "res://scripts/forge_art.gd"
func _draw()->void:
	var s:PackedFloat32Array=host.data
	label(14,134,"Flag %d/5"%int(s[2]),24)
	for i in 2:
		var hp:=s[3+i]
		var limit:=100.0 if i==0 else s[5]
		var y:=171+44*i
		label(96,y-10,"%d / %d"%[ceili(hp),int(limit)],11)
		box(14,y,134,6,INK)
		box(14,y,134*clampf(hp/limit,0,1),6,MINT if i==0 else ORANGE)
	if s[11]>0:
		var tier:=int(s[20])
		label(14,305,GRADES[tier-1]+"   %.2f×"%s[21],20,TIERS[tier-1])
		var tags:=PackedStringArray()
		for i in 10:
			if int(s[22])&(1<<i): tags.append(TRAITS[i])
		if int(s[22])&1024:tags.append("灼烧")
		for row in ceili(tags.size()/4.0): label(14,321+row*13," · ".join(tags.slice(row*4,row*4+4)),11)
	else: label(14,305,"观战充能" if s[9]>0 else "应急铸造",17,GOLD)
	var c:=cabinet_offset(s)
	var count:=int(s[c+7])
	var text:="弹仓  %d/6   "%count
	for i in count:text+=AMMO_NAMES[int(s[c+8+i])]
	label(14,364,text,13,GOLD)
	if s[MANUAL_DROP_READY]>0 and int(s[1])==0:
		var pulse:=MINT.lerp(GOLD,0.5+0.5*sin(s[0]*0.13))
		label(14,379,"[S/SPACE] 空投就绪",12,pulse)
		box(410,378,138,17,INK)
		label(420,391,"[S/SPACE] 空投就绪",13,pulse)
	label(683,370,str(count),12,GOLD)
	for i in count:draw_circle(Vector2(684+(i%3)*7,348+(i/3)*7),3,AMMO_COLORS[int(s[c+8+i])])
	if s[11]==0:
		var progress:=1-s[9]/270.0 if s[9]>0 else s[c+5]/600.0
		box(14,317,134,5,STEEL)
		box(14,317,134*progress,5,GOLD)
		label(14,342,"%.1f s"%(s[9]/60.0 if s[9]>0 else (600-s[c+5])/60.0),13)

	label(809,450,"×%d"%int(s[6]),26,GOLD)
	label(866,447,"%d HIT"%int(s[15]),13)
	label(722,55,"%d / 3"% (int(s[CHEVRON_HITS])%3),18,GOLD)
	label(722,77,"共鸣潮汐 ×%d"%int(s[SURGES]),10,MINT)
	for i in 5:
		if int(s[SPOTLIGHT])&(1<<i):
			stamp("chevron_lit",Vector2(235,126+20*i),Vector2(12,9))
	if s[SURGE_TIME]>0:
		stamp("upgrade_card",Vector2(480,403),Vector2(194,23))
		label(401,408,"共鸣潮汐  /  RESONANCE",13,GOLD)
	elif s[-3]>0:
		label(427,408,"营地警报",13,RED)
	var idx:=17+int(s[11])*9+12
	for i in 3:
		var lit:=s[7]>0 or (int(s[idx+3])&(1<<i))!=0
		draw_circle(Vector2(890+21*i,474),5,GOLD if lit else STEEL)
	if s[8]>0: box(688,312-s[8]*85,8,s[8]*85,GOLD)
	for i in ceili(s[10]/60):box(178,35+i*7,38,3,MINT)
	label(632,409,"军团战旗   ×%02d"%int(s[-6]),13,GOLD)
	for i in 2:
		draw_circle(Vector2(216+i*14,445),5,MINT if i<int(s[-5]) else STEEL)
	var progress:=(s[2]-s[4]/s[5])/5.0
	box(168,522,624,14,PANEL)
	box(168,522,624*progress,14,STEEL)
	for i in 5:
		var x:=170+124.8*i
		line(x,523,x,535,MINT if i<s[2] else STEEL,2)
		label(x+6,533,"FLAG  %d"%(i+1),10,PAPER if i<s[2] else STEEL)
	var phase:=int(s[1])
	if phase==0:return
	draw_texture(tex("upgrade_panel"),Vector2(213,154))
	if phase==1:
		label(229,187,"机台模块改装   /   3 选 1",22)
		for i in host.offers.size():
			var m:int=host.offers[i]
			var b:=m/3
			var r:=card_rect(i)
			draw_texture(tex("upgrade_card"),r.position)
			stamp("module_%02d"%m,r.position+Vector2(140,20),Vector2(25,25))
			var x:=r.position.x+9
			label(x,230,"[%d]  %s"%[i+1,BAYS[b]],11,COLORS[m])
			label(x,258,NAMES[m],16)
			label(x,287,"撞击空投  "+MINIONS[m],12)
			label(x,312,"注入词条  "+TRAITS[AFFIX[m]],12,COLORS[m])
	else:
		label(267,244,"战役胜利" if phase==2 else "营地失守",32,GOLD)
		if phase==2 and host.manual:label(268,272,"Casual-Human   /   SEED %02d"%host.seed_value,13,MINT)
		label(267,298,"[ENTER] 重新开局",16)
