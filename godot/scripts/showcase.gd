extends SceneTree

const MAIN=preload("res://scenes/main.tscn")
const OUTPUT:="res://../target/showcase_v10"
const FILES:=[
	"01_side_by_side_overview.png",
	"02_wall_strike_and_crystal_shatter.png",
	"03_open_card_forge_and_big_ult.png",
	"04_flag5_boss_duel_and_upgrade.png",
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
		game.bridge.showcase_scene(index+8)
		game.refresh(true)
		gallery.present(index)
		if not await capture(tree,dir,index,int(game.data[0])):
			tree.quit(1)
			return
	tree.quit(0)

static func capture(tree:SceneTree,dir:String,index:int,frame:int)->bool:
	await tree.process_frame
	await RenderingServer.frame_post_draw
	var img:=tree.root.get_texture().get_image()
	if not img or img.get_size()!=Vector2i(1280,720):
		push_error("Expected 1280x720 framebuffer")
		return false
	if OS.has_feature("web"):
		JavaScriptBridge.download_buffer(img.save_png_to_buffer(),FILES[index],"image/png")
	elif img.save_png(dir.path_join(FILES[index]))!=OK:return false
	print("frame ",frame,"  ",FILES[index])
	return true
