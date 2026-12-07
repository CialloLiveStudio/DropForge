extends SceneTree
const MAIN = preload("res://scenes/main.tscn")
const OUTPUT := "res://../target/showcase_v06"
const FILES := ["01_sightline_and_launch_arcs.png","02_layered_formation_trench.png","03_hard_frontline_clash.png","04_flag_upgrade_and_late_wave.png"]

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
	game.seed_value=19
	game.restart()
	game.bridge.showcase_formation()
	game.refresh()
	var formation:=await capture(tree,dir,1,0)
	var saved:=[false,formation,false,false]
	for seed_index in 128:
		game.seed_value=19+seed_index
		game.restart()
		for frame in range(18000):
			if int(game.data[1])==1:
				var frost:int=game.offers.find(5)
				game.choose(maxi(0,frost))
			if int(game.data[1])!=0:break
			game.bridge.replay_step()
			game.refresh()
			var s:PackedFloat32Array=game.data
			if not saved[0] and int(s[11])>0 and int(s[24])==1 and s[19]<60:saved[0]=await capture(tree,dir,0,frame)
			var start:=53+9*int(s[11])
			var enemies:=0
			var hero:=false
			var front:float=0.0
			var foe:float=800.0
			var clash:=false
			for i in int(s[12]):
				var j:=start+9*i
				if s[j+6]>0: continue
				if s[j+3]==0:
					enemies+=1
					foe=minf(foe,s[j])
				else:
					front=maxf(front,s[j])
				hero=hero or s[j+5]>0
				clash=clash or (s[j+3]==0 and s[j+4]<0.95)
			if not saved[2] and hero and clash and enemies>=2 and absf(foe-front)<30:saved[2]=await capture(tree,dir,2,frame)
			if not saved[3] and hero and int(s[1])==1 and int(s[2])>=4:saved[3]=await capture(tree,dir,3,frame)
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
