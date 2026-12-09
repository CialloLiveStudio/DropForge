extends SceneTree

const MAIN=preload("res://scenes/main.tscn")
const OUTPUT:="res://../target/showcase_v30"
const FILES:=[
	"01_edgerunner_cabinet_overview.png",
	"02_sandevistan_and_cyberpsychosis.png",
	"03_ice_breach_and_overdrive_stack.png",
	"04_cyberware_modal_and_adam_boss.png",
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
	for index in FILES.size():
		game.restart()
		game.bridge.showcase_scene(16+index)
		game.refresh(true)
		if index in [1,2]:
			for tick in (32 if index==1 else 10):
				game.advance_fx(1.0/60)
				var cues:int=game.bridge.step(1.0/60,false,false,false,false,-1.)
				game.cyber_cues(cues)
				game.refresh()
				if index==2 and game.cyber[11]>0 and game.glitch_left>0:break
			if (index==1 and game.cyber[5]!=5) or (index==2 and (game.cyber[11]<=0 or game.glitch_left<=0)):
				push_error("Showcase fixture missed its capture condition")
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
