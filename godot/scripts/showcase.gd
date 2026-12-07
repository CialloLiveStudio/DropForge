extends SceneTree
const MAIN = preload("res://scenes/main.tscn")
const OUTPUT := "res://../target/showcase_v05"
const FILES := ["01_clean_cabinet_and_trench.png","02_high_contrast_clash.png","03_danger_alarm_shockwave.png","04_flag_pause_persistent_army.png"]

func _initialize() -> void:
	run.call_deferred()

func run() -> void:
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
	for seed_index in 128:
		game.seed_value=19+seed_index
		game.restart()
		for frame in range(18000):
			if int(game.data[1])==1:game.choose(0)
			if int(game.data[1])!=0:break
			game.bridge.replay_step()
			game.refresh()
			var s:PackedFloat32Array=game.data
			if not saved[0] and frame==12:saved[0]=await capture(tree,dir,0,frame)
			var start:=53+9*int(s[11])
			var enemies:=0
			var hero:=false
			var clash:=false
			for i in int(s[12]):
				var j:=start+9*i
				if s[j+3]==0:enemies+=1
				hero=hero or s[j+5]>0
				clash=clash or (s[j+3]==0 and s[j+4]<0.95)
			if not saved[1] and hero and clash and enemies>=4 and s[12]>=14:saved[1]=await capture(tree,dir,1,frame)
			if not saved[2] and s[-4]==21:saved[2]=await capture(tree,dir,2,frame)
			if not saved[3] and hero and int(s[1])==1:saved[3]=await capture(tree,dir,3,frame)
			if saved.all(func(ok): return ok):
				tree.quit(0)
				return
	push_error("Incomplete showcase %s" % str(saved))
	tree.quit(1)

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
