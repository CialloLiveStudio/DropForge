extends "res://scripts/forge_art.gd"

func _draw()->void:
	if host.state.is_empty():return
	var s:PackedFloat32Array=host.state
	box(0,0,720,76,INK)
	box(0,0,6,76,GOLD)
	label(20,21,"DROP FORGE",11,GOLD)
	label(18,53,"FLAG %d/5"%int(s[R.FLAG]),25,PAPER)
	label(155,21,"SQUAD INTEGRITY",11,STEEL)
	label(155,48,"%02d HP"%ceili(s[R.HP]),20)
	var shield:=PackedVector2Array([Vector2(224,34),Vector2(232,34),Vector2(232,41),Vector2(228,45),Vector2(224,41),Vector2(224,34)])
	draw_polyline(shield,MINT,1.3,true)
	label(236,47,"+%d"%ceili(s[R.SHIELD]),16,MINT)
	if s[R.SAVE]>0:label(155,65,"BALL SAVE   %.1fs"%s[R.SAVE],10,MINT)
	label(292,21,"SANDEVISTAN",11,STEEL)
	label(292,49,"%d%%"%roundi(s[R.CHARGE]*100),20,GOLD)
	for i in 2:
		box(292+i*52,56,47,3,EDGE)
		box(292+i*52,56,47*clampf(s[R.CHARGE]-i,0,1),3,GOLD)
	if s[R.FRENZY]>0:label(333,48,"2x  %.0fs"%s[R.FRENZY],11,MINT)
	label(424,21,"CORE QUEUE",11,STEEL)
	for i in 3:
		var core:=int(host.cyber[C.NEXT+i])
		stamp(CORES[core],Vector2(439+i*33,44),Vector2(30,30))
	label(548,21,"EQUIPPED DAEMONS",11,STEEL)
	var n:=0
	for i in 8:
		if int(host.cyber[C.DAEMONS]) & (1<<i) and n<5:
			var x:=548+n*31
			box(x,32,28,24,EDGE)
			label(x+4,49,DAEMONS[i].get_slice(" ",0).left(1)+DAEMONS[i].get_slice(" ",1).left(1),12,MINT)
			n+=1
	if n==0:label(549,48,"EMPTY",13,STEEL)
	box(0,75,720,1,EDGE)

	box(0,976,720,64,INK)
	box(0,976,720,1,EDGE)
	for i in 4:
		var x:=19+i*178
		var active:bool=host.fx.skill_lights[i]>0
		draw_circle(Vector2(x+4,993),3.5,TINTS[i] if active else Color(TINTS[i],.65))
		label(x+14,998,SKILLS[i],13,TINTS[i])
		pips(Vector2(x+14,1005),i,25,active)
	label(19,1030,"[A/D] 摆臂/瞄准    [SPACE] 发球/凌空冲刺    [W] 轻推",13,PAPER)
	if int(s[R.PHASE])==0:return
	box(0,620,720,163,Color(INK,.97))
	if int(s[R.PHASE])==1:
		label(28,657,"FLAG CLEAR   /   EQUIP DAEMON",21,GOLD)
		for i in host.rewards.size():
			var rect:=card_rect(i)
			draw_rect(rect,EDGE)
			label(rect.position.x+12,708,"[ %d ]"%(i+1),13,MINT)
			label(rect.position.x+12,740,DAEMONS[host.rewards[i]],19)
	else:
		label(36,686,"VICTORY" if int(s[R.PHASE])==2 else "SQUAD OFFLINE",32,GOLD)
		label(36,726,"[ ENTER ]  RESTART",16,PAPER)
