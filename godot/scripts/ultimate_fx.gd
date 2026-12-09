extends "res://scripts/forge_art.gd"

const CUE_AUDIO:=["Plunge","Clack","Pop","Ramp","Orbit","Drain","Drop","Clack","Defuse","Quickhack","Surge","Quickhack","Charge","Barrage","Cannon","Pulse","IceGlitch","Sandy","BallReady","Alarm","Shock","Cannon","Skill"]
const SKILL_CUES:=[Q.BARRIER,Q.MONOWIRE,Q.CROSSHAIR,Q.SLASH]
const PORTRAITS:=["hero_paladin_attack","hero_alchemist_attack","hero_demolisher_attack","hero_berserker_attack"]
const MOVES:=["AEGIS BARRIER","MONOWIRE","HE BARRAGE","IAIDO SLASH"]
var flashes:Dictionary={}
var hits:Array[Dictionary]=[]
var effects:Array[Dictionary]=[]
var skill_lights:=PackedFloat32Array([0,0,0,0])
var banner:=-1
var banner_left:=0.0
var impact_frames:=0
var cooldown:=0.0
var shake:=Vector2.ZERO
var last_event:=-1
var was_dash:=false

func reset()->void:
	flashes.clear()
	hits.clear()
	effects.clear()
	skill_lights.fill(0)
	banner_left=0
	last_event=-1
	was_dash=false
	impact_frames=0
	cooldown=0
	shake=Vector2.ZERO
	host.play.position=Vector2.ZERO
	host.cabinet.position=Vector2.ZERO

func impact()->void:
	if cooldown<=0:
		impact_frames=2
		cooldown=1.2

func sync(before:PackedFloat32Array)->void:
	var rows:PackedFloat32Array=host.events
	var newest:=last_event
	var wireless_frames:Dictionary={}
	for i in range(0,rows.size(),V.STRIDE):
		if int(rows[i])==Q.MONOWIRE:wireless_frames[int(rows[i+V.FRAME])]=true
	for j in range(0,rows.size(),V.STRIDE):
		var frame:=int(rows[j+V.FRAME])
		if frame<=last_event:continue
		newest=maxi(frame,newest)
		var cue:=int(rows[j])
		var p:=vec(rows,j+V.X)
		var end:=vec(rows,j+V.TO_X)
		host.audio.play_cue(CUE_AUDIO[cue],1.0,p)
		if cue==Q.SHIELD_BREAK or (cue==Q.INTERRUPT and not wireless_frames.has(frame) and (was_dash or host.state[R.DASH]>0)):
			impact()
		var id:=SKILL_CUES.find(cue)
		if id>=0:
			skill_lights[id]=.65
			banner=id
			banner_left=.65
		if cue in [Q.BARRIER,Q.MONOWIRE,Q.BARRAGE,Q.SLASH,Q.CHAIN,Q.SHATTER,Q.DOMINO,Q.BACKSTAB,Q.SHIELD_BREAK,Q.INTERRUPT,Q.POP]:
			if cue in [Q.BACKSTAB,Q.SHIELD_BREAK,Q.INTERRUPT]:
				for k in range(effects.size()-1,-1,-1):
					if effects[k].kind==cue and p.distance_squared_to(effects[k].p)<900:
						effects.remove_at(k)
						break
			effects.append({"kind":cue,"p":p,"end":end,"left":rows[j+V.LIFE]})
	last_event=newest
	was_dash=host.state[R.DASH]>0
	var e:PackedFloat32Array=host.enemies
	if e.size()==before.size():
		for j in range(0,e.size(),E.STRIDE):
			var damage:=before[j+E.HP]-e[j+E.HP]
			if damage<=0:continue
			var pos:=vec(e,j+E.X)
			var part:=e[j+E.KIND]>=4 and e[j+E.HP]<=0
			var amount:=ceili(damage)
			for k in range(hits.size()-1,-1,-1):
				if hits[k].slot==j:
					amount+=int(hits[k].damage)
					hits.remove_at(k)
					break
			hits.append({"slot":j,"p":pos,"damage":amount,"part":part,"kind":int(e[j+E.KIND]),"left":.54})
			flashes[j]=.09
			shake=(pos-vec(host.balls,B.X)).normalized()*3.2
			var on_ball:=false
			for i in range(0,host.balls.size(),B.STRIDE):
				var reach:=e[j+E.RADIUS]+float(host.balls[i+B.RADIUS])+8
				if pos.distance_to(vec(host.balls,i+B.X))<=reach:
					on_ball=true
					break
			if on_ball:
				host.audio.play_cue("Clack",.78,pos)
			if host.state[R.HITSTOP]<=0:host.freeze=maxf(host.freeze,.035)
			if part:impact()
	queue_redraw()

func advance(dt:float)->void:
	for list:Array in [hits,effects]:
		for i in range(list.size()-1,-1,-1):
			list[i].left-=dt
			if list[i].left<=0:list.remove_at(i)
	for k in flashes.keys():
		flashes[k]-=dt
		if flashes[k]<=0:flashes.erase(k)
	for i in 4:skill_lights[i]=maxf(0,skill_lights[i]-dt)
	banner_left=maxf(0,banner_left-dt)
	cooldown=maxf(0,cooldown-dt)
	impact_frames=maxi(0,impact_frames-1)
	shake=shake.move_toward(Vector2.ZERO,dt*46)
	host.play.position=shake
	host.cabinet.position=shake
	queue_redraw()

