extends "res://scripts/forge_art.gd"

var badges:Array[Sprite2D]=[]
var labels:Array[Label]=[]

func _ready()->void:
	sprite("playfield_edgerunner_hd",Vector2(360,364),Vector2(640,584),self)
	# Map the painted deck into the three FFI ground lanes at 935, 946 and 957.
	var bridge:=tex("bridge_nightcity_hd")
	var source:=[0.,172.,225.,308.]
	var dest:=[692.,925.,967.,1000.]
	for i in 3:
		var strip:=Sprite2D.new()
		strip.texture=bridge
		strip.centered=false
		strip.region_enabled=true
		strip.region_rect=Rect2(0,source[i],720,source[i+1]-source[i])
		strip.position.y=dest[i]
		strip.scale.y=(dest[i+1]-dest[i])/strip.region_rect.size.y
		add_child(strip)
	var rain:=ColorRect.new()
	rain.position=Vector2(0,692)
	rain.size=Vector2(720,308)
	rain.mouse_filter=Control.MOUSE_FILTER_IGNORE
	var wet:=ShaderMaterial.new()
	wet.shader=preload("res://shaders/cyber_rain.gdshader")
	rain.material=wet
	add_child(rain)
	sprite("cabinet_frame_cyber_hd",Vector2(360,520),Vector2(720,1040),self)
	# Use a narrow strip of painted brass along the simulation's collision rails.
	var rail_texture:=AtlasTexture.new()
	rail_texture.atlas=tex("prop_flipper_cyber")
	rail_texture.region=Rect2(104,29,52,12)
	rail_texture.filter_clip=true
	var endpoints:PackedVector2Array=host.bridge.rail_segments()
	for i in range(0,endpoints.size(),2):
		var rail:=Line2D.new()
		rail.texture=rail_texture
		rail.texture_mode=Line2D.LINE_TEXTURE_STRETCH
		rail.width=3.5
		rail.antialiased=true
		rail.points=PackedVector2Array([point(endpoints[i]),point(endpoints[i+1])])
		add_child(rail)
	for i in 4:
		var pos:=point([Vector2(190,248),Vector2(83,211),Vector2(286,292),Vector2(188,363)][i])
		var badge:=Sprite2D.new()
		badge.position=pos
		add_child(badge)
		badges.append(badge)
		var title:=Label.new()
		title.position=pos+Vector2(15,-9)
		title.add_theme_font_override("font",FONT)
		title.add_theme_font_size_override("font_size",13)
		title.mouse_filter=Control.MOUSE_FILTER_IGNORE
		add_child(title)
		labels.append(title)

func install(mods:PackedInt32Array)->void:
	for i in 4:
		var hero:=int(host.table.classes[mods[i]])
		badges[i].texture=host.play.registry.textures[8+hero]
		badges[i].scale=Vector2.ONE*34/badges[i].texture.get_height()
		labels[i].text=CLASSES[hero]
		labels[i].modulate=CLASS_COLORS[hero]
