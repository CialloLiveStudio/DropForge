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
        heights.append(198 if id==18 else clampf(spec.logical_height*3,115,128) if id>=8 and id<14 else clampf(spec.logical_height*2.5,58,72))

func apply(body:Sprite2D,id:int,rank:float)->void:
    body.texture=textures[id]
    body.texture_filter=CanvasItem.TEXTURE_FILTER_LINEAR
    body.offset=Vector2(0,-body.texture.get_height()*0.5)
    body.scale=Vector2.ONE*heights[id]*rank/body.texture.get_height()
