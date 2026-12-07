extends SceneTree
const MAIN = preload("res://scenes/main.tscn")
const OUTPUT := "res://../target/showcase_v02"
const FILES := ["01_table_and_plunger.png","02_flipper_ramp_dispatch.png","03_multiball_chaos.png","04_wave_module_upgrade.png"]

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
	var dir:=ProjectSettings.globalize_path(OUTPUT).simplify_path()
	if DirAccess.make_dir_recursive_absolute(dir)!=OK:
		quit(1)
		return
	var game=MAIN.instantiate()
	game.manual=true
	game.seed_value=19
	root.add_child(game)
	var saved:=[false,false,false,false]
	var multi_frame:=-1000
	for frame in range(18000):
		if game.state.phase=="Upgrade":
			if not saved[3] and saved[1] and saved[2]: saved[3]=await capture(dir,3,frame)
			game.bridge.choose(0)
			game.refresh()
		if game.state.phase!="Battle": break
		var encoded:String=game.bridge.replay_step()
		game.advance(encoded)
		if not saved[0] and game.state.power>=0.24: saved[0]=await capture(dir,0,frame)
		if not saved[1]:
			for fx in game.effects:
				if fx.kind=="Ramp" and fx.life<0.42:
					saved[1]=await capture(dir,1,frame)
					break
		if encoded.contains('"Multi"'): multi_frame=frame
		if not saved[2] and frame-multi_frame>=13 and frame-multi_frame<=22 and game.state.balls.size()>=3:
			saved[2]=await capture(dir,2,frame)
		if saved.all(func(ok): return ok):
			quit(0)
			return
	push_error("Incomplete showcase %s" % str(saved))
	quit(1)

func capture(dir:String,index:int,frame:int) -> bool:
	await process_frame
	await RenderingServer.frame_post_draw
	var img:=root.get_texture().get_image()
	if not img or img.get_size()!=Vector2i(960,540):
		push_error("Expected 960x540 framebuffer")
		return false
	var file:=dir.path_join(FILES[index])
	if img.save_png(file)!=OK: return false
	print("frame ",frame,"  ",file)
	return true
