extends Node2D

# Stable slots in the Rust packed snapshot.
const MANUAL_DROP_READY := -7
const MAGNETIC_MODE := 11
const TACTICAL_METEOR := 2
const FONT = preload("res://assets/DropForgeSansSC.ttf")
const PAPER := Color("#F5F2E8")
const MINT := Color("#00F0FF")
const INK := Color("#0B0E1D")
const PANEL := Color("#0F2A2F")
const STEEL := Color("#829187")
const ORANGE := Color("#FF8A2B")
const GOLD := Color("#FCEE0A")
const TIERS := [PAPER,Color("#62bcff"),Color("#d99aff"),GOLD]
var host
const ART := "res://assets/art_v30/"
const CORES := ["prop_core_sandevistan","prop_core_nanosplit","prop_core_blackwall","prop_core_gorilla"]
const ICE := ["prop_ice_bomb","prop_ice_lock","prop_em_well"]
const RED := Color("#FF0055")
const BRASS := Color("#D9B36C")
const SPOTLIGHT := -11
const CHEVRON_HITS := -10
const SURGES := -9
const SURGE_TIME := -8
static var textures:Dictionary[String,Texture2D]={}


func tex(key:String)->Texture2D:
	if not textures.has(key):
		textures[key]=load(("res://assets/art_v21/" if key in ["prop_ball_chrome","prop_siege_crystal"] else ART)+key+".png")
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
	return Vector2(670+(v.x-370)*(1.14 if v.x>370 else 1.8),74+(v.y-48)*1.25)
const AMMO_COLORS := [PAPER,GOLD,ORANGE]
const AMMO_NAMES := ["铁","金","焰"]
func cabinet_offset(s:PackedFloat32Array)->int:
	return 53+9*int(s[11])+9*int(s[12])+4*int(s[13])+3*int(s[14])
func card_rect(i:int)->Rect2:
	return Rect2(24+i*228,758,216,150)

func jaunt_path(star:int,origin:float,x:float,radius:float)->PackedVector2Array:
	var path:=PackedVector2Array([Vector2(origin,946)])
	for cut in 2+star:
		path.append(Vector2(minf(696,x+radius) if cut%2==0 else maxf(24,x-radius),925+cut*4))
	path.append(path[0])
	return path


const CLASSES := ["神射","狂战","重锤","冰霜","圣骑","炼金"]
const CLASS_COLORS := [Color("#81ded6"),Color("#ff9473"),GOLD,Color("#8dcfff"),Color("#f8e3a9"),Color("#bbb3ef")]
const SHORT_NAMES := ["弹跳核心","孢子核心","熔炉","斜坡道","迫击炮","冰霜环","三连立靶","圣盾靶","棱镜靶","三角弹板","地雷弹板","电磁翼"]

func forge_offset(s:PackedFloat32Array)->int:
	var status:int=host.play.unit_details(s)+12*int(s[12])
	return status+6+8*int(s[status+3])
