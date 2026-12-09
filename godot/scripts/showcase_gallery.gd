extends "res://scripts/forge_art.gd"

var inset:Texture2D

func present(image:Image,lower:bool)->void:
	inset=ImageTexture.create_from_image(image)
	position=Vector2(32,672 if lower else 162)
	z_index=12
	queue_redraw()

func _draw()->void:
	if not inset:return
	var size:=inset.get_size()
	draw_rect(Rect2(-1,-24,size.x+2,size.y+25),INK)
	draw_rect(Rect2(-1,-24,size.x+2,size.y+25),GOLD,false,1)
	label(7,-7,"DASH AIM   /   12% TIME",12,GOLD)
	draw_texture(inset,Vector2.ZERO)
