extends SceneTree
const MAIN = preload("res://scenes/main.tscn")
const OUTPUT := "res://../target/showcase_v061"
const FILES := [
    "01_widened_drain_and_mag_pod.png",
    "02_ready_manual_drop_hud.png",
    "03_manual_meteor_strike.png",
    "04_casual_flag5_victory.png",
]

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	if DisplayServer.get_name()=="headless":
		# Native headless Godot exposes only the dummy renderer. Use the same
		# exported scene in headless WebGL to obtain a real framebuffer.
		var runner:=ProjectSettings.globalize_path("res://../scripts/showcase_web.py")
		var output:Array=[]
		var code:=OS.execute("python",PackedStringArray([runner]),output,true)
		for item in output:print(item)
		quit(0 if code==0 else 1)
		return
	var game=MAIN.instantiate()
	game.manual=true
	root.add_child(game)
	await replay(game)

static func replay(game:Node) -> void:
	var tree:=game.get_tree()
	var dir:=ProjectSettings.globalize_path(OUTPUT).simplify_path()
	if not OS.has_feature("web") and DirAccess.make_dir_recursive_absolute(dir)!=OK:
		tree.quit(1)
		return
	var saved:=[false,false,false,false]
	for seed_value in 32:
		game.seed_value=seed_value
		game.restart()
		game.bridge.casual_replay(seed_value)
		for frame in 36000:
			game.bridge.replay_step()
			var s:PackedFloat32Array=game.bridge.snapshot()
			var phase:=int(s[1])
			var index:=-1
			if phase==1:
				game.bridge.replay_choose()
				game.refresh(true)
				continue
			if phase==2 and int(s[2])==5 and not saved[3]:
				index=3
			elif not saved[0] and resting_flippers(s) and s[game.cabinet_offset(s)+3]==0:
				for i in int(s[11]):
					if int(s[24+9*i])==game.MAGNETIC_MODE:index=0
			if index<0 and not saved[1] and s[game.MANUAL_DROP_READY]>0 and phase==0:index=1
			if index<0 and not saved[2]:
				var units:=53+9*int(s[11])
				for i in int(s[12]):
					var j:=units+9*i
					if int(s[j+7])==game.TACTICAL_METEOR and int(s[j+6])==6:index=2
			if index>=0:
				game.refresh()
				saved[index]=await capture(tree,dir,index,frame)
				if saved.all(func(ok):return ok):
					tree.quit(0)
					return
			if phase>=2:break
	push_error("Incomplete showcase %s" % str(saved))
	tree.quit(1)

static func resting_flippers(s:PackedFloat32Array)->bool:
	var j:=17+9*int(s[11])
	return s[j+3]-s[j+1]>24.4 and s[j+7]-s[j+5]>24.4

static func capture(tree:SceneTree,dir:String,index:int,frame:int) -> bool:
	await tree.process_frame
	await RenderingServer.frame_post_draw
	var img:=tree.root.get_texture().get_image()
	if not img or img.get_size()!=Vector2i(960,540):
		push_error("Expected 960x540 framebuffer")
		return false
	var file:=dir.path_join(FILES[index])
	if OS.has_feature("web"):
		JavaScriptBridge.download_buffer(img.save_png_to_buffer(),FILES[index],"image/png")
	elif img.save_png(file)!=OK:return false
	print("frame ",frame,"  ",file)
	return true
