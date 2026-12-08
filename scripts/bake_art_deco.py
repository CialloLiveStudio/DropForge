"""Bake DropForge cabinet art and seamless VFX masks with Pillow, NumPy and core geometry."""
from math import atan2, cos, exp, hypot, pi, sin
from pathlib import Path
import random
import re

from PIL import Image, ImageColor, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "godot/assets/art_deco"
FORGE = (ROOT / "rust/core/src/forge.rs").read_text()
BATTLE = (ROOT / "rust/core/src/battle.rs").read_text()
GAME = (ROOT / "rust/core/src/game.rs").read_text()
INK, VELVET, TEAL = "#071619", "#0F2A2F", "#225156"
GOLD, BRASS, GILT = "#D9B36C", "#8C6D38", "#FFD875"
MINT, IVORY, RED, FIRE = "#3DF5C8", "#F5F2E8", "#FF3B5C", "#FF8A3D"
JADE, RUBY = "#168578", "#8C263E"
S = 2


def declaration(source, name):
    return re.search(r"const " + name + r"\b[^=]*=\s*(.*?);", source, re.S)[1]


def vertices(name):
    return [(float(x), float(y)) for x, y in
            re.findall(r"vec2\(([\d.]+),\s*([\d.]+)\)", declaration(FORGE, name))]


def scalar(source, name):
    return float(declaration(source, name))


def project(p):
    # Read the screen transform used by the packed snapshot.
    x0, x1, right, left = map(float, re.search(
        r"([\d.]+) \+ \(x - ([\d.]+)\) \* if x > [\d.]+ \{ ([\d.]+) \} else \{ ([\d.]+) \}", GAME).groups())
    y0, y1, sy = map(float, re.search(r"([\d.]+) \+ \(y - ([\d.]+)\) \* ([\d.]+)", GAME).groups())
    return x0 + (p[0] - x1) * (right if p[0] > x1 else left) - 248, y0 + (p[1] - y1) * sy


def chamfer(x, y, w, h, c):
    return [(x+c,y),(x+w-c,y),(x+w,y+c),(x+w,y+h-c),(x+w-c,y+h),
            (x+c,y+h),(x,y+h-c),(x,y+c)]


def ring(x, y, rx, ry, n=8, phase=-pi/2):
    return [(x+rx*cos(phase+i*2*pi/n),y+ry*sin(phase+i*2*pi/n)) for i in range(n)]


def tint(a, b, t):
    return tuple(round(x+(y-x)*t) for x,y in zip(ImageColor.getrgb(a), ImageColor.getrgb(b)))


