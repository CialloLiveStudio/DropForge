extends RefCounted

const ROOT := "res://assets/sprites_hd/"
var textures:Array[Texture2D]=[]
var heights:=PackedFloat32Array()

func _init()->void:
    var entries:Array=JSON.parse_string(FileAccess.get_file_as_string(ROOT+"manifest.json"))
    for spec:Dictionary in entries:
        var hd_id:String=spec.get("hd_id",spec.id)
        var path:=ROOT+hd_id+".png"
        var texture:Texture2D
        if ResourceLoader.exists(path):
            texture=ResourceLoader.load(path) as Texture2D
        if texture==null and FileAccess.file_exists(path):
            var image:=Image.load_from_file(path)
            if image and not image.is_empty():
                texture=ImageTexture.create_from_image(image)
        if texture==null:
            texture=load("res://assets/art_deco/"+spec.id+".png")
        textures.append(texture)
        var id:=heights.size()
        heights.append(186 if id==18 else clampf(spec.logical_height*3.2,108,126) if id>=8 and id<14 else clampf(spec.logical_height*3.1,74,88))
    heights.append(83)
