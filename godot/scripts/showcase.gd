extends SceneTree

const MAIN=preload("res://scenes/main.tscn")
const OUTPUT:="res://../target/showcase_v21"
const FILES:=[
	"01_painted_cabinet_overview.png",
	"02_animated_clash_closeup.png",
	"03_deep_strike_and_shatter.png",
	"04_flag5_boss_animated_ult.png",
]

func _initialize()->void:
	run.call_deferred()

func run()->void:
	if DisplayServer.get_name()=="headless":
		var runner:=ProjectSettings.globalize_path("res://../scripts/showcase_web.py")
		var output:Array=[]
		var code:=OS.execute("python",PackedStringArray([runner]),output,true)
		for item in output:print(item)
		quit(code)
		return
	var game=MAIN.instantiate()
	game.manual=true
	root.add_child(game)
	await replay(game)

static func replay(game:Node)->void:
	var tree:=game.get_tree()
	var dir:=ProjectSettings.globalize_path(OUTPUT).simplify_path()
	if not OS.has_feature("web") and DirAccess.make_dir_recursive_absolute(dir)!=OK:
		tree.quit(1)
		return
	var gallery:=preload("res://scripts/showcase_gallery.gd").new()
	gallery.host=game
	game.add_child(gallery)
	gallery.z_index=12
	for index in FILES.size():
		gallery.reset()
		game.play.death_frames.clear()
		game.bridge.showcase_scene([12,14,13,15][index])
		game.refresh(true)
		if index==3:
			for tick in 5:game.bridge.step(1.0/60,false,false,false,false,-1.0)
			game.refresh()
		if index==2:
			# Advance the real deep-strike fixture until a death is visible.
			for tick in 360:
				game.bridge.step(1.0/60,false,false,false,false,-1.0)
				game.refresh()
				var events:int=game.forge_offset(game.data)+5+6*int(game.data[12])
				var shattered:=false
				for i in int(game.data[events]):
					var e:=events+1+5*i
					if int(game.data[e])==3 and game.data[e+4]>=14:
						await gallery.shatter_detail(game.data[e+3])
						shattered=true
						break
				if shattered:break
			if not gallery.enlargement.visible:
				push_error("Deep strike replay did not reach a death")
				tree.quit(1)
				return
			game.bridge.showcase_scene(13)
			game.refresh(true)
		await gallery.present(index)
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
