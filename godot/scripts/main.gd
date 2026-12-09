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
var heartbeat_left:=0.0
var table:Dictionary
var data:=PackedFloat32Array()
var installed:=PackedInt32Array()
var offers:=PackedInt32Array()
var lane_points:=PackedVector2Array()
var target_points:=PackedVector2Array()
var last_pop:=-99
var nest_note:=0
var last_big_ult:=-1
var stop_left:=0.0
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
	last_big_ult=-1
	stop_left=0.0
	shake_left=0.0
	$CabinetMount.position=Vector2.ZERO
	play.trail.reset()
	play.breach_frame.fill(-100)
	play.last_whoosh=-60
	glitch_left=0
	impact_cooldown=0
	impact.hide()
	play.tails.clear()
	play.death_frames.clear()
	dragging=false
	space_pressed=false
	refresh(true)

func refresh(rebuild:bool=false)->void:
	data=bridge.snapshot()
	cyber=bridge.cyber_state()
	field=bridge.cyber_field()
	if rebuild:
		var j:=17+int(data[11])*9+12
		installed.clear()
		for i in 4: installed.append(int(data[j+i*6]))
		cabinet.install(installed)
	if int(data[1])==1:
		offers=bridge.options()
		rewards=bridge.cyber_rewards()
	play.update_effects()
	play.queue_redraw()
	hud.queue_redraw()
	combat_fx.sync()

func ball_core(i:int)->int:
	return cyber[16+cyber[13]+8*i]

func trigger_impact()->void:
	if impact_cooldown>0:return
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

func cyber_cues(cues:int)->void:
	for i in 6:
		if cues & (2<<(22+i)):
			if i!=2:trigger_impact()
			audio.play_cue(["Defuse","IceGlitch","IceGlitch","Barrage","Shock","Pulse"][i])
			if i<2:play.breach(i)

func _process(delta:float)->void:
	if manual:return
	advance_fx(delta)
	heartbeat_left=maxf(0,heartbeat_left-delta)
	if int(data[1])==0 and cyber[7] and heartbeat_left<=0:
		audio.play_cue("Heartbeat")
		heartbeat_left=0.54 if cyber[8] else 0.72
	shake_left=maxf(0,shake_left-delta)
	var t:=0.15-shake_left
	$CabinetMount.position=Vector2(cos(t*154),sin(t*122)) * 3.4 * pow(shake_left/0.15,2)
	if stop_left>0:
		stop_left=maxf(0,stop_left-delta)
		return
	if int(data[1])!=0:return
	var left:=Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT)
	var right:=Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT)
	var plunger:=space_pressed or Input.is_key_pressed(KEY_SPACE) or dragging
	var cues:=bridge.step(delta,left,right,plunger,Input.is_key_pressed(KEY_W),drag_power if dragging else -1.0)
	if cues==0:return
	space_pressed=false
	cyber_cues(cues)
	const SOUNDS:=["Plunge","Clack","Pop","Ramp","Orbit","Barrage","Multi","Drain","Skill","Sling","Charge","Pulse","Drop","Meteor","Spinner","Kickback","Alarm","Shock","MeteorImpact","Chevron","Surge","BallReady"]
	if cues&((2<<5)|(2<<13)|(2<<17)|(2<<18)|(2<<20)):
		stop_left=0.035
		shake_left=0.15
	for i in SOUNDS.size():
		if cues&(2<<i):
			var pitch:=1.0
			if i==2:
				nest_note=mini(9,nest_note+1) if int(data[0])-last_pop<=24 else 0
				last_pop=int(data[0])
				pitch=audio.combo_pitch(nest_note)
			elif i in [3,4,10,11,12,19]:pitch=audio.combo_pitch(int(data[15]))
			audio.play_cue(SOUNDS[i],pitch)
	refresh()
	var fx:=forge_offset(data)+5+6*int(data[12])
	for i in int(data[fx]):
		var cast_frame:=int(data[0]-data[fx+5+i*5])
		if int(data[fx+1+i*5])==4 and cast_frame>last_big_ult:
			last_big_ult=cast_frame
			stop_left=0.030
			shake_left=0.15
			audio.play_cue("Barrage")

func has_waiting_ball()->bool:
	for i in int(data[11]):
		if int(data[24+9*i])==0:return true
	return false

func choose(i:int)->void:
	if bridge.choose(i):
		refresh(true)
		var status:=play.unit_details(data)+12*int(data[12])
		if data[status+2]>0 and data[status+1]==0:audio.play_cue("BallReady")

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
		elif Rect2(666,75,48,585).has_point(pos) and has_waiting_ball():
			dragging=true
			drag_start=pos.y
			drag_power=0
	if event is InputEventMouseMotion and dragging: drag_power=clampf((get_local_mouse_position().y-drag_start)/48.0,0,1)
