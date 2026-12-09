extends "res://scripts/forge_art.gd"

const Cabinet=preload("res://scripts/static_cabinet.gd")
const Dynamic=preload("res://scripts/dynamic_play.gd")
const Hud=preload("res://scripts/hud.gd")
const Audio=preload("res://scripts/forge_audio.gd")
var bridge:=DropForgeBridge.new()
var cabinet:=Cabinet.new()
var play:=Dynamic.new()
var hud:=Hud.new()
var combat_fx:=preload("res://scripts/ultimate_fx.gd").new()
var audio:=Audio.new()
var cyber:=PackedInt32Array()
var field:=PackedFloat32Array()
var rewards:=PackedInt32Array()
var impact:=ColorRect.new()
var glitch:=ShaderMaterial.new()
var glitch_left:=0.0
var flash_frames:=0
var impact_cooldown:=0.0
var table:Dictionary
var data:=PackedFloat32Array()
var round_state := RoundView.new()
var bridge_time := 0.0
var last_frame := 0
var lane_points:=PackedVector2Array()
var target_points:=PackedVector2Array()
var last_pop:=-99
var nest_note:=0
var shake_left:=0.0
var manual:=false
var seed_value:=19
var space_pressed:=false
var dragging:=false
var drag_start:=0.0
var drag_power:=0.0

func _ready()->void:
	host=self
	var geometry:=bridge.table_geometry()
	var cursor:=0
	for key in ["pod","saucer","lock","spinner","hinge","post","ramp"]:
		table[key]=Vector2(geometry[cursor],geometry[cursor+1])
		cursor+=2
	for key in ["pops","lanes","drops","chevrons","left_sling","right_sling"]:
		var points:=PackedVector2Array()
		for i in (5 if key=="chevrons" else 3):
			points.append(Vector2(geometry[cursor],geometry[cursor+1]))
			cursor+=2
		table[key]=points
	table.slings=[table.left_sling,table.right_sling]
	table.ball_radius=geometry[cursor]
	table.pod_mouth=geometry[cursor+1]
	table.arm=Vector2(geometry[cursor+2],geometry[cursor+3])
	cursor+=4
	for key in ["swivel","crystal_left","crystal_right"]:
		table[key]=Vector2(geometry[cursor],geometry[cursor+1])
		cursor+=2
	table.classes=geometry.slice(cursor)
	for lane in table.lanes: lane_points.append(point(lane))
	for d in table.drops: target_points.append(point(d))
	cabinet.name="StaticCabinetLayer"
	play.name="DynamicPlayLayer"
	for layer in [cabinet,play,combat_fx,hud]:
		layer.host=self
		$CabinetMount.add_child(layer)
	combat_fx.z_index=4
	hud.z_index=8
	glitch.shader=preload("res://shaders/glitch_chroma.gdshader")
	impact.material=glitch
	impact.size=Vector2(720,1040)
	impact.z_index=7
	impact.mouse_filter=Control.MOUSE_FILTER_IGNORE
	impact.hide()
	$CabinetMount.add_child(impact)
	add_child(audio)
	if OS.has_feature("web") and OS.get_cmdline_user_args().has("--showcase"):
		manual=true
		load("res://scripts/showcase.gd").replay.call_deferred(self)
	restart()

func restart()->void:
	if not manual: seed_value=randi()
	bridge.new_game(seed_value)
	bridge_time=0.0
	last_frame=0
	shake_left=0.0
	$CabinetMount.position=Vector2.ZERO
	play.reset()
	glitch_left=0
	impact_cooldown=0
	impact.hide()
	dragging=false
	space_pressed=false
	refresh(true)

func refresh(rebuild:bool=false)->void:
	data=bridge.snapshot()
	cyber=bridge.cyber_state()
	field=bridge.cyber_field()
	round_state.unpack(bridge.round_snapshot())
	var frame := int(data[0])
	if rebuild:
		last_frame = frame
	bridge_time += maxf(0, frame-last_frame) * round_state.speed / 60.0
	last_frame = frame
	cabinet.atmosphere.color=Color("#0A1222",0.10 if round_state.resolving else 0.31)
	cabinet.wet.set_shader_parameter("bridge_time",bridge_time)
	if not round_state.resolving:
		glitch_left=0
		impact.hide()
		shake_left=0
		$CabinetMount.position=Vector2.ZERO
	if int(data[1])==1:
		rewards=bridge.cyber_rewards()
	play.update_effects()
	play.queue_redraw()
	hud.queue_redraw()
	combat_fx.sync()

