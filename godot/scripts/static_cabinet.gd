extends "res://scripts/forge_art.gd"

func _ready()->void:
	var light:=ColorRect.new()
	var bounds:PackedFloat32Array=host.table.layout
	light.position.y=bounds[2]
	light.size=Vector2(bounds[0],bounds[3]-bounds[2])
	light.mouse_filter=Control.MOUSE_FILTER_IGNORE
	var mat:=ShaderMaterial.new()
	mat.shader=preload("res://shaders/table_light.gdshader")
	light.material=mat
	light.show_behind_parent=true
	add_child(light)

func _draw()->void:
	var t:Dictionary=host.table
	var rails:PackedFloat32Array=t.rails
	for i in range(0,rails.size(),4):
		var a:=vec(rails,i)
		var b:=vec(rails,i+2)
		draw_line(a,b,Color("#29303A"),6,true)
		draw_line(a,b,Color(GOLD,0.78),1.4,true)
	# The two apron rails terminate in round caps at the Rust drain limits.
	for index in [14*4+2,15*4]:
		var end:=vec(rails,index)
		draw_circle(end,2.7,Color("#29303A"),true,-1,true)
		draw_circle(end,1.0,GOLD,true,-1,true)
	for side in [t.left_sling,t.right_sling]:
		var uv:=PackedVector2Array([Vector2(.50,.04),Vector2(.05,.93),Vector2(.95,.93)])
		draw_polygon(side,PackedColorArray([Color(.72,.78,.86)]),uv,tex("prop_slingshot"))
		var loop:=PackedVector2Array(side)
		loop.append(side[0])
		draw_polyline(loop,MINT,2,true)

	for pos:Vector2 in t.lanes:
		draw_arc(pos,12,PI,TAU,18,EDGE,1.5,true)
	for pos:Vector2 in t.chevrons:
		draw_polyline(PackedVector2Array([pos+Vector2(-7,4),pos+Vector2(0,-3),pos+Vector2(7,4)]),Color(STEEL,.35),1.2,true)
	for p:Vector2 in t.pops:
		draw_circle(p,26,Color("#162533"),true,-1,true)
		draw_arc(p,26,-1,4.7,48,TINTS[2],1.4,true)
		stamp("prop_bumper_idle",p,Vector2(47,47))
	draw_arc(t.pod,t.mouth,-PI*.9,PI*.8,50,MINT,2,true)
	stamp("prop_drop_pod",t.pod,Vector2(58,58))
	stamp("prop_swivel_cannon",t.swivel,Vector2(66,52))
	draw_line(t.ramp,t.swivel,Color(TINTS[3],.35),9,true)
	for key in ["lock","saucer","orbit"]:
		draw_arc(t[key],13,0,TAU,32,EDGE,2,true)
	draw_line(t.hinge,t.hinge+Vector2(-cos(t.arm.x),sin(t.arm.x))*36,STEEL,4,true)
	for y in range(160,951,18):
		draw_line(Vector2(701,y),Vector2(694 if y%36==16 else 697,y),EDGE,1)
	label(36,653,"CONTROL ZONE",11,STEEL)
	draw_line(Vector2(135,649),Vector2(208,649),EDGE)
	label(57,802,"INLANE",11,STEEL)
	label(544,802,"INLANE",11,STEEL)
	draw_line(Vector2(236,950),Vector2(287,950),EDGE)
	draw_line(Vector2(358,950),Vector2(405,950),EDGE)
	label(297,966,"DRAIN",13,STEEL)
