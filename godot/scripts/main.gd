extends "res://scripts/forge_art.gd"

const Audio = preload("res://scripts/forge_audio.gd")
const LOGS := {"Pop":"碰撞塔派遣先锋","Ramp":"坡道接通  ·  盾骑士已着陆","Orbit":"环轨接通  ·  穿甲弓手抵达","Barrage":"全域炮击  ·  锁孔就绪","Skill":"技巧发球  ·  双精英先锋","Multi":"锁孔释放  ·  多球启动","Pulse":"弹射满能  ·  全军护盾加速","Drain":"漏球","Plunge":"发球  ·  救球保护生效","Lit":"锁孔已点亮"}
var bridge := DropForgeBridge.new()
var audio := Audio.new()
var manual := false
var seed_value := 19
var dragging := false
var drag_start := 0.0
var drag_power := 0.0

func _ready() -> void:
	add_child(audio)
	table=JSON.parse_string(bridge.get_table_json())
	restart()

func restart() -> void:
	if not manual: seed_value=randi()
	bridge.new_game(seed_value)
	effects.clear()
	trails.clear()
	feed_log.clear()
	banner_life=0
	dragging=false
	refresh()

func refresh() -> void:
	state=JSON.parse_string(bridge.get_snapshot_json())
	queue_redraw()

func held(keys:Array) -> bool:
	for key in keys:
		if Input.is_key_pressed(key): return true
	return false

func _physics_process(_delta:float) -> void:
	if manual or state.phase!="Battle": return
	var left:=held([KEY_A,KEY_LEFT,KEY_Z])
	var right:=held([KEY_D,KEY_RIGHT,KEY_SLASH])
	var plunge:=held([KEY_SPACE,KEY_DOWN]) or dragging
	var nudge:=held([KEY_W,KEY_UP])
	advance(bridge.step(left,right,plunge,nudge,drag_power if dragging else -1.0))

func _input(event:InputEvent) -> void:
	if manual or state.is_empty(): return
	if event is InputEventKey and event.pressed and not event.echo:
		if state.phase=="Upgrade" and event.keycode in [KEY_1,KEY_2,KEY_3]:
			bridge.choose(event.keycode-KEY_1)
			refresh()
		elif state.phase in ["Victory","Defeat"] and event.keycode==KEY_ENTER: restart()
	if event is InputEventMouseButton and event.button_index==MOUSE_BUTTON_LEFT:
		if not event.pressed:
			# A quick drag can begin and end within one physics frame.
			if dragging: bridge.set_pull(drag_power)
			dragging=false
			return
		if state.phase=="Upgrade":
			for i in 3:
				if card_rect(i).has_point(event.position):
					bridge.choose(i)
					refresh()
					return
		elif state.phase in ["Victory","Defeat"] and Rect2(201,347,185,39).has_point(event.position): restart()
		elif state.phase=="Battle" and Rect2(371,365,43,144).has_point(event.position) and not state.balls.is_empty() and state.balls[0].mode=="Ready":
			dragging=true
			drag_start=event.position.y
			drag_power=0.0
	if event is InputEventMouseMotion and dragging:
		drag_power=clampf((event.position.y-drag_start)/48.0,0.0,1.0)

func advance(encoded:String) -> void:
	banner_life=maxf(0,banner_life-1.0/60.0)
	for fx in effects: fx.life-=1.0/60.0
	effects=effects.filter(func(fx): return fx.life>0)
	var previous:String=state.phase
	refresh()
	var next:={}
	for b in state.balls:
		var id:=int(b.id)
		var tail:Array=trails.get(id,[])
		var at:=p(b.p)
		if not tail.is_empty() and at.distance_to(tail.back())>50: tail.clear()
		tail.append(at)
		if tail.size()>9: tail.pop_front()
		next[id]=tail
	trails=next
	for e in JSON.parse_string(encoded):
		var k:String=e.kind
		if not manual: audio.play_cue(k,1.0+int(state.combo)%7*0.065 if k=="Pop" else 1.0)
		if COLORS.has(k):
			var duration:=0.52 if e.to!=null else (0.35 if k=="Charge" else 0.24)
			effects.append({"kind":k,"a":p(e.from),"b":p(e.to) if e.to!=null else null,"duration":duration,"life":duration,"color":COLORS[k]})
		if CALLS.has(k):
			banner=CALLS[k]
			banner_color=COLORS[k]
			banner_life=0.95
		if LOGS.has(k): feed_log.assign([LOGS[k]])
	if previous!=state.phase and state.phase=="Victory" and not manual: audio.play_cue("Multi")
	queue_redraw()