func ball_core(i:int)->int:
	return cyber[16+cyber[13]+8*i]

func trigger_impact()->void:
	if not round_state.resolving or impact_cooldown>0:return
	impact_cooldown=0.8
	glitch_left=0.08
	flash_frames=2
	glitch.set_shader_parameter("flash",true)
	glitch.set_shader_parameter("strength",1.0)
	impact.show()

func advance_fx(delta:float)->void:
	play.trail.advance(delta)
	impact_cooldown=maxf(0,impact_cooldown-delta)
	if glitch_left>0:
		glitch_left=maxf(0,glitch_left-delta)
		flash_frames=maxi(0,flash_frames-1)
		glitch.set_shader_parameter("flash",flash_frames>0)
		glitch.set_shader_parameter("strength",glitch_left/0.08)
		impact.visible=glitch_left>0

const SOUNDS := ["Plunge","Clack","Pop","Ramp","Orbit","Barrage","Multi","Drain","Skill","Sling","Charge","Pulse","Drop","BoostEjector","Spinner","Kickback","Alarm","Shock","MeteorImpact","Chevron","Surge","BallReady","Defuse","IceGlitch","IceGlitch","Cannon","Overclock","UltImpact","Revive"]

func tick(delta:float,left:bool,right:bool,plunge:bool,nudge:bool,pull:float)->void:
	advance_fx(delta)
	var previous_beat := round_state.beat
	var was_resolving := round_state.resolving
	var cues:=bridge.step(delta,left,right,plunge,nudge,pull)
	if cues==0:return
	space_pressed=false
	refresh()
	if not was_resolving and round_state.resolving:
		audio.play_cue("Resolution")
	if previous_beat<24 and round_state.beat>=24:
		for i in round_state.enemies:
			if round_state.enemy(i,RoundView.Enemy.STUN)>0:
				audio.play_cue("Quickhack")
				break
	if round_state.resolving and (cues & (2<<27) or round_state.raw[-1]>0):
		trigger_impact()
		shake_left=0.15
	var t:=0.15-shake_left
	$CabinetMount.position=Vector2(cos(t*154),sin(t*122))*4.0*pow(shake_left/0.15,2)
	shake_left=maxf(0,shake_left-delta)
	for i in SOUNDS.size():
		if not cues & (2<<i):continue
		var pitch:=1.0
		if i==2:
			nest_note=mini(9,nest_note+1) if int(data[0])-last_pop<=24 else 0
			last_pop=int(data[0])
			pitch=audio.combo_pitch(nest_note)
		if i in [22,23]:play.breach(i-22)
		audio.play_cue(SOUNDS[i],pitch)

func _process(delta:float)->void:
	if manual:return
	if int(data[1])!=0:
		advance_fx(delta)
		return
	var left:=Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT)
	var right:=Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT)
	var plunger:=space_pressed or Input.is_key_pressed(KEY_SPACE) or dragging
	tick(delta,left,right,plunger,Input.is_key_pressed(KEY_W),drag_power if dragging else -1.0)

func has_waiting_ball()->bool:
	for i in int(data[11]):
		if int(data[24+9*i])==0:return true
	return false

func choose(i:int)->void:
	if bridge.choose(i):
		refresh(true)
		audio.play_cue("BallReady")

func _input(event:InputEvent)->void:
	if manual or data.is_empty():return
	if event is InputEventKey and event.pressed and not event.echo:
		if int(data[1])==0:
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
		elif Rect2(666,75,48,585).has_point(pos) and has_waiting_ball():
			dragging=true
			drag_start=pos.y
			drag_power=0
	if event is InputEventMouseMotion and dragging: drag_power=clampf((get_local_mouse_position().y-drag_start)/48.0,0,1)
