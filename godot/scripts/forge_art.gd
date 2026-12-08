extends Node2D

# Stable slots in the Rust packed snapshot.
const MANUAL_DROP_READY := -7
const MAGNETIC_MODE := 11
const TACTICAL_METEOR := 2
const FONT = preload("res://assets/DropForgeSansSC.ttf")
const PAPER := Color("#e3eddf")
const MINT := Color("#76f5ca")
const INK := Color("#101d25")
const PANEL := Color("#192e37")
const STEEL := Color("#42606a")
const ORANGE := Color("#ff875b")
const GOLD := Color("#ffda79")
const TIERS := [PAPER,Color("#62bcff"),Color("#d99aff"),GOLD]
const NAMES := ["三连弹跳蘑菇","剧毒孢子菇","磁力蓄能熔炉","重甲斜坡道","爆破迫击炮","寒冰回旋环","三连炮火立靶","圣盾充能靶","裂变棱镜靶","经典三角弹板","工兵地雷弹板","电磁稳球翼"]
const MINIONS := ["前排步兵","毒液史莱姆","铁甲傀儡","重甲盾卫","迫击炮手","冰霜法师","远程弓手","圣盾守卫","双刃突袭者","疾风步兵","自爆工兵","磁翼盾卫"]
const TRAITS := ["狂战","铁壁","剧毒","爆破","神射","冰霜","圣光","连击","巨化","疾风"]
const AFFIX := [0,2,8,1,3,5,4,6,7,9,3,1]
const BAYS := ["CORE BAY","LEFT WING","TARGET BAY","SLINGSHOT BAY"]
const COLORS := [Color("#f68d63"),Color("#96d86a"),Color("#dfad71"),Color("#87c8dc"),Color("#fa9c61"),Color("#94d7ff"),Color("#f1c462"),Color("#ffe2a0"),Color("#d6a1fa"),Color("#76e4ba"),Color("#fc9d74"),Color("#88c4db")]
const GRADES := ["白铁","精钢","秘银","传奇"]
var host
func label(x:float,y:float,s:String,size:int=12,c:Color=PAPER)->void:
	draw_string(FONT,Vector2(x,y),s,HORIZONTAL_ALIGNMENT_LEFT,-1,size,c)
func box(x:float,y:float,w:float,h:float,c:Color)->void:
	draw_rect(Rect2(x,y,w,h),c)
func line(x:float,y:float,xx:float,yy:float,c:Color,w:float=1)->void:
	draw_line(Vector2(x,y),Vector2(xx,yy),c,w)
func point(v:Dictionary)->Vector2:
	return project_point(xy(v))
func project_point(v:Vector2)->Vector2:
	return Vector2(678+(v.x-370)*(0.65 if v.x>370 else 1.18),4+(v.y-48)*0.805)
const AMMO_COLORS := [PAPER,GOLD,ORANGE]
const AMMO_NAMES := ["铁","金","焰"]
func cabinet_offset(s:PackedFloat32Array)->int:
	return 53+9*int(s[11])+9*int(s[12])+4*int(s[13])+3*int(s[14])
func card_rect(i:int)->Rect2:
	return Rect2(227+i*172,207,162,130)

# Draw a collision capsule in table coordinates before applying the cabinet projection.
func capsule(a:Vector2,b:Vector2,r:float,color:Color)->void:
	var vertices:=PackedVector2Array()
	var heading:=(b-a).angle()
	for end in 2:
		var center:=b if end==0 else a
		for i in 17:
			var p:=center+Vector2.from_angle(heading+PI*(float(end)-0.5+float(i)/16.0))*r
			vertices.append(project_point(p))
	draw_colored_polygon(vertices,color)

func xy(v:Dictionary)->Vector2:
	return Vector2(v.x,v.y)
