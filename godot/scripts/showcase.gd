extends SceneTree
const MAIN = preload("res://scenes/main.tscn")
const OUTPUT := "res://../target/showcase_v03"
const FILES := ["01_cabinet_vertical_layout.png","02_forging_minion_drop.png","03_meteor_hero_deploy.png","04_bay_module_swap.png"]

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
	for frame in range(18000):
		if int(game.data[1])==1:
			if not saved[3]: saved[3]=await capture(dir,3,frame)
			game.choose(0)
		if int(game.data[1])!=0:break
		game.bridge.replay_step()
		game.refresh()
		var s:PackedFloat32Array=game.data
		if not saved[0] and s[8]>=0.24:saved[0]=await capture(dir,0,frame)
		var j:=17+int(s[11])*9+36
		for i in int(s[12]):
			if s[j+6]>2 and s[j+6]<24:
				if not saved[1] and s[j+5]==0 and s[j+1]>402 and s[11]>0 and s[20]>=2:saved[1]=await capture(dir,1,frame)
				if not saved[2] and s[j+7]>0 and s[j+1]>405:saved[2]=await capture(dir,2,frame)
			j+=9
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
