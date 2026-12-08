extends "res://scripts/forge_art.gd"

const SKILLS:=["穿界翠光","折跃闪斩","陨星裂震","晶棱永冻","琉璃穹盾","蚀刻毒域"]
const ICE:=Color("#a9deff")

func facet(center:Vector2,rx:float,ry:float,sides:int,color:Color,fill:float)->void:
	var points:=PackedVector2Array()
	for i in sides:
		var a:=-PI/2+TAU*i/sides
		points.append(center+Vector2(rx*cos(a),ry*sin(a)))
	draw_colored_polygon(points,Color(color,fill))
	points.append(points[0])
	draw_polyline(points,color,1.3,true)

func _draw()->void:
	var s:PackedFloat32Array=host.data
	var count:=int(s[12])
	var first:=53+9*int(s[11])
	var detail:int=host.play.unit_details(s)+5*count
	for i in count:
		var j:=first+9*i
		var n:=detail+7*i
		var p:=Vector2(s[j],s[j+1])
		if s[n+6]>0:facet(p-Vector2(0,13),13,21,6,ICE,0.36)
		var star:=int(s[n])
		if star==0:continue
		var body:Sprite2D=host.play.units[i]
		p=body.position+Vector2(0,17*body.scale.y)
		var top:=p-Vector2(0,44+5*star)
		stamp("crown_%d"%star,top,Vector2(9*star,9))
		stamp("glow_gold",p-Vector2(0,6),Vector2(24+star*8,10+star*2),Color(1,1,1,0.52))
		var charge:=s[n+2]
		box(top.x-14,top.y+6,28,4,INK)
		box(top.x-14,top.y+6,28*charge/100,3,GOLD.lerp(PAPER,0.5+0.5*cos(s[0]*0.4)) if charge>=100 else BRASS)
		label(top.x+16,top.y+10,"%d%%"%int(charge),8,GOLD)
		if s[n+5]!=0:
			stamp("glow_gold",p-Vector2(0,50),Vector2(30,110),Color(1,1,1,minf(1,absf(s[n+5])/16)))
			label(p.x-24,top.y-10,"满星过载" if s[n+5]<0 else "升星 "+"★".repeat(star),12,GOLD)
		if s[n+3]>0:
			var kind:=int(s[n+1])
			var target:=Vector2(s[n+4],484)
			facet(p,25,9,6 if kind==3 else 4,GOLD,0.21)
			label(p.x-30,top.y-9,SKILLS[kind]+" 100%",10,GOLD)
			match kind:
				0:draw_line(p-Vector2(0,22),Vector2(786,478),GOLD,1)
				1:facet(p-Vector2(0,21),21,26,4,MINT,0.16)
				2:facet(target,28,13,4,GOLD,0.22)
				3:
					facet(p,34,13,6,ICE,0.28)
					var rune:=PackedVector2Array()
					for k in [0,2,4,0,1,3,5,1]:
						var a:float=k*TAU/6-PI/2
						rune.append(p+Vector2(27*cos(a),12*sin(a)))
					draw_polyline(rune,ICE,1.3,true)
				4:draw_arc(p,30,PI,TAU,8,GOLD,2)
				5:facet(p.lerp(target,1-s[n+3]/21)-Vector2(0,35*sin(PI*s[n+3]/21)),5,8,4,MINT,0.7)
	var tail:=detail+7*count
	for i in int(s[tail+3]):
		var n:=tail+4+i*8
		draw_zone(int(s[n]),int(s[n+1]),s[n+2],s[n+3],s[n+4],1-s[n+5]/s[n+6])

func draw_zone(kind:int,star:int,origin:float,x:float,r:float,t:float)->void:
	var p:=Vector2(x,490)
	var left:=maxf(170,x-r)
	var right:=minf(790,x+r)
	match kind:
		0:
			for i in (3 if star==3 else 1):
				var y:=479.0+8*i
				line(175,y,787,y-4,Color(MINT,0.3),9+2*star)
				line(175,y,787,y-4,MINT,2+star)
				line(175,y,787,y-4,PAPER,1.7)
		1:
			var path:=jaunt_path(star,origin,x,r)
			draw_polyline(path,Color(MINT,0.72),5,true)
			draw_polyline(path,GOLD,1.4,true)
			var progress:=t*(path.size()-1)
			var segment:=mini(int(progress),path.size()-2)
			var pos:=path[segment].lerp(path[segment+1],fmod(progress,1))
			for k in 3:stamp("slash_emerald",pos-Vector2(9*k,-3*k),Vector2(36,25),Color(1,1,1,1-k*0.28))

		2:
			for i in star:
				var size:=r*(0.28+0.7*t)*(1.0-0.2*i)
				facet(p,size,size*0.23,4,GOLD,0.12)
			for i in 6:
				var v:=Vector2.from_angle(TAU*i/6)*r*t
				draw_polyline(PackedVector2Array([p,p+Vector2(v.x*0.43,v.y*0.08-5),p+Vector2(v.x,v.y*0.2)]),GOLD,2)
		3,5:
			var c:=ICE if kind==3 else MINT
			for i in 9:
				var q:=Vector2(lerpf(left,right,(i+0.5)/9),493+sin(i*2.0)*4)
				facet(q,(right-left)/10,8,4,c,0.28)
				if kind==3:
					var shatter:=clampf((t-0.92)/0.08,0,1) if star==3 else 0.0
					facet(q-Vector2(sin(i)*shatter*14,9+shatter*18),5,11+i%3*3,4,c,0.36)
					if shatter>0:draw_line(q,q-Vector2(cos(i)*12,14)*shatter,PAPER,1.5)
				else:draw_arc(q-Vector2(0,25*fmod(t*4+i*0.37,1)),2+i%3,0,TAU,8,c,1)
		4:
			var dome:=PackedVector2Array([p])
			for i in 11:
				var a:=PI+i*PI/10
				dome.append(p+Vector2(cos(a)*r,sin(a)*r*0.48))
			draw_colored_polygon(dome,Color(GOLD,0.14))
			draw_polyline(dome,GOLD,1.8,true)
			for i in range(2,11,2):draw_line(dome[i],p,Color(BRASS,0.52),1)
			stamp("glow_emerald",p-Vector2(0,13),Vector2(r*1.65,12))
