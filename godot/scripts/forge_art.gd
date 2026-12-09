extends Node2D

const Contract = preload("res://scripts/round_view.gd")
const B = Contract.Ball
const E = Contract.Enemy
const R = Contract.Round
const C = Contract.Cyber
const V = Contract.Event
const I = Contract.Ice
const Q = Contract.Cue
const FONT = preload("res://assets/DropForgeSansSC.ttf")
const PAPER := Color("#EEF2F5")
const MINT := Color("#35DADF")
const INK := Color("#080B16")
const STEEL := Color("#8A9AAA")
const GOLD := Color("#FCEE0A")
const RED := Color("#FF3663")
const EDGE := Color("#2B3B50")
const ART := "res://assets/art_v30/"
const CORES := ["prop_core_sandevistan","prop_core_nanosplit","prop_core_blackwall","prop_core_gorilla"]
const CORE_COLORS := [Color("#8DF046"), MINT, Color("#F44887"), Color("#FFAC38")]
const SKILLS := ["PALADIN","HACKER","DEMOLISHER","BERSERKER"]
const TINTS := [GOLD,MINT,Color("#FF9860"),Color("#ED6BC2")]
const DAEMONS := ["Arc Bumper","Dash Reset","Domino Crash","Barrier Overdrive","Monowire Relay","Shatter Split","Vuln Execution","Psycho Overload"]
var host
static var textures:Dictionary[String,Texture2D]={}

func tex(key:String)->Texture2D:
	if not textures.has(key):
		textures[key]=load(ART+key+".png")
	return textures[key]

func stamp(key:String,center:Vector2,dimensions:Vector2,tint:=Color.WHITE)->void:
	draw_texture_rect(tex(key),Rect2(center-dimensions/2,dimensions),false,tint)

func cell(key:String,rect:Rect2,frame:=0,tint:=Color.WHITE)->void:
	var sheet:=tex(key)
	var size:=sheet.get_height()
	draw_texture_rect_region(sheet,rect,Rect2(frame*size,0,size,size),tint)

func label(x:float,y:float,s:String,size:int=12,c:Color=PAPER)->void:
	draw_string(FONT,Vector2(x,y),s,HORIZONTAL_ALIGNMENT_LEFT,-1,size,c)

func box(x:float,y:float,w:float,h:float,c:Color)->void:
	draw_rect(Rect2(x,y,w,h),c)

func pips(p:Vector2,id:int,width:float,active:=false)->void:
	for j in 3:
		draw_rect(Rect2(p+Vector2(j*(width+3),0),Vector2(width,3)),TINTS[id] if active or j<host.cyber[C.PIPS+id] else EDGE)

func card_rect(i:int)->Rect2:
	return Rect2(28+i*224,680,216,78)

func vec(row:PackedFloat32Array,idx:int)->Vector2:
	return Vector2(row[idx],row[idx+1])
