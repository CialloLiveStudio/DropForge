# Run with godot_console --headless --path godot --script ../scripts/smoke_controls.gd
extends SceneTree

const Schema=preload("res://scripts/round_view.gd")
const R=Schema.Round
var game

func _initialize()->void:
	run.call_deferred()

func press_key(code:Key,down:bool)->void:
	var event:=InputEventKey.new()
	event.keycode=code
	event.physical_keycode=code
	event.pressed=down
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func right_button(down:bool)->void:
	var event:=InputEventMouseButton.new()
	event.button_index=MOUSE_BUTTON_RIGHT
	event.pressed=down
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func tick()->void:
	game._process(1.0/60)

func check(ok:bool,message:String)->bool:
	if not ok:
		push_error(message)
		quit(1)
	return ok

func run()->void:
	game=preload("res://scenes/main.tscn").instantiate()
	root.add_child(game)
	game.set_process(false)
	game.audio.enabled=false
	press_key(KEY_SPACE,true)
	for i in 24:tick()
	if not check(game.state[R.POWER]>.45,"Space did not compress the plunger"):return
	press_key(KEY_SPACE,false)
	tick()
	if not check(game.balls[Schema.Ball.MODE]==1,"Space release did not launch"):return
	for mouse in [false,true]:
		game.bridge.new_game(0)
		game.refresh(true)
		var ready:=false
		for i in 12000:
			game.bridge.replay_step()
			var state:PackedFloat32Array=game.bridge.round_snapshot()
			if state[R.PHASE]==1:game.bridge.replay_choose()
			var ball:PackedFloat32Array=game.bridge.snapshot()
			if state[R.CHARGE]>=1 and state[R.AIM]==0 and ball[Schema.Ball.MODE]==2 and ball[Schema.Ball.X]<620:
				ready=true
				break
		if not check(ready,"Pilot failed to charge a dash"):return
		game.refresh(true)
		if mouse:right_button(true)
		else:press_key(KEY_SPACE,true)
		tick()
		if not check(game.state[R.AIM]>0,"Flight input did not enter aim"):return
		var initial:float=game.state[R.ANGLE]
		press_key(KEY_D,true)
		tick()
		press_key(KEY_D,false)
		if not check(angle_difference(initial,game.state[R.ANGLE])>0,"D failed to steer"):return
		press_key(KEY_A,true)
		tick()
		press_key(KEY_A,false)
		if not check(absf(angle_difference(initial,game.state[R.ANGLE]))<.01,"A failed to steer back"):return
		if mouse:right_button(false)
		else:press_key(KEY_SPACE,false)
		tick()
		if not check(game.state[R.AIM]==0 and game.state[R.DASH]>.30,"Release failed to start dash"):return
	print("Passed plunger, Space and right-click aim, A/D steering, and dash release")
	quit(0)
