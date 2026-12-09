extends "res://scripts/forge_art.gd"

var wet := ShaderMaterial.new()
var atmosphere := ColorRect.new()

func _ready()->void:
	sprite("playfield_edgerunner_hd",Vector2(360,364),Vector2(640,584),self)
	var dim := ColorRect.new()
	dim.position = Vector2(40,72)
	dim.size = Vector2(640,584)
	dim.color = Color("#070A16", 0.34)
	dim.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(dim)
	# Map the painted deck into the projected roadway.
	var bridge:=tex("bridge_nightcity_hd")
	var source:=[0.,180.,238.,308.]
	var dest:=[692.,813.,856.,1000.]
	for i in 3:
		var strip:=Sprite2D.new()
		strip.texture=bridge
		strip.centered=false
		strip.region_enabled=true
		strip.region_rect=Rect2(0,source[i],720,source[i+1]-source[i])
		strip.position.y=dest[i]
		strip.scale.y=(dest[i+1]-dest[i])/strip.region_rect.size.y
		add_child(strip)
	atmosphere.position=Vector2(0,692)
	atmosphere.size=Vector2(720,308)
	atmosphere.mouse_filter=Control.MOUSE_FILTER_IGNORE
	add_child(atmosphere)
	var rain:=ColorRect.new()
	rain.position=Vector2(0,692)
	rain.size=Vector2(720,308)
	rain.mouse_filter=Control.MOUSE_FILTER_IGNORE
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
