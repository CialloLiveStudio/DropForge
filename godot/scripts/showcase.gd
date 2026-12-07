extends SceneTree
const MAIN = preload("res://scenes/main.tscn")
const OUTPUT := "res://../target/showcase_v04"
const FILES := ["01_complex_fan_cabinet.png","02_spinner_wireform_post.png","03_observe_window_feedback.png","04_diverter_multiball_swap.png"]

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
	for seed_index in 128:
		game.seed_value=19+seed_index
		game.restart()
		var lock_release:=-100
		var releases:=0
		for frame in range(18000):
			if int(game.data[1])==1:game.choose(0)
			if int(game.data[1])!=0:break
			game.bridge.replay_step()
			game.refresh()
			var s:PackedFloat32Array=game.data
			var c:int=game.cabinet_offset(s)
			if not saved[0] and s[8]>=0.24:saved[0]=await capture(dir,0,frame)
			for i in int(s[11]):
				if not saved[1] and s[c+15+3*i]>0 and s[c+3]>0 and s[18+9*i]<320:
					saved[1]=await capture(dir,1,frame)
			var orb:=c+14+3*int(s[11])
			if not saved[2] and s[9]>0 and s[orb]>0 and s[orb+2]>10:saved[2]=await capture(dir,2,frame)
			if int(s[-4])>releases:
				releases=int(s[-4])
				lock_release=frame
			if not saved[3] and frame-lock_release<90 and s[11]==3 and s[2]>1 and absf(s[18]-s[36])>14:saved[3]=await capture(dir,3,frame)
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
