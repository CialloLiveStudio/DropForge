extends SceneTree

const MAIN=preload("res://scenes/main.tscn")
const OUTPUT:="res://../target/showcase_v07"
const FILES:=[
	"01_art_deco_cabinet_overview.png",
	"02_stained_glass_combat_clash.png",
	"03_resonance_and_meteor_drop.png",
	"04_art_deco_upgrade_modal.png",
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
	var saved:=[false,false,false,false]
	for seed_value in 12:
		game.seed_value=seed_value
		game.restart()
		for frame in 24000:
			game.bridge.replay_step()
			var s:PackedFloat32Array=game.bridge.snapshot()
			var phase:=int(s[1])
			var index:=-1
			if not saved[0] and frame==95:index=0
			if phase==1 and not saved[3]:index=3
			if not saved[1] and phase==0 and int(s[2])==5 and int(s[12])>=12:
				for i in int(s[12]):
					var j:=53+9*int(s[11])+9*i
					var details:int=game.play.unit_details(s)+5*i
					if int(s[j+2])==9 and s[j]<625 and s[details+3]==0:index=1
			if not saved[2] and phase==0 and s[game.SURGE_TIME]>0:
				if s[game.MANUAL_DROP_READY]>0:game.bridge.request_manual_drop()
				for i in int(s[12]):
					var j:=53+9*int(s[11])+9*i
					if int(s[j+7]) in [1,2] and int(s[j+6]) in [8,9,10]:index=2
			if index>=0:
				game.refresh(true)
				saved[index]=await capture(tree,dir,index,frame)
				if saved.all(func(ok):return ok):
					tree.quit(0)
					return
			if phase==1:
				game.bridge.replay_choose()
				game.refresh(true)
			if phase>=2:break
	push_error("Incomplete showcase %s"%str(saved))
	tree.quit(1)

static func capture(tree:SceneTree,dir:String,index:int,frame:int)->bool:
	await tree.process_frame
	await RenderingServer.frame_post_draw
	var img:=tree.root.get_texture().get_image()
	if not img or img.get_size()!=Vector2i(960,540):
		push_error("Expected 960x540 framebuffer")
		return false
	if OS.has_feature("web"):
		JavaScriptBridge.download_buffer(img.save_png_to_buffer(),FILES[index],"image/png")
	elif img.save_png(dir.path_join(FILES[index]))!=OK:return false
	print("frame ",frame,"  ",FILES[index])
	return true
