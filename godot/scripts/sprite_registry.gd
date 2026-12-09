extends RefCounted

const ROOT := "res://assets/art_v30/"
# Indexed by Rust Archetype. Both ranged enemy classes share the bow artwork.
const IDS := ["unit_shield","unit_lancer","unit_striker","unit_archer","unit_frost_mage","unit_mortar","unit_cleric","unit_storm","hero_sniper","hero_berserker","hero_demolisher","hero_frost","hero_paladin","hero_alchemist","enemy_grunt","enemy_heavy","enemy_archer","enemy_hound","enemy_boss","enemy_archer","enemy_archer"]
const heights := [78.,75.,74.,74.,81.,74.,75.,81.,92.,89.,92.,91.,93.,90.,65.,72.,76.,72.,195.,76.,74.]
var frames:Array[SpriteFrames]=[]
var textures:Array[Texture2D]=[]

func _init()->void:
	var library:Dictionary={}
	for id:String in IDS:
		if not library.has(id):
			var bank:=SpriteFrames.new()
			bank.remove_animation(&"default")
			var split:=id.begins_with("hero_") or id=="enemy_boss"
			for action:String in (["walk","attack"] if split else ["sheet"]):
				var sheet:=load(ROOT+id+"_"+action+".png") as Texture2D
				var side:=sheet.get_height()
				assert(sheet.get_width()==4*side)
				bank.add_animation(action)
				for i in 4:
					var cell:=AtlasTexture.new()
					cell.atlas=sheet
					cell.region=Rect2(i*side,0,side,side)
					cell.filter_clip=true
					bank.add_frame(action,cell)
			library[id]=bank
		var bank:SpriteFrames=library[id]
		frames.append(bank)
		textures.append(bank.get_frame_texture(&"walk" if bank.has_animation(&"walk") else &"sheet",0))
