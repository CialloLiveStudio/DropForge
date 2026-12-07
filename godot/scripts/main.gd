extends "res://scripts/forge_art.gd"

const Audio = preload("res://scripts/forge_audio.gd")
const NAMES := {"Anvil":"铁砧", "Blade":"利刃", "Bow":"战弓", "Bomb":"炸弹",
	"Venom":"毒液", "Ramp":"斜板", "Spring":"弹簧", "Splitter":"分裂门"}
const ERRORS := {"WrongPhase":"仅限布阵时操作", "InvalidPosition":"超出布阵范围",
	"Occupied":"位置太近", "MissingPiece":"请先选中部件", "NotARamp":"请选择斜板",
	"EmptySlot":"货架已空", "InsufficientGold":"金币不足"}
const SHOP := 5
const SLOT := 63
const FLIP := Rect2(260,335,39,21)
const SELL := Rect2(302,335,39,21)
const REROLL := Rect2(344,335,60,21)
const TEST := Rect2(407,335,53,21)
const SPEED := Rect2(463,335,45,21)
const START := Rect2(511,335,124,21)
const RESTART := Rect2(259,226,122,26)

var bridge := DropForgeBridge.new()
var audio := Audio.new()
var manual := false
var seed_value := 19
var selected_shop := -1
var pressed_piece := -1
var press_at := Vector2.ZERO
var message := ""
var message_time := 0.0

func _ready() -> void:
	ThemeDB.get_default_theme().default_font = FONT
	add_child(audio)
	bridge.new_game(seed_value)
	refresh(true)

func refresh(refresh_preview := false) -> void:
	state = JSON.parse_string(bridge.get_snapshot_json())
	if refresh_preview:
		preview = JSON.parse_string(bridge.get_preview_json())
	queue_redraw()

func act(json_result: String, update_preview := true) -> bool:
	var result: Dictionary = JSON.parse_string(json_result)
	if not result.ok:
		message = ERRORS.get(result.error,"操作无效")
		message_time = 1.8
		queue_redraw()
		return false
	message_time = 0.0
	if update_preview:
		test_tick = -1
	refresh(update_preview)
	return true

func _physics_process(delta: float) -> void:
	if manual or state.is_empty():
		return
	message_time = maxf(0.0,message_time-delta)
	if state.phase == "Battle":
		advance()
	elif test_tick >= 0:
		test_tick += 1
		if test_tick > int(preview.ticks):
			test_tick = -1
	tick_effects(delta)
	queue_redraw()

func tick_effects(delta: float) -> void:
	for fx in effects:
		fx.life -= delta
	effects = effects.filter(func(fx): return fx.life > 0.0)

func effect(kind: String, at: Vector2, color: Color, duration: float, radius := 0.0) -> void:
	effects.append({"kind":kind,"at":at,"color":color,"duration":duration,"life":duration,"radius":radius})

func advance() -> void:
	var previous := state
	var events: Array = JSON.parse_string(bridge.step_ticks(1))
	refresh()
	var positions := {}
	var live_trails := {}
	for m in previous.marbles:
		positions[int(m.id)] = point(m.at)
	for m in state.marbles:
		var id := int(m.id)
		positions[id] = point(m.at)
		var tail: Array = trails.get(id,[])
		tail.append(point(m.at))
		if tail.size() > 12:
			tail.pop_front()
		live_trails[id] = tail
	trails = live_trails

	var wave_tick := int(state.metrics.wave_ticks[int(state.wave)-1])
	var old_fighters := {}
	for f in previous.fighters:
		old_fighters[int(f.id)] = f
	for f in state.fighters:
		var old: Dictionary = old_fighters.get(int(f.id),{})
		if not old.is_empty() and old.hp - f.hp >= 2.0:
			var color := GREEN if f.poison > 0 else ROSE
			effect("-%d" % roundi(old.hp-f.hp), Vector2(f.x,292), color,0.4)
		elif not old.is_empty() and f.poison > 0 and f.hp < old.hp and (wave_tick+int(f.id)) % 25 == 0:
			effect("毒",Vector2(f.x,292),GREEN,0.38)
	for event in events:
		var cue: String = event.keys()[0]
		var data: Dictionary = event[cue]
		if not manual:
			audio.play_cue(cue)
		match cue:
			"Forged", "Sprung":
				var id := int(data.id)
				if positions.has(id):
					var color: Color = COLORS[data.kind] if cue == "Forged" else GOLD
					effect(cue,positions[id],color,0.24,17)
			"Split":
				effect(cue,point(data.at),ICE,0.37,22)
			"Impact":
				effect("Slam" if data.slam else cue,Vector2(data.x,323),
					ICE if data.slam else GOLD,0.36,34 if data.slam else 19)
			"Explosion":
				effect(cue,Vector2(data.x,322),Color("#ff9d59"),0.46,data.radius)
			"Fallen":
				var id := int(data.id)
				if data.bounty > 0 and old_fighters.has(id):
					effect("+%dG" % data.bounty,Vector2(old_fighters[id].x,280),GOLD,0.68)
			"WaveCleared":
				effect("+%dG" % data.bonus,Vector2(320,278),GOLD,0.85)
	if state.phase != previous.phase:
		selected_piece = -1
		selected_shop = -1
		if state.phase == "Build":
			refresh(true)
		elif state.phase == "Victory" and not manual:
			audio.play_cue("Victory")

