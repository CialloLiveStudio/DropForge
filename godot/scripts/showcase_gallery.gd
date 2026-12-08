extends "res://scripts/forge_art.gd"

var caption:=Label.new()
var enlargement:=Sprite2D.new()
func _ready()->void:
	enlargement.centered=false
	add_child(enlargement)
	caption.add_theme_font_override("font",FONT)
	caption.add_theme_font_size_override("font_size",14)
	caption.add_theme_color_override("font_color",GOLD)
	add_child(caption)
	reset()

func reset()->void:
	enlargement.hide()
	caption.hide()

func present(index:int)->void:
	if index!=1:return
	await RenderingServer.frame_post_draw
	var image:=get_viewport().get_texture().get_image()
	# Enlarge a crop of the live framebuffer, including the real strike poses.
	var crop:=image.get_region(Rect2i(178,793,436,186))
	enlargement.texture=ImageTexture.create_from_image(crop)
	enlargement.position=Vector2(0,692)
	enlargement.scale=Vector2(720,308)/Vector2(crop.get_size())
	enlargement.show()


func shatter_detail(x:float)->void:
	await RenderingServer.frame_post_draw
	var image:=get_viewport().get_texture().get_image()
	var crop:=image.get_region(Rect2i(clampi(roundi(x)-75,0,570),816,150,148))
	enlargement.texture=ImageTexture.create_from_image(crop)
	enlargement.position=Vector2(76,355)
	enlargement.scale=Vector2.ONE*1.25
	enlargement.show()
	caption.text="IMPACT  /  +14 FRAMES"
	caption.position=enlargement.position+Vector2(0,-20)
	caption.show()
