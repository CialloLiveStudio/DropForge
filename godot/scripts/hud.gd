extends "res://scripts/forge_art.gd"
func _draw()->void:
	var s:PackedFloat32Array=host.data
	label(14,134,"Wave %d/5"%int(s[2]),24)
	for i in 2:
		var hp:=s[3+i]
		var limit:=100.0 if i==0 else s[5]
		var y:=171+44*i
		label(115,y-10,"%d / %d"%[ceili(hp),int(limit)],11)
		box(14,y,162,6,INK)
		box(14,y,162*clampf(hp/limit,0,1),6,MINT if i==0 else ORANGE)
	if s[11]>0:
		var tier:=int(s[20])
		label(14,305,GRADES[tier-1]+"   %.2f×"%s[21],20,TIERS[tier-1])
		var tags:=PackedStringArray()
		for i in 10:
			if int(s[22])&(1<<i): tags.append(TRAITS[i])
		for row in ceili(tags.size()/4.0): label(14,330+row*16," · ".join(tags.slice(row*4,row*4+4)),11)
	else: label(14,305,"重装  %.1f s"%(s[9]/60),16)
	label(780,450,"×%d"%int(s[6]),26,GOLD)
	label(845,447,"%d HIT"%int(s[15]),13)
	var idx:=17+int(s[11])*9+12
	for i in 3:
		var lit:=s[7]>0 or (int(s[idx+3])&(1<<i))!=0
		draw_circle(Vector2(877+24*i,474),5,GOLD if lit else STEEL)
	if s[8]>0: box(641,360-s[8]*85,8,s[8]*85,GOLD)
	for i in ceili(s[10]/60):box(213,35+i*7,38,3,MINT)
	for i in int(s[-2]):box(680,35+i*7,38,3,GOLD)
	var phase:=int(s[1])
	if phase==0:return
	box(213,154,534,205,INK)
	line(213,154,747,154,MINT,2)
	if phase==1:
		label(229,187,"机台模块改装   /   3 选 1",22)
		for i in host.offers.size():
			var m:int=host.offers[i]
			var b:=m/3
			var r:=card_rect(i)
			draw_rect(r,PANEL)
			var x:=r.position.x+9
			label(x,230,"[%d]  %s"%[i+1,BAYS[b]],11,COLORS[m])
			label(x,258,NAMES[m],16)
			label(x,287,"撞击空投  "+MINIONS[m],12)
			label(x,312,"注入词条  "+TRAITS[AFFIX[m]],12,COLORS[m])
	else:
		label(267,244,"战役胜利" if phase==2 else "营地失守",32,GOLD)
		label(267,298,"[ENTER] 重新开局",16)