func shards(p:Vector2,t:float,large:bool)->void:
	for i in (14 if large else 6):
		var d:=Vector2.from_angle(i*2.4)
		var at:=p+d*(10+t*(180 if large else 89))+Vector2.DOWN*t*t*85
		var size:=(9.0 if large else 3.5)*(1-t)
		draw_colored_polygon(PackedVector2Array([at,at-d*size+d.orthogonal()*size*.33,at-d*size*1.7]),Color(GOLD if i%2 else PAPER,1-t))

func draw_fragments(texture:Texture2D,p:Vector2,t:float)->void:
	var corners:=[Vector2.ZERO,Vector2(.5,0),Vector2.RIGHT,Vector2(1,.5),Vector2.ONE,Vector2(.5,1),Vector2.DOWN,Vector2(0,.5)]
	var middle:=Vector2(.5,.5)
	for i in corners.size():
		var uv:=PackedVector2Array([corners[i],corners[(i+1)%corners.size()],middle])
		var direction:=(uv[0]+uv[1]-middle*2).normalized()
		var vertices:=PackedVector2Array()
		for pt in uv:
			vertices.append(p+((pt-middle)*42).rotated(t*(3 if i%2 else -3))+direction*t*150+Vector2.DOWN*t*t*128)
		draw_polygon(vertices,PackedColorArray([Color(1,1,1,1-t)]),uv,texture)

func _draw()->void:
	if host.state.is_empty():return
	for h in hits:
		var t:=.54-float(h.left)
		shards(h.p,t,h.part)
		if h.part:
			draw_fragments(tex("prop_swivel_cannon" if h.kind==4 else CORES[2]),h.p,t)
			label(h.p.x-53,h.p.y+44,("CANNON" if h.kind==4 else "SHIELD CORE")+"  /  OFFLINE",11,GOLD)
		label(h.p.x+16,h.p.y-20-t*48,"-%d"%h.damage,18,PAPER)
	for fx in effects:
		var p:Vector2=fx.p
		var t:=.45-float(fx.left)
		var alpha:=clampf(fx.left/.18,0,1)
		match int(fx.kind):
			Q.MONOWIRE:
				var y:=lerpf(139,606,t/.45)
				draw_line(Vector2(0,y),Vector2(720,y),Color(MINT,.18*alpha),18,true)
				draw_line(Vector2(0,y),Vector2(720,y),Color(MINT,alpha),2,true)
			Q.SLASH:
				var v:=Vector2(520,610)
				draw_line(p-v,p+v,Color(TINTS[3],alpha*.22),17,true)
				draw_line(p-v,p+v,Color(PAPER,alpha),2.5,true)
			Q.CHAIN,Q.DOMINO:draw_line(p,fx.end,Color(MINT,alpha),3,true)
			Q.BARRIER:draw_arc(p.lerp(fx.end,.5),18+200*t,PI,TAU,56,Color(GOLD,alpha*.6),3,true)
			Q.SHATTER,Q.BARRAGE:
				if fx.kind==Q.SHATTER:draw_fragments(tex("prop_ice_bomb"),p,t)
				shards(p,t,true)
				draw_arc(p,18+t*240,0,TAU,60,Color(TINTS[2],alpha),3,true)
			Q.POP:draw_arc(p,22+t*16,0,TAU,36,Color(TINTS[2],alpha*.5),1.5,true)
			Q.BACKSTAB,Q.SHIELD_BREAK,Q.INTERRUPT:
				var msg:String={Q.BACKSTAB:"背刺暴击!",Q.SHIELD_BREAK:"破盾!",Q.INTERRUPT:"中断!"}[fx.kind]
				var offset:float={Q.BACKSTAB:0,Q.SHIELD_BREAK:18,Q.INTERRUPT:36}[fx.kind]
				label(p.x-46,p.y-54-t*45-offset,msg,18,GOLD)
	if host.state[R.BARRAGE]>0:
		var p:=vec(host.state,R.BARRAGE_X)
		var radius:float=22+host.state[R.BARRAGE]*120
		draw_arc(p,radius,0,TAU,40,TINTS[2],2,true)
		for i in 4:
			var d:=Vector2.from_angle(i*PI/2)
			draw_line(p+d*(radius-6),p+d*(radius+9),TINTS[2],2)
	if impact_frames>0:
		draw_rect(Rect2(5,80,710,890),Color(PAPER,.22),false,4)
	if banner_left>0:
		var y:=678.0
		var x:=0.0
		var found:=false
		for anchor in [Vector2(0,678),Vector2(463,678),Vector2(0,156),Vector2(463,156)]:
			var clear:=true
			for j in range(0,host.balls.size(),B.STRIDE):
				if Rect2(anchor,Vector2(257,60)).grow(host.balls[j+B.RADIUS]+4).has_point(vec(host.balls,j+B.X)):
					clear=false
					break
			if clear:
				y=anchor.y
				x=anchor.x
				found=true
				break
		if not found:return
		var slide:=1.0-minf(smoothstep(0,.09,.65-banner_left),smoothstep(0,.12,banner_left))
		draw_set_transform(Vector2(x+(-257 if x==0 else 257)*slide,0),0,Vector2.ONE)

		var color:Color=TINTS[banner]
		draw_colored_polygon(PackedVector2Array([Vector2(0,y),Vector2(257,y),Vector2(230,y+60),Vector2(0,y+60)]),Color(INK,.86))
		draw_line(Vector2(0,y),Vector2(257,y),color,2)
		var sheet:=tex(PORTRAITS[banner])
		var side:=float(sheet.get_height())
		draw_texture_rect_region(sheet,Rect2(3,y+2,67,56),Rect2(2.23*side,.06*side,.55*side,.46*side))
		label(75,y+21,SKILLS[banner],12,color)
		label(74,y+47,MOVES[banner],20,PAPER)
