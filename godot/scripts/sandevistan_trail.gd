extends Node2D

const COLORS := [Color("#39FF14"),Color("#00F0FF"),Color("#FCEE0A"),Color("#FF0055")]
const LIFE := 0.22
var ghosts:Array[Sprite2D]=[]
var remaining:=PackedFloat32Array()
var cursor:=0
var last_emit:=-2
var color_index:=0

func _ready()->void:
	var ink:=ShaderMaterial.new()
	ink.shader=preload("res://shaders/afterimage.gdshader")
	for i in 48:
		var ghost:=Sprite2D.new()
		ghost.material=ink
		ghost.hide()
		add_child(ghost)
		ghosts.append(ghost)
		remaining.append(0)

func reset()->void:
	last_emit=-2
	cursor=0
	color_index=0
	remaining.fill(0)
	for ghost in ghosts:ghost.hide()

func advance(delta:float)->void:
	for i in ghosts.size():
		if remaining[i]<=0:continue
		remaining[i]=maxf(0,remaining[i]-delta)
		ghosts[i].modulate.a=smoothstep(0,LIFE,remaining[i])*0.84
		if remaining[i]==0:ghosts[i].hide()

func sample(frame:int)->bool:
	if frame-last_emit<2:return false
	last_emit=frame
	color_index=(color_index+1)%4
	return true

func emit(tex:Texture2D,center:Vector2,zoom:Vector2,angle:=0.0)->void:
	var ghost:=ghosts[cursor]
	ghost.texture=tex
	ghost.position=center
	ghost.scale=zoom
	ghost.rotation=angle
	ghost.modulate=COLORS[color_index]
	remaining[cursor]=LIFE
	ghost.show()
	cursor=(cursor+1)%ghosts.size()
