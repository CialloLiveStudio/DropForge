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
	sprite("playfield_base",Vector2(260,360),Vector2(496,696),self)
	sprite("cabinet_frame_glass",Vector2(260,360),Vector2(496,696),self)
	sprite("trench_bridge_bg",Vector2(902,360),Vector2(732,512),self)
	sprite("fortress_wall",Vector2(522,360),Vector2(28,696),self)
	sprite("drop_pod",point(host.table.pod),Vector2(54,58),self)
	sprite("magnet_disc",point(host.table.saucer),Vector2(34,38),self)
	sprite("lock",point(host.table.lock),Vector2(34,32),self)
	for item in [[host.table.pod,"DROP POD"],[host.table.saucer,"MAGNET"],[host.table.lock,"LOCK"]]:
		var at:=point(item[0])
		caption(self,at.x-21,at.y-22,item[1],10,BRASS)
	add_child(bay_art)

func install(mods:PackedInt32Array)->void:
	if mods==last_install:return
	last_install=mods.duplicate()
	for child in bay_art.get_children():
		bay_art.remove_child(child)
		child.queue_free()
	for i in 4:
		var at:=point([Vector2(190,248),Vector2(83,211),Vector2(286,292),Vector2(188,363)][i])
		var hero:=int(host.table.classes[mods[i]])
		var badge:=Sprite2D.new()
		badge.texture=host.play.registry.textures[8+hero]
		badge.position=at
		badge.scale=Vector2.ONE*29.0/badge.texture.get_height()
		badge.modulate=Color(CLASS_COLORS[hero],0.67)
		bay_art.add_child(badge)
		caption(bay_art,at.x+18,at.y+5,CLASSES[hero],14,CLASS_COLORS[hero])
	sprite("module_%02d"%mods[1],point(host.table.ramp),Vector2(34,28),bay_art)
	for side in 2:
		var key:="sling_%d_%d"%[side,mods[3]-9]
		var dim:=tex(key).get_size()
		var tri:PackedVector2Array=host.table.slings[side]
		var a:=point(tri[0])
		var b:=point(tri[2])
		sprite(key,Vector2(minf(a.x,b.x),a.y)-Vector2(3,3)+dim/2,dim,bay_art)