func restart() -> void:
	bridge.restart_game(seed_value)
	effects.clear()
	trails.clear()
	selected_piece = -1
	selected_shop = -1
	pressed_piece = -1
	message_time = 0.0
	test_tick = -1
	refresh(true)

func play_test() -> void:
	var result: Dictionary = JSON.parse_string(bridge.test_drop_one())
	if result.ok:
		preview = result.value
		test_tick = 0

func speed() -> void:
	act(bridge.set_speed(2 if state.speed == "Normal" else 1), false)

func _unhandled_input(event: InputEvent) -> void:
	if manual or state.is_empty():
		return
	var build: bool = state.phase == "Build"
	var ended: bool = state.phase in ["Victory","Defeat"]
	if event is InputEventKey and event.pressed and not event.echo:
		if ended and event.keycode == KEY_ENTER:
			restart()
		elif not ended and event.keycode == KEY_X:
			speed()
		elif build:
			match event.keycode:
				KEY_SPACE: act(bridge.start_battle())
				KEY_T: play_test()
				KEY_R: act(bridge.reroll_shop(),false)
				KEY_F: act(bridge.toggle_ramp(selected_piece))
				KEY_DELETE:
					if act(bridge.sell_piece(selected_piece)):
						selected_piece = -1
				KEY_ESCAPE:
					selected_piece = -1
					selected_shop = -1
				KEY_1,KEY_2,KEY_3,KEY_4:
					selected_shop = int(event.keycode - KEY_1)
					selected_piece = -1
		return
	if not event is InputEventMouseButton:
		return
	var p := get_local_mouse_position()
	if event.button_index == MOUSE_BUTTON_RIGHT and event.pressed:
		selected_shop = -1
		selected_piece = -1
		return
	if event.button_index != MOUSE_BUTTON_LEFT:
		return
	if not event.pressed:
		if build and pressed_piece >= 0 and p.distance_to(press_at) > 3.0:
			act(bridge.move_piece(pressed_piece,p.x,board_y(p.y)))
		pressed_piece = -1
		return
	if ended:
		if RESTART.has_point(p):
			restart()
		return
	if SPEED.has_point(p):
		speed()
	if not build:
		return
	for i in 3:
		if Rect2(PORT_X[i]-25,2,50,31).has_point(p):
			act(bridge.select_drop_port(i))
			return
	for i in 4:
		if slot_rect(i).has_point(p):
			selected_shop = i if state.shop[i] != null else -1
			selected_piece = -1
			return
	if FLIP.has_point(p):
		act(bridge.toggle_ramp(selected_piece))
	elif SELL.has_point(p):
		if act(bridge.sell_piece(selected_piece)):
			selected_piece = -1
	elif REROLL.has_point(p):
		if act(bridge.reroll_shop(),false):
			selected_shop = -1
	elif TEST.has_point(p):
		play_test()
	elif START.has_point(p):
		act(bridge.start_battle())
	elif Rect2(35,42,570,181).has_point(p):
		if selected_shop >= 0:
			if act(bridge.buy_and_place(selected_shop,p.x,board_y(p.y))):
				selected_shop = -1
		else:
			selected_piece = -1
			for piece in state.pieces:
				if p.distance_to(board_point(point(piece.at))) <= 14.0:
					selected_piece = int(piece.id)
					pressed_piece = selected_piece
					press_at = p
					break

func slot_rect(i: int) -> Rect2:
	return Rect2(SHOP + i*SLOT,335,SLOT-3,21)

