extends SceneTree

const MAIN=preload("res://scenes/main.tscn")
const Schema=preload("res://scripts/round_view.gd")
const R=Schema.Round
const Inset=preload("res://scripts/showcase_gallery.gd")
const OUTPUT:="res://../target/showcase_v50"
const FILES:=[
	"01_unified_arena_overview.png",
	"02_sandevistan_dash_aim_and_strike.png",
	"03_squad_skills_monowire_and_barrier.png",
	"04_flag5_multipart_boss_shatter.png",
]

func _initialize()->void:
	run.call_deferred()

func run()->void:
	if DisplayServer.get_name()=="headless":
		var output:Array=[]
		var args:=PackedStringArray(["--path",ProjectSettings.globalize_path("res://"),"--position","-12000,-12000","--audio-driver","Dummy","--resolution","720x1040","--fixed-fps","60","--script","res://scripts/showcase.gd"])
		var code:int
		if OS.get_name()=="Windows":
			code=OS.execute(OS.get_executable_path(),args,output,true)
		else:
			code=OS.execute("python3",[ProjectSettings.globalize_path("res://../scripts/showcase_web.py")],output,true)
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
	var saved:=[false,false,false,false]
	var aim:Image
	var inset:=Inset.new()
	game.add_child(inset)
	for seed in 32:
		game.bridge.new_game(seed)
		game.refresh(true)
		if not saved[0]:saved[0]=await capture(tree,dir,0)
		for tick in 30000:
			if int(game.state[R.PHASE])==1:
				game.bridge.replay_choose()
				game.refresh(true)
			if int(game.state[R.PHASE])!=0:break
			game.fx.advance(1.0/60)
			game.bridge.replay_step()
			game.refresh()
			if not saved[1] and game.state[R.DASH]<=0 and game.state[R.AIM]<=0:aim=null
			if not saved[1] and game.state[R.AIM]>0:
				await tree.process_frame
				await RenderingServer.frame_post_draw
				var image:=tree.root.get_texture().get_image()
				var pos:Vector2=game.vec(game.balls,Schema.Ball.X)
				var center:=pos+Vector2.from_angle(game.state[R.ANGLE])*70
				aim=image.get_region(Rect2i(clampi(int(center.x)-126,0,468),clampi(int(center.y)-90,76,796),252,180))
			if not saved[1] and aim and game.play.ghosts.size()>=5 and not game.fx.hits.is_empty() and game.state[R.PHASE]==0:
				inset.present(aim,game.balls[Schema.Ball.Y]<675)
				saved[1]=await capture(tree,dir,1)
				inset.hide()
			if not saved[2] and game.fx.banner==1 and game.fx.banner_left>.3 and game.fx.banner_left<.53 and game.state[R.BARRIER]>0 and game.state[R.PHASE]==0:
				saved[2]=await capture(tree,dir,2)
			if not saved[3] and game.state[R.FLAG]==5 and game.state[R.PHASE]==0:
				for hit:Dictionary in game.fx.hits:
					if hit.part and hit.left<.44 and hit.left>.25 and (game.enemies[Schema.Enemy.STRIDE+Schema.Enemy.HP]>0 or game.enemies[2*Schema.Enemy.STRIDE+Schema.Enemy.HP]>0):
						saved[3]=await capture(tree,dir,3)
						break
			if not saved.has(false):
				tree.quit(0)
				return
	push_error("Missed showcase capture: %s"%str(saved))
	tree.quit(1)

static func capture(tree:SceneTree,dir:String,index:int)->bool:
	await tree.process_frame
	await RenderingServer.frame_post_draw
	var img:=tree.root.get_texture().get_image()
	if not img or img.get_size()!=Vector2i(720,1040):return false
	if OS.has_feature("web"):
		JavaScriptBridge.download_buffer(img.save_png_to_buffer(),FILES[index],"image/png")
	elif img.save_png(dir.path_join(FILES[index]))!=OK:return false
	print(dir.path_join(FILES[index]))
	return true
