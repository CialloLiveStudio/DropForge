extends SceneTree

const MAIN = preload("res://scenes/main.tscn")
const OUTPUT := "res://../target/showcase_v01"
# Opening layout from the core balance simulation's engineered route.
const LAYOUT := [
	[{"Peg":"Blade"},320,32], ["Splitter",320,64], ["Spring",300,76],
	["Splitter",356,88], [{"Peg":"Bow"},252,32], [{"Peg":"Bow"},164,52],
	[{"Peg":"Anvil"},300,128], [{"Peg":"Anvil"},280,188],
	[{"Ramp":"Right"},404,140], [{"Peg":"Bomb"},468,176],
	[{"Peg":"Bomb"},504,204], [{"Peg":"Venom"},308,108]
]
const FILES := [
	"01_build_phase_preview.png", "02_marble_forging_split.png",
	"03_seamless_airdrop_combat.png", "04_wave5_siege_or_victory.png"
]

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	var dir := ProjectSettings.globalize_path(OUTPUT).simplify_path()
	if DirAccess.make_dir_recursive_absolute(dir) != OK:
		fail("Cannot create " + dir)
		return
	var game = MAIN.instantiate()
	game.manual = true
	root.add_child(game)
	if not reset_scenario(game):
		fail("Core rejected showcase layout")
		return
	if game.preview.traces.size() < 2 or not await capture(dir,FILES[0]):
		fail("Build preview was not captured")
		return

	# Search live core states, then replay to the chosen ticks at the same seed.
	var best := [-1e9,-1e9,-1e9]
	var frames := [-1,-1,-1]
	for frame in range(1,9501):
		step(game)
		rate(game,frame,best,frames)
		if game.state.phase in ["Victory","Defeat"] or (game.state.wave == 5 and frames[2] > 0 and frame > frames[2]+240):
			break
	print("Showcase frames: ", frames, " scores: ", best)
	if frames[0] < 0 or frames[1] <= frames[0] or frames[2] <= frames[1]:
		fail("The scenario did not produce all required combat beats")
		return

	if not reset_scenario(game):
		fail("Could not reset showcase")
		return
	var frame := 0
	for i in 3:
		while frame < frames[i]:
			step(game)
			frame += 1
		if not await capture(dir,FILES[i+1]):
			fail("Could not capture " + FILES[i+1])
			return
	quit()

func reset_scenario(game) -> bool:
	game.restart()
	var pieces := []
	for entry in LAYOUT:
		pieces.append([entry[0],{"x":entry[1],"y":entry[2]}])
	return game.act(game.bridge.load_scenario(0,JSON.stringify(pieces)))

func step(game) -> void:
	if game.state.phase == "Build":
		game.act(game.bridge.start_battle())
	game.tick_effects(1.0/60.0)
	game.advance()

func rate(game, frame: int, best: Array, frames: Array) -> void:
	var state: Dictionary = game.state
	var board := 0
	var large := 0
	var air := 0
	for m in state.marbles:
		if m.stage == "Board":
			board += 1
			if m.spring_hits > 0:
				large += 1
		elif m.at.y < 310:
			air += 1
	var split := false
	var spring := false
	var right_blast := false
	for fx in game.effects:
		split = split or (fx.kind == "Split" and fx.life > 0.16)
		spring = spring or (fx.kind == "Sprung" and fx.life > 0.07)
		right_blast = right_blast or (fx.kind == "Explosion" and fx.at.x > 420 and fx.life > 0.09 and fx.life < 0.39)
	var archers := 0
	var heavy := 0
	var enemies := 0
	var boss := false
	for f in state.fighters:
		if f.side == "Enemy":
			enemies += 1
			boss = boss or (f.enemy == "SiegeTroll" and f.x < 555 and f.x > 100)
		else:
			archers += int(f.traits.bow > 0 and f.x < 310)
			heavy += int(f.traits.anvil > 0 and f.x > 230 and f.x < 490)
	if state.wave == 1 and frame < 360 and split and board >= 2 and large > 0:
		record(0,board+large*2+int(spring)*4,frame,best,frames)
	if state.wave == 3 and air > 0 and right_blast and enemies > 0 and archers > 0 and heavy > 0:
		record(1,air*2+mini(4,archers)+mini(4,heavy)+mini(4,enemies)+state.projectiles.size()*0.35,frame,best,frames)
	if state.wave == 5:
		if boss:
			record(2,mini(8,state.fighters.size())+air+mini(3,enemies),frame,best,frames)
		elif state.phase == "Victory":
			record(2,1,frame,best,frames)

func record(slot: int, score: float, frame: int, best: Array, frames: Array) -> void:
	if score > best[slot]:
		best[slot] = score
		frames[slot] = frame

func capture(dir: String, filename: String) -> bool:
	await process_frame
	await RenderingServer.frame_post_draw
	var image := root.get_texture().get_image()
	if image == null or image.get_size() != Vector2i(640,360):
		return false
	var path := dir.path_join(filename)
	if image.save_png(path) != OK:
		return false
	print(path)
	return true

func fail(message: String) -> void:
	push_error(message)
	quit(1)