func button(rect: Rect2, value: String, enabled: bool, accent := false) -> void:
	var color := ICE if accent else EDGE
	var hover := enabled and not manual and rect.has_point(get_local_mouse_position())
	draw_rect(rect, Color("#24464b") if accent and enabled else PANEL.lightened(0.12 if hover else 0.0))
	draw_rect(rect, color if enabled else Color("#202d3d"),false)
	centered(rect.get_center()+Vector2(0,4),value,10,TEXT if enabled else MUTED.darkened(0.3))

func _draw() -> void:
	if state.is_empty():
		return
	draw_board()
	draw_field()
	if state.phase == "Build":
		draw_preview()
	draw_fighters()
	draw_marbles()
	draw_effects()
	draw_hud()
	if state.phase in ["Victory","Defeat"]:
		draw_settlement()

func draw_hud() -> void:
	var build: bool = state.phase == "Build"
	box(0,0,640,26,INK)
	box(0,25,640,1,EDGE)
	label(Vector2(9,17),"DROP / FORGE",13,TEXT)
	label(Vector2(119,17),"锻造台",10,GOLD)
	for i in 3:
		button(Rect2(PORT_X[i]-22,3,44,19),"投口 %d" % (i+1),build,state.port == PORTS[i])
	label(Vector2(483,17),"第 %d / 5 波" % state.wave,10,MUTED)
	label(Vector2(563,17),"%d G" % state.gold,12,GOLD)

	var lines := ["选部件", "点网格", "拖动"]
	var color := MUTED
	if selected_shop >= 0:
		lines = ["点网格", "右键", "取消"]
	elif selected_piece >= 0:
		lines = ["拖动", "F 翻转", "Del", "出售"]
	if test_tick >= 0:
		lines = ["试投", "路径", "预览"]
	if not build:
		lines = ["锻造中"]
		color = ICE
	if message_time > 0.0:
		lines = []
		for offset in range(0,message.length(),3):
			lines.append(message.substr(offset,3))
		color = ROSE
	for i in lines.size():
		centered(Vector2(20,50+i*13),lines[i],10,color)

	box(0,332,640,28,INK)
	box(0,332,640,1,EDGE)
	for i in 4:
		var rect := slot_rect(i)
		var kind: Variant = state.shop[i]
		button(rect,"",build,selected_shop==i)
		if kind != null:
			draw_icon(kind,rect.position+Vector2(10,10),0.62)
			label(rect.position+Vector2(20,9),NAMES[kind_name(kind)],9,TEXT if build else MUTED)
			label(rect.position+Vector2(20,18),"%dG" % state.item_price,8,GOLD)
		else:
			centered(rect.get_center()+Vector2(0,3),"已售",9,MUTED)
	button(FLIP,"翻转",build and selected_piece>=0)
	button(SELL,"出售",build and selected_piece>=0)
	button(REROLL,"换货 %dG" % state.reroll_price,build)
	button(TEST,"试投",build)
	button(SPEED,"2×" if state.speed=="Double" else "1×",true)
	button(START,"开始战斗" if build else "战斗进行中",build,true)

func draw_settlement() -> void:
	var won: bool = state.phase == "Victory"
	var color := GOLD if won else ROSE
	box(0,0,640,360,Color(0.025,0.04,0.08,0.75))
	box(174,93,292,172,PANEL)
	box(174,93,292,172,EDGE,false)
	box(174,93,292,2,color)
	centered(Vector2(320,125),"胜利" if won else "战败",23,color)
	centered(Vector2(320,148),"通过波次 %d / 5  ·  营地生命 %d" % [state.metrics.waves_cleared,ceil(state.camp_hp)],11)
	centered(Vector2(320,166),"锻造士兵 %d  ·  单兵最高特性 %d" % [state.metrics.soldiers_forged,state.max_traits],11)
	centered(Vector2(320,185),"最终布阵  ·  %d 个部件" % state.pieces.size(),10,MUTED)
	var counts := {}
	for piece in state.pieces:
		var key := kind_name(piece.kind)
		counts[key] = counts.get(key,0)+1
	var i := 0
	for key in NAMES:
		if counts.has(key):
			var count := counts.size()
			var x := 320.0 + (i - (count-1)*0.5)*30.0
			var icon: Variant = {"Peg":key} if key in ["Anvil","Blade","Bow","Bomb","Venom"] else key
			if key == "Ramp":
				icon = {"Ramp":"Right"}
			draw_icon(icon,Vector2(x-4,203),0.64)
			label(Vector2(x+4,212),str(counts[key]),9,MUTED)
			i += 1
	button(RESTART,"重新开始",true,true)
