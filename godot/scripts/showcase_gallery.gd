extends "res://scripts/forge_art.gd"

const NAMES_ROSTER:=["重盾卫","长枪兵","突击步兵","光棱弓手","冰霜法师","迫击炮兵","圣光修复体","链电术士","神射·长管轨狙","狂战·双刃影舞","爆破·重锤机傀","冰霜·浮游术士","圣光·塔盾重骑","剧毒·炼金使"]
const SKILLS_EN:=["RAIL BEAM","JAUNT SLASH","SEISMIC SLAM","FROST FIELD","AEGIS DOME","VENOM FIELD"]
var exhibit:=0
var samples:Array[ColorRect]=[]

func present(index:int)->void:
    exhibit=index
    if samples.is_empty():
        for i in 6:
            var rect:=ColorRect.new()
            rect.mouse_filter=Control.MOUSE_FILTER_IGNORE
            samples.append(rect)
            add_child(rect)
    for i in 6:
        var rect:=samples[i]
        rect.visible=index==2
        if rect.visible:
            var mat:ShaderMaterial=host.combat_fx.pool[i*host.combat_fx.PER_CLASS].material.duplicate()
            mat.set_shader_parameter("age",0.44)
            rect.material=mat
            rect.position=Vector2(180+204*(i%3),127+130*(i/3))
            rect.size=Vector2(180,60)
    queue_redraw()

func _draw()->void:
    if exhibit==0 or exhibit==3:
        var title:="HELD CRADLE   /   CENTER SPLITTER" if exhibit==0 else "SIEGE TROLL   /   FRONTLINE CONTACT"
        box(252,390,430,25,INK)
        label(267,408,title,14,GOLD)
        return
    box(161,12,638,374,INK)
    box(175,66,610,1,BRASS)
    label(180,51,"FIELD ROSTER" if exhibit==1 else "ULTIMATE SIGNATURES",29,PAPER)
    label(685,49,"FORGE   /   09",12,GOLD)
    if exhibit==2:
        for i in 6:
            label(185+(i%3)*204,110+(i/3)*130,SKILLS_EN[i],14,GOLD)
        return
    var registry=host.play.registry
    for i in 14:
        var hero:=i>=8
        var x:=218+(i-8)*100 if hero else 208+i*77
        var y:=185 if hero else 326
        var h:=87 if hero else 55
        var tex2:Texture2D=registry.textures[i]
        var width:=minf(92 if hero else 68,h*tex2.get_width()/float(tex2.get_height()))
        var sz:=tex2.get_size()*(width/tex2.get_width())
        draw_texture_rect(tex2,Rect2(Vector2(x-sz.x/2,y-sz.y),sz),false)
        draw_string(FONT,Vector2(x-(48 if hero else 37),y+24),NAMES_ROSTER[i],HORIZONTAL_ALIGNMENT_CENTER,96 if hero else 74,12,MINT if hero else GOLD)
    box(175,236,610,1,BRASS)
