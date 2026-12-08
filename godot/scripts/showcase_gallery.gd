extends "res://scripts/forge_art.gd"

const CAPTIONS := ["CLOUDBANK BRIDGE", "ENEMY BACKLINE  /  METEOR", "FRONTLINE  /  STEEL & GLASS", "ORBITAL SUPPORT  /  ULTIMATE"]
var exhibit:=0
var closeup:Node2D

func present(index:int)->void:
	if closeup:
		closeup.hide()
		closeup.queue_free()
		closeup=null
	exhibit=index
	if index==2:
		# Reuse the live poses and bring the camera down to the gate for this plate.
		closeup=Node2D.new()
		add_child(closeup)
		sprite("trench_bridge_bg",Vector2(360,846),Vector2(720,308),closeup)
		var snapshot:PackedFloat32Array=host.data
		var anim:=forge_offset(snapshot)+5
		for i:int in [1,3,5]:
			var original:ArticulatedUnitRig=host.play.units[i]
			var rig:=preload("res://scripts/articulated_rig.gd").new()
			closeup.add_child(rig)
			rig.position=Vector2(368 if i==1 else 510 if i==3 else 141,975)
			var state:=anim+i*6
			rig.pose(original.kind,original.height*1.65,i!=3,int(snapshot[state+2]),snapshot[state+3],snapshot[state+4],int(snapshot[state+5]),snapshot[0])
		var title:=Label.new()
		title.text=CAPTIONS[index]
		title.position=Vector2(20,703)
		title.add_theme_font_override("font",FONT)
		title.add_theme_font_size_override("font_size",17)
		closeup.add_child(title)
	queue_redraw()

func _draw()->void:
	label(20,720,CAPTIONS[exhibit],17,PAPER)
	line(20,729,85,729,GOLD,2)
