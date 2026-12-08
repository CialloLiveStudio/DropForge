extends "res://scripts/forge_art.gd"

const SKILLS:=["穿界翠光","折跃闪斩","陨星裂震","晶棱永冻","琉璃穹盾","蚀刻毒域"]
const BEAM=preload("res://shaders/vfx_beam.gdshader")
const SLASH=preload("res://shaders/vfx_slash.gdshader")
const FIELD=preload("res://shaders/vfx_field.gdshader")
const GRAIN=preload("res://assets/vfx/noise_perlin.png")
const CELLS=preload("res://assets/vfx/noise_voronoi.png")
const ARC=preload("res://assets/vfx/vfx_slash_arc.png")
const RING=preload("res://assets/vfx/vfx_ring_mask.png")
const PER_CLASS:=6
var vignette:=ColorRect.new()
var pool:Array[ColorRect]=[]
var used:=PackedInt32Array([0,0,0,0,0,0])

func _ready()->void:
    vignette.position=Vector2(0,692)
    vignette.size=Vector2(720,308)
    vignette.mouse_filter=Control.MOUSE_FILTER_IGNORE
    var shade:=ShaderMaterial.new()
    shade.shader=preload("res://shaders/ultimate_vignette.gdshader")
    vignette.material=shade
    vignette.hide()
    add_child(vignette)
    for kind in 6:
        for slot in PER_CLASS:
            var node:=ColorRect.new()
            var mat:=ShaderMaterial.new()
            mat.shader=BEAM if kind==0 else SLASH if kind==1 else FIELD
            if kind<=1:mat.set_shader_parameter("grain",GRAIN)
            if kind==1:mat.set_shader_parameter("arc_mask",ARC)
            if kind>=2:
                mat.set_shader_parameter("kind",kind)
                mat.set_shader_parameter("cells",CELLS)
                mat.set_shader_parameter("ring_mask",RING)
            node.material=mat
            node.mouse_filter=Control.MOUSE_FILTER_IGNORE
            node.hide()
            add_child(node)
            pool.append(node)

func effect(kind:int,origin:float,target:float,r:float,t:float,warning:bool,impact:float)->void:
    if used[kind]>=PER_CLASS:return
    var node:=pool[kind*PER_CLASS+used[kind]]
    used[kind]+=1
    var center:=Vector2(target,917)
    var dimensions:=Vector2(r*2,108)
    if kind==0:
        dimensions=Vector2(maxf(35,696-origin),8 if warning else 25)
        center=Vector2(origin+dimensions.x/2,870)
    elif kind==1:
        dimensions=Vector2(clampf(r*2,80,300),60)
        center.y-=19
    elif kind==4:dimensions.y=r
    elif kind==2:dimensions.y=36
    node.position=center-dimensions/2
    node.size=dimensions
    node.show()
    var mat:ShaderMaterial=node.material
    mat.set_shader_parameter("age",t)
    mat.set_shader_parameter("phase",host.data[0]/60.0)
    mat.set_shader_parameter("warning",warning)
    if kind>=2:mat.set_shader_parameter("impact",impact)

func sync()->void:
    used.fill(0)
    var s:PackedFloat32Array=host.data
    var count:=int(s[12])
    var events:=forge_offset(s)+5+6*count
    vignette.hide()
    for i in int(s[events]):
        var fx:=events+1+5*i
        if int(s[fx])==4 and s[fx+4]<13.2:
            vignette.show()
            break
    var first:=53+9*int(s[11])
    var hits:int=host.play.unit_details(s)
    var detail:=hits+5*count
    for i in count:
        var n:=detail+7*i
        if s[n]>0 and s[n+3]>0:
            effect(int(s[n+1]),s[first+i*9],s[n+4],37,0.15,true,0)
    var tail:=detail+7*count
    for i in int(s[tail+3]):
        var n:=tail+4+8*i
        var impact:=0.0
        if int(s[n])==4:
            for j in count:
                if s[first+9*j+3]>0 and absf(s[first+9*j]-s[n+3])<=s[n+4]:
                    impact=maxf(impact,s[hits+j*5+3]/3.)
        var aim:=s[n+3]
        if int(s[n])==1 and int(s[n+7])>=0:
            aim=host.play.units[int(s[n+7])].position.x
        effect(int(s[n]),s[n+2],aim,s[n+4],1-s[n+5]/s[n+6],false,impact)
    for kind in 6:
        for j in range(used[kind],PER_CLASS):pool[kind*PER_CLASS+j].hide()
    queue_redraw()

func _draw()->void:
    var s:PackedFloat32Array=host.data
    var count:=int(s[12])
    var detail:int=host.play.unit_details(s)+5*count
    for i in count:
        var n:=detail+7*i
        if s[n]==0:continue
        var body:AnimatedSprite2D=host.play.units[i]
        var height:=body.sprite_frames.get_frame_texture(body.animation,body.frame).get_height()*body.scale.y*0.86
        var top:=body.position-Vector2(0,height+6)
        label(top.x-9,top.y,"★".repeat(int(s[n])),11,GOLD)
        box(top.x-11,top.y+4,22,2,INK)
        box(top.x-11,top.y+4,22*s[n+2]/100,2,GOLD)
        if s[n+3]>0:label(top.x-18,top.y-6,SKILLS[int(s[n+1])],10,GOLD)
        if s[n+5]!=0:
            var portrait:Texture2D=host.play.registry.textures[8+int(s[n+1])]
            var dims:=portrait.get_size()*40/portrait.get_height()
            draw_texture_rect(portrait,Rect2(top-dims/2-Vector2(0,28),dims),false)
            draw_arc(body.position-Vector2(0,12),19,0,TAU,32,GOLD,1.6)
