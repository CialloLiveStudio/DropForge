extends "res://scripts/forge_art.gd"

const Cabinet=preload("res://scripts/static_cabinet.gd")
const Dynamic=preload("res://scripts/dynamic_play.gd")
const Hud=preload("res://scripts/hud.gd")
const Audio=preload("res://scripts/forge_audio.gd")
var bridge:=DropForgeBridge.new()
var cabinet:=Cabinet.new()
var play:=Dynamic.new()
var hud:=Hud.new()
var audio:=Audio.new()
var table:Dictionary
var data:=PackedFloat32Array()
var installed:=PackedInt32Array()
var offers:=PackedInt32Array()
var lane_points:=PackedVector2Array()
var target_points:=PackedVector2Array()
var rail:=PackedVector2Array()
var slow_time:=0.0
var manual:=false
var seed_value:=19
var space_pressed:=false
var dragging:=false
var drag_start:=0.0
var drag_power:=0.0

var launch_arcs:Array[PackedVector2Array]=[]

func rail_curve(route:Array)->PackedVector2Array:
	var curve:=Curve2D.new()
	var nodes:=PackedVector2Array()
	for v in route: nodes.append(Vector2(v.x,v.y))
	for i in nodes.size():
		var tangent:=(nodes[mini(i+1,5)]-nodes[maxi(0,i-1)])/6.0
		curve.add_point(nodes[i],-tangent,tangent)
	var pixels:=PackedVector2Array()
	for p in curve.get_baked_points():pixels.append(point({"x":p.x,"y":p.y}))
	return pixels

func _ready()->void:
	table=JSON.parse_string(bridge.get_table_json())
	rail=rail_curve(table.wire)
	for route in table.launch: launch_arcs.append(rail_curve(route))
	for lane in table.lanes: lane_points.append(point(lane))
	for d in table.drops: target_points.append(point(d))
	cabinet.name="StaticCabinetLayer"
	play.name="DynamicPlayLayer"
	for layer in [cabinet,play,hud]:
		layer.host=self
		add_child(layer)
	add_child(audio)
	if OS.has_feature("web") and OS.get_cmdline_user_args().has("--showcase"):
		manual=true
		load("res://scripts/showcase.gd").replay.call_deferred(self)
	restart()

func restart()->void:
	if not manual: seed_value=randi()
	bridge.new_game(seed_value)
	slow_time=0.0
	play.tails.clear()
	play.life.fill(0)
	dragging=false
	space_pressed=false
	refresh(true)

func refresh(rebuild:bool=false)->void:
	data=bridge.snapshot()
	if rebuild:
		var j:=17+int(data[11])*9+12
		installed.clear()
		for i in 4: installed.append(int(data[j+i*6]))
		cabinet.queue_redraw()
	if int(data[1])==1: offers=bridge.options()
	play.update_effects()
	play.queue_redraw()
	hud.queue_redraw()

func _process(delta:float)->void:
	if manual or int(data[1])!=0:return
	var left:=Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT)
	var right:=Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT)
	var plunger:=space_pressed or Input.is_key_pressed(KEY_SPACE) or dragging
	var dt:=delta*0.2 if slow_time>0 else delta
	slow_time=maxf(0,slow_time-delta)
	var cues:=bridge.step(dt,left,right,plunger,Input.is_key_pressed(KEY_W),drag_power if dragging else -1.0)
	if cues==0:return
	space_pressed=false
	const SOUNDS:=["Plunge","Clack","Pop","Ramp","Orbit","Barrage","Multi","Drain","Skill","Sling","Charge","Pulse","Drop","Meteor","Spinner","Kickback","Alarm","Shock","MeteorImpact"]
	if cues&(2<<17):slow_time=0.25
	for i in SOUNDS.size():
		if cues&(2<<i):audio.play_cue(SOUNDS[i])
	refresh()

func has_waiting_ball()->bool:
	for i in int(data[11]):
		if int(data[24+9*i])==0:return true
	return false

func choose(i:int)->void:
	if bridge.choose(i):refresh(true)

func _input(event:InputEvent)->void:
	if manual or data.is_empty():return
	if event is InputEventKey and event.pressed and not event.echo:
		if int(data[1])==0:
			if event.keycode==KEY_S: bridge.request_manual_drop()
			if event.keycode==KEY_SPACE: space_pressed=true
		if int(data[1])==1 and event.keycode in [KEY_1,KEY_2,KEY_3]: choose(event.keycode-KEY_1)
		if int(data[1])>=2 and event.keycode==KEY_ENTER: restart()
	if event is InputEventMouseButton and event.button_index==MOUSE_BUTTON_LEFT:
		var pos:=get_local_mouse_position()
		if not event.pressed:
			if dragging: bridge.set_pull(drag_power)
			dragging=false
		elif int(data[1])==1:
			for i in 3:
				if card_rect(i).has_point(pos):choose(i)
		elif int(data[1])>=2:restart()
		elif Rect2(678,160,26,216).has_point(pos) and has_waiting_ball():
			dragging=true
			drag_start=pos.y
			drag_power=0
	if event is InputEventMouseMotion and dragging: drag_power=clampf((get_local_mouse_position().y-drag_start)/48.0,0,1)
