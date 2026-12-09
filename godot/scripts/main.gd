extends "res://scripts/forge_art.gd"

var bridge:=DropForgeBridge.new()
var play:=preload("res://scripts/dynamic_play.gd").new()
var hud:=preload("res://scripts/hud.gd").new()
var fx:=preload("res://scripts/ultimate_fx.gd").new()
var audio:=preload("res://scripts/forge_audio.gd").new()
var state:=PackedFloat32Array()
var balls:=PackedFloat32Array()
var enemies:=PackedFloat32Array()
var events:=PackedFloat32Array()
var field:=PackedFloat32Array()
var cyber:=PackedInt32Array()
var rewards:=PackedInt32Array()
var table:Dictionary={}
var cabinet:=preload("res://scripts/static_cabinet.gd").new()
var manual:=false
var dragging:=false
var drag_start:=0.0
var pull:=0.0
var mouse_steer:=false
var tap_space:=false
var tap_aim:=false
var freeze:=0.0

func _ready()->void:
	host=self
	var g:=bridge.table_geometry()
	var cursor:=0
	for key in ["pod","saucer","lock","spinner","hinge","post","ramp"]:
		table[key]=vec(g,cursor)
		cursor+=2
	for key in ["pops","lanes","drops","chevrons","left_sling","right_sling"]:
		var points:=PackedVector2Array()
		for i in (5 if key=="chevrons" else 3):
			points.append(vec(g,cursor))
			cursor+=2
		table[key]=points
	table.radius=g[cursor]
	table.mouth=g[cursor+1]
	table.arm=vec(g,cursor+2)
	cursor+=4
	for key in ["swivel","crystal_left","crystal_right","barrier_l","barrier_r","orbit","feed","pivot_l","pivot_r","pivot_u"]:
		table[key]=vec(g,cursor)
		cursor+=2
	table.rails=bridge.rail_segments()
	table.layout=bridge.playfield_layout()
	for layer in [cabinet,play,fx,hud]:
		layer.host=self
		$CabinetMount.add_child(layer)
	add_child(audio)
	if OS.has_feature("web") and OS.get_cmdline_user_args().has("--showcase"):
		manual=true
		load("res://scripts/showcase.gd").replay.call_deferred(self)
	restart()

func restart()->void:
	bridge.new_game(19 if manual else randi())
	dragging=false
	tap_space=false
	tap_aim=false
	refresh(true)

func refresh(reset:=false)->void:
	var previous:=enemies
	state=bridge.round_snapshot()
	balls=bridge.snapshot()
	enemies=bridge.enemies()
	events=bridge.spatial_events()
	cyber=bridge.cyber_state()
	field=bridge.cyber_field()
	rewards=bridge.cyber_rewards() if int(state[R.PHASE])==1 else PackedInt32Array()
	if reset:
		fx.reset()
		if not events.is_empty():fx.last_event=int(events[events.size()-1])
		play.reset()
		freeze=0
	fx.sync(previous if not reset else PackedFloat32Array())
	play.sample()
	play.queue_redraw()
	hud.queue_redraw()

func _process(delta:float)->void:
	if manual:return
	fx.advance(delta)
	hud.queue_redraw()
	if int(state[R.PHASE])!=0:return
	var dt:=maxf(0,delta-freeze)
	freeze=maxf(0,freeze-delta)
	if dt==0:return
	var left:=Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT)
	var right:=Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT)
	var axis:=0.0
	if mouse_steer and state[R.AIM]>0 and not (left or right):
		var target:=get_local_mouse_position()-vec(balls,B.X)
		axis=clampf(angle_difference(state[R.ANGLE],target.angle())/0.042,-1,1)
	bridge.set_dash_input(tap_aim or Input.is_mouse_button_pressed(MOUSE_BUTTON_RIGHT),axis)
	var plunge:=tap_space or Input.is_key_pressed(KEY_SPACE) or dragging
	if bridge.step(dt,left,right,plunge,Input.is_key_pressed(KEY_W),pull if dragging else -1.0)!=0:
		tap_space=false
		tap_aim=false
		refresh()

func _input(event:InputEvent)->void:
	if manual or state.is_empty():return
	var phase:=int(state[R.PHASE])
	var slot:=-1
	if event is InputEventKey and event.pressed and not event.echo:
		if phase==0 and event.keycode==KEY_SPACE:
			tap_space=true
			mouse_steer=false
		if phase==1 and event.keycode in [KEY_1,KEY_2,KEY_3]:slot=event.keycode-KEY_1
		if phase>=2 and event.keycode==KEY_ENTER:restart()
	if event is InputEventMouseButton and event.button_index==MOUSE_BUTTON_RIGHT and event.pressed and phase==0:
		tap_aim=true
		mouse_steer=false
	if event is InputEventMouseMotion:
		mouse_steer=true
		if dragging:pull=clampf((get_local_mouse_position().y-drag_start)/64,0,1)
	if event is InputEventMouseButton and event.button_index==MOUSE_BUTTON_LEFT:
		var pos:=get_local_mouse_position()
		if not event.pressed:
			if dragging:bridge.set_pull(pull)
			dragging=false
		elif phase==1:
			for i in 3:
				if card_rect(i).has_point(pos):slot=i
		elif phase>=2:restart()
		elif pos.y>=table.layout[2] and pos.y<table.layout[3] and pos.x>=table.feed.x-32 and int(balls[B.MODE])==0:
			dragging=true
			drag_start=pos.y
			pull=0
	if slot>=0 and bridge.choose(slot):
		refresh(true)
		audio.play_cue("BallReady")
