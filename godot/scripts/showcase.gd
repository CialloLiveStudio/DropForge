extends SceneTree

const MAIN=preload("res://scenes/main.tscn")
const OUTPUT:="res://../target/showcase_v40"
const FILES:=[
	"01_crisp_ball_and_bullet_time.png",
	"02_resolution_sandevistan_clash.png",
	"03_trauma_revive_and_ice_breach.png",
	"04_flag5_adam_boss_resolution.png",
]

func _initialize()->void:
	run.call_deferred()

func run()->void:
	if DisplayServer.get_name()=="headless":
		var output:Array=[]
		var code:int
		if OS.get_name()=="Windows":
			# Godot's dummy renderer has no framebuffer. Use the native GPU offscreen.
			var args:=PackedStringArray(["--path",ProjectSettings.globalize_path("res://"),"--position","-12000,-12000",
				"--audio-driver","Dummy","--resolution","720x1040","--fixed-fps","60","--script","res://scripts/showcase.gd"])
			code=OS.execute(OS.get_executable_path(),args,output,true)
		else:
			var runner:=ProjectSettings.globalize_path("res://../scripts/showcase_web.py")
			code=OS.execute("python3",PackedStringArray([runner]),output,true)
		for item in output:print(item)
		quit(code)
		return
	var game=MAIN.instantiate()
	game.manual=true
	root.add_child(game)
	await replay(game)

static func replay(game:Node)->void:
	var tree:=game.get_tree()
	game.audio.enabled=false
	var dir:=ProjectSettings.globalize_path(OUTPUT).simplify_path()
	if not OS.has_feature("web") and DirAccess.make_dir_recursive_absolute(dir)!=OK:
		tree.quit(1)
		return
	for index in FILES.size():
		game.restart()
		game.bridge.showcase_scene(40+index)
		game.refresh(true)
		for tick in [7,79,8,85][index]:
			game.tick(1.0/60,false,false,false,false,-1.0)
		var r=game.round_state
		var valid:=false
		match index:
			0:valid=not r.resolving and r.balls>0 and game.glitch_left==0
			1:valid=r.resolving and r.images>0 and r.enemy(1,r.Enemy.STUN)>0
			2:valid=r.revive_hits>0 and game.field[0]>0 and game.play.breach_frame[0]>=0 and game.glitch_left==0
			3:valid=r.resolving and game.data[2]==5 and r.hero(1,r.Hero.TIER)==3 and r.enemies==3 and r.images>0
		if not valid:
			push_error("Missed v4 capture condition %d"%index)
			tree.quit(1)
			return
		if not await capture(tree,dir,index,int(game.data[0])):
			tree.quit(1)
			return
	tree.quit(0)

static func capture(tree:SceneTree,dir:String,index:int,frame:int)->bool:
	await tree.process_frame
	await RenderingServer.frame_post_draw
	var img:=tree.root.get_texture().get_image()
	if not img or img.get_size()!=Vector2i(720,1040):
		push_error("Expected 720x1040 framebuffer")
		return false
	if OS.has_feature("web"):
		JavaScriptBridge.download_buffer(img.save_png_to_buffer(),FILES[index],"image/png")
	elif img.save_png(dir.path_join(FILES[index]))!=OK:return false
	print("frame ",frame,"  ",FILES[index])
	return true
