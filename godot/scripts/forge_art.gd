extends Node2D

# Stable slots in the Rust packed snapshot.
const MANUAL_DROP_READY := -7
const MAGNETIC_MODE := 11
const TACTICAL_METEOR := 2
const FONT = preload("res://assets/DropForgeSansSC.ttf")
const PAPER := Color("#F5F2E8")
const MINT := Color("#3DF5C8")
const INK := Color("#071619")
const PANEL := Color("#0F2A2F")
const STEEL := Color("#829187")
const ORANGE := Color("#FF8A3D")
const GOLD := Color("#FFD875")
const TIERS := [PAPER,Color("#62bcff"),Color("#d99aff"),GOLD]
var host
const ART := "res://assets/art_deco/"
const RED := Color("#FF3B5C")
const BRASS := Color("#D9B36C")
const SPOTLIGHT := -11
const CHEVRON_HITS := -10
const SURGES := -9
const SURGE_TIME := -8
static var textures:Dictionary[String,Texture2D]={}


func tex(key:String)->Texture2D:
	if not textures.has(key):
		textures[key]=load(ART+key+".png")
	return textures[key]

func stamp(key:String,center:Vector2,dimensions:Vector2,tint:=Color.WHITE)->void:
	draw_texture_rect(tex(key),Rect2(center-dimensions/2,dimensions),false,tint)

func sprite(key:String,pos:Vector2,dimensions:Vector2,parent:Node)->Sprite2D:
	var obj:=Sprite2D.new()
	obj.texture=tex(key)
	obj.position=pos
	obj.scale=dimensions/obj.texture.get_size()
	parent.add_child(obj)
	return obj
func label(x:float,y:float,s:String,size:int=12,c:Color=PAPER)->void:
	draw_string(FONT,Vector2(x,y),s,HORIZONTAL_ALIGNMENT_LEFT,-1,size,c)
func box(x:float,y:float,w:float,h:float,c:Color)->void:
	draw_rect(Rect2(x,y,w,h),c)
func line(x:float,y:float,xx:float,yy:float,c:Color,w:float=1)->void:
	draw_line(Vector2(x,y),Vector2(xx,yy),c,w)
func point(v:Vector2)->Vector2:
	return project_point(v)
func project_point(v:Vector2)->Vector2:
	return Vector2(460+(v.x-370)*(1.08 if v.x>370 else 1.25),24+(v.y-48)*1.45)
const AMMO_COLORS := [PAPER,GOLD,ORANGE]
const AMMO_NAMES := ["铁","金","焰"]
func cabinet_offset(s:PackedFloat32Array)->int:
	return 53+9*int(s[11])+9*int(s[12])+4*int(s[13])+3*int(s[14])
func card_rect(i:int)->Rect2:
	return Rect2(580+i*213,240,198,132)

func jaunt_path(star:int,origin:float,x:float,radius:float)->PackedVector2Array:
	var path:=PackedVector2Array([Vector2(origin,524)])
	for cut in 2+star:
		path.append(Vector2(minf(1240,x+radius) if cut%2==0 else maxf(550,x-radius),503+cut*4))
	path.append(path[0])
	return path


const CLASSES := ["神射","狂战","重锤","冰霜","圣骑","炼金"]
const CLASS_COLORS := [Color("#81ded6"),Color("#ff9473"),GOLD,Color("#8dcfff"),Color("#f8e3a9"),Color("#bbb3ef")]
const SHORT_NAMES := ["弹跳核心","孢子核心","熔炉","斜坡道","迫击炮","冰霜环","三连立靶","圣盾靶","棱镜靶","三角弹板","地雷弹板","电磁翼"]

func forge_offset(s:PackedFloat32Array)->int:
	var status:int=host.play.unit_details(s)+12*int(s[12])
	return status+6+8*int(s[status+3])