class Plate:
    def __init__(self, w, h, fill=(0,0,0,0)):
        self.im = Image.new("RGBA", (w*S,h*S), fill)
        self.d = ImageDraw.Draw(self.im)

    def points(self, pts):
        return [(round(x*S),round(y*S)) for x,y in pts]

    def line(self, pts, color, w=1):
        self.d.line(self.points(pts), fill=color, width=max(1,round(w*S)), joint="curve")

    def poly(self, pts, fill, edge=None, w=1):
        self.d.polygon(self.points(pts), fill=fill)
        if edge:
            self.line([*pts,pts[0]], edge,w)

    def oval(self,x,y,rx,ry,fill,edge=None,w=1):
        self.d.ellipse(self.points([(x-rx,y-ry),(x+rx,y+ry)]),fill=fill,outline=edge,width=max(1,round(w*S)))

    def arc(self,x,y,rx,ry,start,end,color,w=1):
        self.d.arc(self.points([(x-rx,y-ry),(x+rx,y+ry)]),start,end,fill=color,width=max(1,round(w*S)))

    def gem(self, pts, light, dark, edge=GOLD):
        x = sum(p[0] for p in pts)/len(pts)
        y = sum(p[1] for p in pts)/len(pts)
        for i,(a,b) in enumerate(zip(pts, pts[1:]+pts[:1])):
            brightness=(1-cos(atan2(a[1]-y,a[0]-x)-0.7))/2
            self.poly([a,b,(x,y)],tint(dark,light,brightness))
        self.line(pts+[pts[0]],edge,0.8)

    def finish(self,name,shadow=False):
        im=self.im
        if shadow:
            shade=Image.new("RGBA",im.size)
            shade.putalpha(im.getchannel("A").filter(ImageFilter.GaussianBlur(1.7*S)).point(lambda a:a*0.60))
            layer=Image.new("RGBA",im.size)
            layer.alpha_composite(shade,(S,2*S))
            layer.alpha_composite(im)
            im=layer
        im.resize((im.width//S,im.height//S),Image.Resampling.LANCZOS).save(DEST/(name+".png"))


def velvet(w,h):
    plate=Plate(w,h)
    rng=random.Random(170)
    data=[]
    for y in range(h*S):
        for x in range(w*S):
            r=hypot((x/(w*S)-0.51)*1.55,(y/(h*S)-0.32)*1.18)
            grain=rng.choice([-1,0,0,1])
            t=max(0,1-r)
            data.append((round(7+8*t)+grain,round(22+20*t)+grain,round(25+22*t)+grain,255))
    plate.im.putdata(data)
    return plate


def playfield():
    p=velvet(464,390)
    cx,cy=project((193,295))
    # Engraved sunburst, stepped fan and concentric guilloche.
    for n in range(49):
        a=pi+n*pi/48
        p.line([(cx+cos(a)*42,cy+sin(a)*42),(cx+cos(a)*352,cy+sin(a)*352)],"#35403A" if n%4==0 else "#203638",0.5)
    for r in [36,40,46,89,91,145,148,206,209]:
        p.arc(cx,cy,r,r*0.86,176,364,"#455044",0.65)
    # Enamel wings flank a vertical brass escutcheon below the mission bank.
    ex,ey=project((193,379))
    for sign in [-1,1]:
        for k in range(5):
            x=ex+sign*(56-k*7)
            y=ey-16+k*6
            feather=[(ex+sign*7,ey+k*1.4),(x,y),(x-sign*7,y+6),(ex+sign*9,ey+6+k)]
            p.poly(feather,"#254039","#706347",0.6)
    p.gem(ring(ex,ey+3,8,17,4),"#85734C","#203E3C",BRASS)
    p.poly(ring(ex,ey+2,3,9,4),TEAL)
    for k in range(16):
        x=cx+(k-7.5)*9
        p.line([(x,cy+8),(x,cy+22+abs(k-7.5)*1.8),(cx+(k-7.5)*17,cy+72),(cx+(k-7.5)*17,cy+89)],"#394939",0.6)
    for i,arrow in enumerate(vertices("CHEVRONS")):
        x,y=project(arrow)
        for d in [-1,1]:
            route=[(cx+(i-2)*15+d*10,315),(cx+(i-2)*15+d*10,302),
                   (x+d*18,y+25),(x+d*18,y-10)]
            p.line(route,"#071719",4)
            p.line(route,"#5B5742",0.8)
            p.oval(x+d*18,y-10,1.4,1.4,BRASS)
    walls=vertices("WALLS")+vertices("INLANE_GUIDES")+vertices("SPLITTER")
    shadow=Plate(464,390)
    for a,b in zip(walls[::2],walls[1::2]):
        shadow.line([(x+2,y+3) for x,y in (project(a),project(b))],(0,9,11,170),6)
    p.im.alpha_composite(shadow.im.filter(ImageFilter.GaussianBlur(2*S)))
    for a,b in zip(walls[::2],walls[1::2]):
        a,b=project(a),project(b)
        p.line([a,b],BRASS,4)
        p.line([a,b],INK,2.4)
        p.line([(x-0.7,y-0.6) for x,y in (a,b)],GOLD,0.8)
    p.gem([project(v) for v in vertices("SPLITTER")[::2]],GILT,JADE)
    wire=[vertices("RAMP")[0],*vertices("WIRE")]
    # Catmull-Rom centerline matches the guided flight in forge.rs.
    path=[]
    for i in range(len(wire)-1):
        a,b,c,d=(wire[max(0,i-1)],wire[i],wire[i+1],wire[min(len(wire)-1,i+2)])
        for k in range(21):
            t=k/20
            path.append(project(tuple(b[h]+0.5*((c[h]-a[h])*t+(2*a[h]-5*b[h]+4*c[h]-d[h])*t*t+
                                       (-a[h]+3*b[h]-3*c[h]+d[h])*t**3) for h in range(2))))
    for width,col in [(4,"#16282A"),(2.4,BRASS),(1,INK)]:
        p.line(path,col,width)
    p.line([project(v) for v in vertices("GATE")],BRASS,1.4)
    for lane in vertices("LANES"):
        x,y=project(lane)
        p.poly(chamfer(x-6,y-10,12,20,4),INK,BRASS,0.8)
    for k in range(9):
        x,y=project((392,438+k*4))
        p.line([(x-7,y+2),(x+7,y-2)],GOLD,0.8)
    # Fixed lamp sockets are mirrored by the surge marquee on the moving layer.
    for x in range(96,369,16):
        p.oval(x,10,1.6,1.6,BRASS,INK,0.6)
    p.finish("playfield_base")


def frame(name,w,h,glass=False):
    p=Plate(w,h)
    c=min(13,h//5)
    for inset,edge in [(1,BRASS),(3,GOLD),(5,"#5E543B")]:
        pts=chamfer(inset,inset,w-1-2*inset,h-1-2*inset,max(2,c-inset))
        if inset==1 and not glass:p.poly(pts,(8,20,24,216))
        p.line(pts+[pts[0]],edge,0.8)
    for x in [10,w-11]:
        for y in [9,h-10]:p.oval(x,y,1.6,1.6,BRASS,INK,0.5)
    if glass:
        for x,width in [(54,14),(79,3),(w-95,32)]:
            p.poly([(x,7),(x+width,7),(x-16,h*0.32),(x-width-16,h*0.32)],(245,242,232,9))
    p.finish(name)


def bridge():
    top=390
    w,h=624,150
    p=velvet(w,h)
    ground=scalar(BATTLE,"GROUND")-top
    for i in range(24):
        x=i*29-15
        roof=15+(i*37)%36
        p.poly([(x,ground),(x,roof+4),(x+6,roof+4),(x+9,roof-7),(x+12,roof),(x+18,roof),(x+18,ground)],"#193437")
        for j in range(3):p.line([(x+5+j*4,roof+10),(x+5+j*4,roof+22)],"#334543",0.6)
    for i in range(9):
        x=i*78-5
        p.arc(x,ground-6,40,56,180,360,"#334745",4)
        p.arc(x,ground-6,36,52,180,360,"#223A3B",2)
        for side in [-1,1]:
            foot=x+side*37
            p.poly([(foot-3,ground),(foot-3,ground-26),(foot,ground-40),
                    (foot+3,ground-26),(foot+3,ground)],"#22393B","#34433E",0.6)
        for a in range(205,339,18):
            t=a*pi/180
            p.line([(x+37*cos(t),ground-6+53*sin(t)),(x+41*cos(t),ground-6+58*sin(t))],"#435048",1)
    p.poly([(0,ground-11),(w,ground-11),(w,h),(0,h)],"#263436")
    rng=random.Random(220)
    for _ in range(130):
        x=rng.randrange(w);y=ground-9+rng.randrange(24)
        p.line([(x,y),(x+6,y-1),(x+14,y+1)],"#3D4743",0.5)
    for y,col,n in [(ground-12,BRASS,1),(ground+9,INK,4),(ground+12,GOLD,1),(ground+17,INK,6)]:
        p.line([(0,y),(w,y)],col,n)
    for i in range(12):
        x=i*58
        p.arc(x,ground+55,24,34,180,360,BRASS,2)
    gx=scalar(BATTLE,"CAMP")-168
    p.poly(chamfer(gx-23,ground-28,46,28,3),INK,BRASS)
    for dx in [-17,0,17]:
        x=gx+dx; y=ground-(52 if dx==0 else 39)
        p.poly([(x-7,ground),(x-7,y+8),(x-4,y+6),(x,y-6),(x+4,y+6),(x+7,y+8),(x+7,ground)],INK,BRASS)
        p.poly([(x-7,ground),(x-4,y+12),(x,y+7),(x,ground)],"#3D453B")
        p.line([(x-4,ground-3),(x-4,y+12),(x,y+7)],GOLD)
        p.poly(ring(x,y+16,2,6,4),MINT)
    p.arc(gx,ground,8,17,180,360,GOLD,2)
    p.finish("trench_bridge_bg")


def hardware():
    for i,name in enumerate(["flipper_left","flipper_right","flipper_upper","diverter_gate"]):
        # The axis goes from x=8 to x=8+length. The renderer projects it per pose.
        lengths=[float(n) for n in re.findall(r"[\d.]+",declaration(FORGE,"LENGTH"))]
        length=lengths[i] if i<3 else float(re.findall(r"[\d.]+",declaration(FORGE,"GATE_ARM"))[0])
        r=scalar(FORGE,"FLIP_RADIUS") if i<3 else 2
        p=Plate(round(length)+17,20)
        tip=8+length
        pts=[(pivot+r*cos((start+k/12)*pi),10+r*sin((start+k/12)*pi))
             for pivot,start in [(tip,-0.5),(8,0.5)] for k in range(13)]
        p.poly(pts,INK,BRASS)
        p.gem([(6,9),(10,10-r+1),(tip-1,10-r+1),(tip+2,9),(tip-2,11),(8,11)],IVORY,"#8A9691")
        p.line([(7,10+r-1.5),(tip,10+r-1.5)],MINT if i!=1 else RED,2)
        p.line([(9,9),(tip-4,8)],GOLD)
        p.oval(8,10,r*0.65,r*0.65,BRASS,GILT)
        p.finish(name,True)
    for i in range(12):
        variant=i%3
        color=[MINT,IVORY,FIRE,GOLD,FIRE,MINT,GOLD,IVORY,MINT,MINT,RED,MINT][i]
        p=Plate(64,64)
        if i<6:
            n=[8,6,10][variant]
            p.poly(ring(32,32,26,26,n),INK,BRASS,2.2)
            p.gem(ring(32,31,22,22,n),color,JADE if i%3!=2 else BRASS)
            p.poly(ring(32,31,12,12,n),VELVET,GOLD)
            if i<3:
                for k in range(variant+3):
                    a=k*2*pi/(variant+3)
                    p.poly(ring(32+6*cos(a),31+6*sin(a),3,4,4),color)
            else:
                for k in range(variant+1):
                    y=29+k*5
                    p.line([(23,y+3),(32,y-4),(41,y+3)],color,2)
        elif i<9:
            pts=[(5,12),(13,8),(59,46),(56,55),(48,57),(4,22)]
            p.poly(pts,INK,BRASS,2)
            p.gem([(10,16),(13,13),(54,47),(51,52)],color,JADE)
            for k in range(variant+1):p.oval(24+k*7,26+k*6,2,2,IVORY)
        else:
            # Left/right sling assets are generated separately from their exact vertices below.
            p.gem([(6,4),(19,42-variant*5),(58,58)],color,JADE)
        p.finish(f"module_{i:02d}",True)
    tris=vertices("SLINGS")
    for side,tri in enumerate([tris[:3],tris[3:]]):
        for v in range(3):
            pts=[project((x,y-(6*v if j==1 else 0))) for j,(x,y) in enumerate(tri)]
            x0=min(x for x,y in pts);y0=min(y for x,y in pts)
            pts=[(x-x0+3,y-y0+3) for x,y in pts]
            p=Plate(int(max(x for x,y in pts))+6,int(max(y for x,y in pts))+6)
            p.gem(pts,[MINT,FIRE,IVORY][v],JADE if v!=1 else RUBY)
            a,b,c=pts
            p.line([((3*a[0]+c[0])/4,(3*a[1]+c[1])/4),b,((a[0]+3*c[0])/4,(a[1]+3*c[1])/4)],GOLD,1.5)
            p.finish(f"sling_{side}_{v}",True)
    for name,n,color in [("drop_pod",12,MINT),("magnet_disc",10,GOLD),("center_post",8,GILT),("lock",8,RED)]:
        p=Plate(64,64)
        p.gem(ring(32,32,27,27,n),color,BRASS)
        p.poly(ring(32,32,20,20,n),INK,GOLD,1.5)
        p.poly(ring(32,32,13,13,n),VELVET,JADE,1.5)
        if name=="drop_pod":
            for k in range(4):
                a=k*pi/2
                p.line([(32+18*cos(a),32+18*sin(a)),(32+9*cos(a),32+9*sin(a))],MINT,2)
        else:p.gem(ring(32,32,9,9,4),color,JADE)
        p.finish(name,True)
    p=Plate(48,48)
    for k in range(4):
        a=k*pi/2
        pts=[(24+x*cos(a)-y*sin(a),24+x*sin(a)+y*cos(a)) for x,y in [(0,0),(3,-5),(19,-9),(15,0),(6,3)]]
        p.gem(pts,IVORY,JADE)
    p.oval(24,24,3,3,GILT,BRASS)
    p.finish("windmill",True)
    p=Plate(26,30)
    p.gem([(4,22),(9,8),(19,3),(21,14),(12,24)],MINT,JADE)
    p.line([(7,21),(16,10)],IVORY,2)
    p.finish("kickback",True)
    for name,c,d in [("chevron_lit",GILT,BRASS),("chevron_idle","#56817A","#203B3D")]:
        p=Plate(44,26)
        p.poly([(2,18),(22,3),(42,18),(37,22),(22,14),(7,22)],INK,d)
        p.gem([(3,18),(22,4),(41,18),(37,21),(22,13),(7,21)],c,d,c)
        for v in [[(12,13),(16,14),(14,18)],[(32,13),(28,14),(30,18)],[(22,5),(22,13)]]:
            p.line(v,d,0.8)
        p.line([(11,22),(22,16),(33,22)],c)
        p.finish(name,True)


def orbs():
    for i,c in enumerate([IVORY,MINT,"#B5B2FB",GILT]):
        p=Plate(32,32)
        p.oval(16,16,15,15,INK,BRASS)
        for r in range(28,0,-1):
            t=1-r/28
            p.oval(16-4*t,16-5*t,r/2,r/2,tint("#21373E",c,t**0.65))
        p.arc(16,16,12,12,205,284,IVORY,2)
        p.arc(16,16,12,12,14,71,c,1.6)
        p.finish(f"ball_t{i+1}")
    for name,color in [("glow_emerald",MINT),("glow_crimson",RED),("glow_gold",GILT),("ball_shadow",INK)]:
        p=Plate(64,64)
        rgb=ImageColor.getrgb(color)
        for r in range(64,0,-1):
            p.oval(32,32,r/2,r/2,(*rgb,round(200*(exp(-4*(r/64)**2)-exp(-4)))))
        p.finish(name)


def characters():
    for name in ["ally_cloak","ally_archer","ally_guard",*[f"hero_t{i}" for i in range(1,5)],"enemy_process","enemy_archer","enemy_elite","siege_troll"]:
        ally=name.startswith(("ally","hero"));hero=name.startswith("hero")
        p=Plate(40,44)
        if ally:
            p.gem([(19,12),(24,17),(23,33),(11,36),(5 if hero else 9,35),(13,24)],MINT,JADE)
            p.gem([(17,21),(23,18),(27,27),(24,35),(17,32)],IVORY,"#687B70")
            p.poly([(16,12),(21,8),(27,14),(30,16),(24,19),(17,18)],IVORY,GOLD,0.8)
            p.line([(22,15),(27,15)],JADE,2)
            p.line([(15,34),(13,38),(10,38)],BRASS,2)
            p.line([(21,34),(24,38),(27,38)],IVORY,2)
            if hero:
                p.poly([(15,12),(13,5),(18,8),(21,2),(24,8),(28,5),(26,12)],GILT,BRASS)
                for j in range(int(name[-1])):p.oval(16+j*3,10,0.8,1,MINT)
            if name=="ally_archer":
                p.arc(23,21,10,11,-85,85,GOLD,2)
                p.line([(25,11),(25,32)],IVORY)
            elif name=="ally_guard":p.gem([(22,21),(30,19),(32,28),(26,35),(22,30)],IVORY,JADE)
            else:
                p.line([(23,28),(35,16)],GOLD,2)
                p.poly([(28,22),(34,14),(37,12),(34,19)],IVORY)
        else:
            bulky=name in ["enemy_elite","siege_troll"]
            body=[(5,22),(11,13),(9,5 if bulky else 10),(18,12),(24,7),(30,14),(34,27),(28,32),(30,38),(23,36),(17,30),(12,35),(5,34),(11,27)]
            p.gem(body,"#683442",INK,RED)
            p.gem([(7,22),(15,16),(22,23),(15,28)],FIRE,RUBY,RED)
            p.line([(7,22),(13,21)],GILT,2)
            p.line([(18,12),(21,18),(18,20)],RED,1.3)
            if bulky:
                p.gem([(21,14),(27,2),(30,13),(33,18)],RED,RUBY,GOLD)
                p.gem([(7,30),(3,25),(1,29),(4,36)],FIRE,RUBY)
            if name=="enemy_archer":p.arc(10,23,9,10,90,270,FIRE,2)
        p.finish(name,True)
    for name,c in [("slash_emerald",MINT),("slash_crimson",RED)]:
        p=Plate(44,32)
        p.poly([(3,28),(12,17),(22,10),(39,4),(29,9),(19,17),(11,21)],c)
        p.line([(12,18),(23,10),(39,4)],IVORY,1)
        p.finish(name)
    p=Plate(32,8)
    p.poly([(1,5),(23,3),(22,1),(31,4),(23,7),(24,5)],IVORY)
    p.finish("arrow")


def inlays():
    p=Plate(18,12)
    p.gem([(1,8),(9,1),(17,8),(16,11),(9,6),(2,11)],GILT,GOLD,IVORY)
    p.finish("plunger_chevron")
    for rank in range(1,4):
        p=Plate(12*rank,12)
        for i in range(rank):
            pts=[(6+12*i+(5.4 if k%2==0 else 2.6)*cos(k*pi/5-pi/2),
                  6+(5.4 if k%2==0 else 2.6)*sin(k*pi/5-pi/2)) for k in range(10)]
            p.gem(pts,GILT,GOLD,IVORY)
        p.finish(f"crown_{rank}")
    p=Plate(128,8)
    p.poly([(0,4),(30,2),(54,4),(72,1),(99,3),(127,2),(127,5),(96,5),(73,4),(56,7),(28,5),(0,6)],IVORY)
    p.finish("rift")
    p=Plate(24,24)
    p.poly(chamfer(2,3,19,17,3),INK,BRASS,1.5)
    p.poly([(4,8),(11,5),(19,8),(12,11)],BRASS,GOLD)
    p.poly([(4,9),(11,12),(11,18),(4,15)],TEAL,BRASS)
    p.poly([(13,12),(19,9),(19,16),(13,18)],JADE,BRASS)
    p.finish("supply_crate",True)
    p=Plate(84,86)
    for k in range(3):
        edge=[(14+42*sin(pi*t/40)-k*5,4+t*1.9) for t in range(41)]
        p.line(edge,(61,245,200,200-55*k),2 if k==0 else 1)
    for k in range(5):
        y=18+k*12
        x=22+14*sin(k*pi/4)
        p.poly([(x,y),(x+8,y+1),(x,y+3)],(245,242,232,150))
    p.finish("surge_wave")
    # A stepped palmette, matching the engraved fans on the playfield.
    p=Plate(62,85)
    for side in [-1,1]:
        for k in range(6):
            x=31+side*(3+4*k)
            y=4+4*k
            p.gem([(31,72),(x,y),(x+3*side,y+9),(x+2*side,47+k*2)],"#5A7669","#183235",BRASS)
    p.gem([(31,10),(36,35),(31,60),(26,35)],GOLD,BRASS)
    for y,w in [(71,17),(75,13),(79,9)]:p.line([(31-w,y),(31+w,y)],BRASS,1)
    p.finish("palmette")


def roster():
    # Width, waist and shoulder span determine each cut-metal chassis.
    specs = [
        ("unit_shield",12,17,"shield"), ("unit_lancer",6,9,"pike"),
        ("unit_striker",8,12,"sabre"), ("unit_archer",6,10,"bow"),
        ("unit_frost_mage",5,13,"crystal"), ("unit_mortar",15,13,"tube"),
        ("unit_cleric",5,8,"halo"), ("unit_storm",7,14,"fork"),
        ("hero_sniper",7,12,"rail"), ("hero_berserker",6,17,"blades"),
        ("hero_demolisher",16,22,"hammer"), ("hero_frost",4,17,"shards"),
        ("hero_paladin",13,18,"tower"), ("hero_alchemist",9,12,"flask"),
        ("enemy_berserker",9,16,"axes"),
    ]
    for name,waist,shoulder,weapon in specs:
        p=Plate(84,64)
        cx=35
        hero=name.startswith("hero")
        color=RED if weapon=="axes" else "#90d7ef" if weapon in ("crystal","shards") else MINT
        metal=GILT if hero else BRASS
        body_y=34 if weapon in ("rail","tube") else 23
        floating=weapon in ("halo","fork","crystal","shards")
        for side in [-1,1]:
            x=cx+side*waist
            if floating:
                p.gem([(x,39),(x+side*5,46),(cx+side*4,61)],color,TEAL)
            else:
                p.gem([(x-4,40),(x+4,40),(x+side*4+4,57),(x+side*6+4,61),(x+side*4-6,61)],metal,TEAL)
        p.gem([(cx-shoulder,body_y),(cx-3,body_y-5),(cx+shoulder,body_y+2),
               (cx+waist,46),(cx-waist,46)],metal if hero else JADE,TEAL)
        p.gem([(cx-7,body_y-12),(cx+1,body_y-18),(cx+9,body_y-10),
               (cx+6,body_y-2),(cx-5,body_y-3)],IVORY,TEAL)
        p.line([(cx+1,body_y-9),(cx+8,body_y-10)],color,2)
        if weapon in ("shield","tower"):
            h=4 if hero else 20
            p.gem([(46,h),(63,h+6),(64,46),(53,60),(43,48)],metal,JADE)
            p.line([(53,h+7),(54,51)],IVORY,2)
            if hero:p.gem([(25,15),(19,2),(30,7),(34,14)],MINT,JADE)
        elif weapon in ("pike","sabre","blades","axes"):
            if weapon=="pike":
                p.line([(8,48),(73,20)],metal,3)
                p.gem([(61,21),(82,15),(66,28)],IVORY,TEAL)
            else:
                for sign in ([-1,1] if weapon!="sabre" else [1]):
                    pts=[(cx+sign*x,y) for x,y in [(9,40),(17,26),(32,8),(27,27),(17,36)]]
                    if weapon=="axes":pts[2:3]=[(cx+sign*35,18),(cx+sign*36,34)]
                    p.gem(pts,IVORY,color)
        elif weapon=="bow":
            p.arc(47,31,15,23,-90,90,metal,4)
            p.line([(47,8),(42,32),(47,54)],color)
            p.line([(40,32),(75,28)],IVORY,2)
        elif weapon in ("rail","tube"):
            if weapon=="rail":
                p.gem([(23,37),(39,30),(81,28),(80,34),(45,38),(29,45)],IVORY,TEAL)
                p.line([(43,28),(79,26)],color,2)
                p.poly(chamfer(43,22,12,5,1),metal)
            else:
                p.gem([(26,45),(50,9),(63,19),(39,51)],metal,TEAL)
                p.gem([(48,9),(54,6),(66,15),(63,21)],IVORY,INK)
                p.oval(27,53,13,8,TEAL,metal,2)
        elif weapon in ("fork","halo","shards","crystal"):
            p.line([(52,53),(57,21)],metal,2)
            if weapon=="halo":
                p.oval(34,6,14,4,None,GILT,2)
                for sign in [-1,1]:
                    p.gem([(cx+sign*5,32),(cx+sign*24,14),(cx+sign*19,33)],IVORY,metal)
                p.line([(50,20),(64,20)],IVORY,3)
            elif weapon=="fork":
                p.line([(46,8),(49,22),(56,28),(64,18),(68,5)],color,3)
                p.line([(56,27),(56,9)],IVORY,2)
            else:
                for x,y in ([(57,14),(13,30),(69,36),(18,10)] if hero else [(57,14)]):
                    p.gem([(x,y-10),(x+5,y),(x,y+11),(x-5,y)],IVORY,"#3877af")
        elif weapon=="hammer":
            p.line([(22,51),(61,19)],metal,5)
            p.gem([(52,5),(73,16),(68,31),(46,20)],GILT,TEAL)
            p.gem(chamfer(12,20,15,15,3),IVORY,JADE)
        elif weapon=="flask":
            for x,y,r in [(18,28,9),(57,34,8),(34,5,4)]:
                p.poly([(x-3,y-12),(x+3,y-12),(x+3,y-6),(x+r,y+4),(x+r-3,y+8),(x-r,y+7),(x-3,y-6)],"#6fb94f",IVORY)
            p.line([(15,24),(13,12),(29,12),(30,18)],metal,3)
        p.finish(name)
        path=DEST/(name+".png")
        with Image.open(path) as image:
            cropped=image.crop(image.getchannel("A").getbbox())
        cropped.save(path)


def vfx_textures():
    import numpy as np
    dest=DEST.parent/"vfx"
    dest.mkdir(exist_ok=True)
    y,x=np.mgrid[0:128,0:128]/128.
    rng=np.random.default_rng(19)
    def save(name,value):
        Image.fromarray(np.uint8(np.clip(value,0,1)*255)).save(dest/(name+".png"))
    noise=0.
    for size,weight in [(4,.55),(8,.3),(16,.15)]:
        angles=rng.uniform(0,2*pi,(size,size))
        ix,iy=(x*size).astype(int),(y*size).astype(int)
        fx,fy=x*size-ix,y*size-iy
        def fade(t):return t**3*(t*(6*t-15)+10)
        for dx,dy in [(0,0),(1,0),(0,1),(1,1)]:
            angle=angles[(iy+dy)%size,(ix+dx)%size]
            dot=np.cos(angle)*(fx-dx)+np.sin(angle)*(fy-dy)
            noise+=weight*dot*(fade(fx) if dx else 1-fade(fx))*(fade(fy) if dy else 1-fade(fy))
    save("noise_perlin",0.5+noise)
    distances=[]
    for cy in range(6):
        for cx in range(6):
            sx,sy=(np.array([cx,cy])+rng.uniform(.12,.88,2))/6
            distances.append(np.hypot((x-sx+.5)%1-.5,(y-sy+.5)%1-.5))
    nearest=np.partition(distances,1,axis=0)
    save("noise_voronoi",np.minimum(1,(nearest[1]-nearest[0])*15))
    radius=np.hypot((x-.5)*2,(y-.5)*2)
    save("vfx_ring_mask",np.exp(-((radius-.77)/.095)**2))
    save("vfx_slash_arc",np.exp(-((y-.18-.62*(1-x)**2)/(.014+.05*np.sin(pi*x)))**2)*np.sin(pi*x)**.6)


def main():
    DEST.mkdir(parents=True,exist_ok=True)
    playfield()
    frame("cabinet_frame_glass",464,390,True)
    frame("hud_panel",159,538)
    frame("upgrade_card",162,130)
    frame("upgrade_panel",534,205)
    bridge()
    hardware()
    orbs()
    characters()
    inlays()
    roster()
    vfx_textures()
    print(f"Baked {len(list(DEST.glob('*.png')))} PNGs into {DEST}")


if __name__ == "__main__":
    main()

