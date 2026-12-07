extends Node2D

const FONT = preload("res://assets/DropForgeSansSC.ttf")
const INK := Color("#0a111e")
const PANEL := Color("#121c2b")
const EDGE := Color("#34465c")
const TEXT := Color("#e9f1f5")
const MUTED := Color("#a4b8cb")
const GOLD := Color("#ffce79")
const ICE := Color("#76e9e1")
const ROSE := Color("#ff837c")
const GREEN := Color("#adf56a")
const TRAITS := ["anvil", "blade", "bow", "bomb", "venom"]
const COLORS := {
	"Anvil": Color("#9cb9df"), "Blade": Color("#ff6681"), "Bow": Color("#65e5a0"),
	"Bomb": Color("#ffa855"), "Venom": GREEN, "Spring": Color("#f67ded"),
	"Splitter": ICE, "Ramp": GOLD
}
const BOARD_TOP := 27.0
const BOARD_EXIT := 223.0
const PORTS := ["LeftCenter", "Center", "RightCenter"]
const PORT_X := [200, 320, 440]
const ENEMY_LABELS := {"Goblin": "哥布林", "ShieldGuard": "重盾守卫", "Archer": "弓手",
	"Rusher": "突袭者", "SiegeTroll": "攻城巨魔"}

var state: Dictionary = {}
var preview: Dictionary = {}
var trails: Dictionary = {}
var effects: Array[Dictionary] = []
var test_tick := -1
var selected_piece := -1

func box(x: float, y: float, width: float, height: float, color: Color, filled := true) -> void:
	draw_rect(Rect2(x, y, width, height), color, filled)

func label(at: Vector2, value: String, size := 10, color := TEXT) -> void:
	draw_string(FONT, at.round(), value, HORIZONTAL_ALIGNMENT_LEFT, -1, size, color)

func centered(at: Vector2, value: String, size := 10, color := TEXT) -> void:
	var width := FONT.get_string_size(value, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	label(at - Vector2(width * 0.5, 0), value, size, color)

func poly(points: Array, color: Color) -> void:
	draw_colored_polygon(PackedVector2Array(points), color)

func point(data: Dictionary) -> Vector2:
	return Vector2(data.x, data.y)

func board_point(p: Vector2) -> Vector2:
	if p.y < BOARD_EXIT:
		p.y = lerpf(BOARD_TOP,BOARD_EXIT,p.y/BOARD_EXIT)
	return p

func board_y(y: float) -> float:
	return inverse_lerp(BOARD_TOP,BOARD_EXIT,y)*BOARD_EXIT

func kind_name(kind: Variant) -> String:
	if kind is String:
		return kind
	if kind.has("Peg"):
		return kind.Peg
	return "Ramp"

func draw_icon(kind: Variant, p: Vector2, scale_factor := 1.0) -> void:
	var name_key := kind_name(kind)
	var color: Color = COLORS[name_key]
	draw_set_transform(p.round(), 0.0, Vector2.ONE * scale_factor)
	match name_key:
		"Anvil":
			poly([Vector2(-8,-7), Vector2(8,-7), Vector2(8,2), Vector2(0,9), Vector2(-8,2)], color)
			poly([Vector2(-5,-4), Vector2(5,-4), Vector2(5,1), Vector2(0,6), Vector2(-5,1)], Color("#527294"))
			box(-1,-5,2,9,TEXT)
		"Blade":
			poly([Vector2(-6,5), Vector2(-3,-2), Vector2(8,-9), Vector2(5,2), Vector2(0,6)], color)
			draw_line(Vector2(-4,3), Vector2(6,-6), TEXT, 1)
			draw_line(Vector2(-7,0), Vector2(1,8), Color("#ffbb8b"), 2)
		"Bow":
			draw_arc(Vector2(-4,0), 9, -1.18, 1.18, 14, color, 2)
			draw_line(Vector2(-0.5,-8), Vector2(-0.5,8), TEXT, 1)
			draw_line(Vector2(-7,1), Vector2(8,1), GOLD, 1)
			poly([Vector2(5,-2),Vector2(9,1),Vector2(5,4)], GOLD)
		"Bomb":
			draw_circle(Vector2(-1,2), 6, color)
			draw_circle(Vector2(-1,2), 4, Color("#703f36"))
			draw_line(Vector2(1,-3), Vector2(5,-7), color, 2)
			draw_line(Vector2(3,-7), Vector2(9,-7), GOLD, 1)
			draw_line(Vector2(6,-10), Vector2(6,-4), GOLD, 1)
		"Venom":
			poly([Vector2(-3,-8),Vector2(3,-8),Vector2(3,-1),Vector2(7,5),
				Vector2(4,8),Vector2(-4,8),Vector2(-7,5),Vector2(-3,-1)], color)
			box(-4,-9,8,2,TEXT)
			draw_circle(Vector2(2,3), 2, Color("#447c41"))
		"Ramp":
			var tilt := 1 if kind.Ramp == "Right" else -1
			var a := Vector2(-12 * tilt,-5)
			var b := Vector2(12 * tilt,5)
			draw_line(a, b, Color("#614733"), 8)
			draw_line(a, b, color, 5)
			draw_line(a + Vector2(0,-1), b + Vector2(0,-1), TEXT, 1)
			poly([b+Vector2(2*tilt,1),b+Vector2(-4*tilt,3),b+Vector2(-1*tilt,-4)], ICE)
		"Spring":
			draw_circle(Vector2.ZERO, 10, color)
			draw_circle(Vector2.ZERO, 7, Color("#421f49"))
			draw_polyline(PackedVector2Array([Vector2(-5,3),Vector2(-3,-3),Vector2(0,3),
				Vector2(2,-3),Vector2(5,3)]), GOLD, 1.5)
		"Splitter":
			poly([Vector2(-12,7), Vector2(0,-8), Vector2(12,7)], color)
			poly([Vector2(-8,5), Vector2(0,-5), Vector2(0,5)], Color("#197d90"))
			draw_line(Vector2(0,-6), Vector2(0,1), TEXT, 2)
			draw_line(Vector2(0,1), Vector2(-6,6), TEXT, 1)
			draw_line(Vector2(0,1), Vector2(6,6), TEXT, 1)
	draw_set_transform(Vector2.ZERO)

func draw_board() -> void:
	box(0,0,640,360,INK)
	box(0,26,640,197,Color("#111d2b"))
	box(48,26,544,197,Color("#142235"))
	for x in range(48,593,12):
		for y in range(12,219,12):
			box(x,roundf(board_point(Vector2(x,y)).y),1,1,Color("#32475d") if x % 48 == 0 else Color("#23374d"))
	for x in [47,592]:
		box(x,26,2,186,EDGE)
		for y in range(38,209,28):
			box(x-2,y,6,2,Color("#53677c"))
	for i in 3:
		var x: float = PORT_X[i]
		var active: bool = state.port == PORTS[i]
		var color := ICE if active else EDGE
		box(x-14,27,28,3,color)
		draw_line(Vector2(x-14,18),Vector2(x-14,29),color,2)
		draw_line(Vector2(x+14,18),Vector2(x+14,29),color,2)
		poly([Vector2(x-4,31),Vector2(x+4,31),Vector2(x,36)],color)
	for piece in state.pieces:
		var p := board_point(point(piece.at))
		draw_circle(p + Vector2(0,2), 13, Color("#0b1523"))
		draw_arc(p, 13, 0, TAU, 20, GOLD if int(piece.id) == selected_piece else EDGE, 1)
		draw_icon(piece.kind,p)

func draw_field() -> void:
	var zones := [ICE, GOLD, ROSE]
	var bounds := [0, 220, 420, 640]
	var titles := ["左·后排安全区", "中·前线交战区", "右·敌后突袭区"]
	box(0,223,640,100,Color("#192734"))
	for i in 3:
		var x: int = bounds[i]
		var width: int = bounds[i+1] - x
		var center := x + width * 0.5
		var color: Color = zones[i]
		box(x,223,width,2,Color(color,0.42))
		box(x,225,width,98,Color(color,0.035))
		centered(Vector2(center,239),titles[i],10,color)
		for offset in [-46,46]:
			var p := Vector2(center+offset,233)
			draw_polyline(PackedVector2Array([p-Vector2(3,3),p,p+Vector2(3,-3)]),Color(color,0.52))
	for y in [266,284,303]:
		draw_line(Vector2(0,y),Vector2(640,y), Color("#253745"))
	for x in range(-40,641,48):
		draw_line(Vector2(x+16,301), Vector2(x,323), Color("#2e414b"))
	box(0,323,640,9,Color("#273947"))
	box(0,323,640,1,Color("#627686"))
	for x in range(0,641,16):
		box(x,328,9,1,Color("#3b5060"))
	draw_base(36, ICE, false)
	draw_base(604, ROSE, true)

func draw_base(x: float, color: Color, enemy: bool) -> void:
	box(x-21,309,42,14,Color("#101a26"))
	box(x-16,286,32,35,Color("#334659"))
	box(x-17,285,34,3,color)
	for dx in [-14,0,14]:
		box(x+dx-3,280,6,6,color)
	box(x-6,303,12,20,INK)
	box(x-3,306,6,15,Color(color,0.38))
	label(Vector2(x-25,252),"敌方前哨" if enemy else "我方营地",11,color)
	centered(Vector2(x,263),"剩余 %d" % state.enemies_remaining if enemy else "%d / 100" % ceil(state.camp_hp),9,MUTED)
	var ratio: float = state.outpost_hp / state.outpost_max_hp if enemy else state.camp_hp / 100.0
	bar(Vector2(x-25,268),50,4,ratio,color)
	if enemy:
		centered(Vector2(x,278),"%d / %d" % [ceil(state.outpost_hp),state.outpost_max_hp],8,MUTED)

func bar(p: Vector2, width: float, height: float, fill: float, color: Color) -> void:
	box(p.x,p.y,width,height,INK)
	box(p.x,p.y,width*clampf(fill,0.0,1.0),height,color)

func draw_preview() -> void:
	for trace in preview.get("traces", []):
		var color := GOLD if trace.parent == null else ICE
		var previous := board_point(point(trace.points[0] if trace.branch_at == null else trace.branch_at))
		var distance := 0.0
		for sample in trace.points:
			var p := board_point(point(sample))
			var span := previous.distance_to(p)
			var offset := 0.0
			while offset < span:
				var phase := fposmod(distance + offset, 10.0)
				var length := minf(span - offset, (5.0 if phase < 4.999 else 10.0) - phase)
				if phase < 4.999:
					draw_line(previous.lerp(p,offset/span),previous.lerp(p,(offset+length)/span),
						Color(color,0.72 if p.y < 223 else 0.29),1.5)
				offset += maxf(length,0.002)
			distance += span
			previous = p
		if trace.landing != null:
			draw_arc(point(trace.landing)-Vector2(0,1),5,PI,TAU,12,color,1)
		if test_tick < 0:
			continue
		var index: int = test_tick - int(trace.start_tick)
		if index >= 0 and index < trace.points.size():
			var sample: Dictionary = trace.changes[0]
			for change in trace.changes:
				if int(change.tick) > test_tick:
					break
				sample = change
			draw_orb(board_point(point(trace.points[index])), 6.0 * pow(1.2,sample.spring_hits),color,sample.traits)

func draw_orb(p: Vector2, radius: float, color: Color, traits: Dictionary) -> void:
	draw_circle(p, radius+5, Color(color,0.13), true, -1, true)
	draw_circle(p, radius+2, Color(color,0.35), true, -1, true)
	draw_circle(p, radius, color.darkened(0.3), true, -1, true)
	draw_arc(p,radius,0,TAU,24,color.lightened(0.2),1.5,true)
	draw_circle(p-Vector2(2,2),radius*0.32,TEXT,true,-1,true)
	var offset := -radius
	for key in TRAITS:
		if traits[key] > 0:
			draw_circle(p+Vector2(offset,radius+4),1.6,COLORS[key.capitalize()])
			offset += 4.0

func draw_marbles() -> void:
	for m in state.marbles:
		var p := board_point(point(m.at))
		var aura := Color8(int(m.aura[0]),int(m.aura[1]),int(m.aura[2]))
		var tail: Array = trails.get(int(m.id),[])
		for i in range(1,tail.size()):
			var t := float(i)/tail.size()
			draw_line(board_point(tail[i-1]),board_point(tail[i]),Color(aura,t*(0.32+m.trail*0.55)),t*(2.0+m.scale*2.0),true)
		if m.stage == "Airdrop":
			draw_line(Vector2(p.x,224),Vector2(p.x,322),Color(aura,0.23),1)
			draw_arc(Vector2(p.x,322),7,PI,TAU,12,aura,1)
		draw_orb(p,6.0*m.scale,aura,m.traits)

func draw_fighters() -> void:
	for f in state.fighters:
		var enemy: bool = f.side == "Enemy"
		var direction := -1.0 if enemy else 1.0
		var size := (1.0 if enemy else minf(f.scale,2.1))
		if f.enemy == "SiegeTroll":
			size = 2.05
		var body := ROSE if enemy else ICE
		if f.enemy == "SiegeTroll":
			body = Color("#bb95f7")
		if f.poison > 0:
			body = GREEN
		var p := Vector2(roundf(f.x),323)
		var gait := roundf(sin(float(state.metrics.wave_ticks[int(state.wave)-1]) * 0.26 + f.id) * 2.0)
		draw_set_transform(p,0,Vector2(size*direction,size))
		box(-8,-2,16,2,Color("#0c1520"))
		box(-4+gait,-6,3,6,body.darkened(0.3))
		box(1-gait,-6,3,6,body.darkened(0.2))
		poly([Vector2(-6,-15),Vector2(5,-15),Vector2(6,-6),Vector2(-5,-6)],body.darkened(0.2))
		box(-4,-22,8,7,body)
		box(0,-20,3,2,INK)
		box(-3,-13,7,2,body.lightened(0.35))
		if f.enemy == "Goblin":
			poly([Vector2(-3,-19),Vector2(-8,-23),Vector2(-7,-18)],body)
		if f.enemy == "Rusher":
			poly([Vector2(-5,-20),Vector2(-11,-22),Vector2(-6,-15)],GOLD)
		if f.enemy == "ShieldGuard" or f.traits.anvil > 0:
			poly([Vector2(2,-17),Vector2(10,-17),Vector2(10,-8),Vector2(6,-4),Vector2(2,-8)],Color("#cadcf2"))
			box(4,-15,4,7,Color("#506d96"))
		elif f.enemy == "Archer" or f.traits.bow > 0:
			draw_arc(Vector2(1,-10),7,-1.1,1.1,12,GOLD,1.5)
			draw_line(Vector2(4,-16),Vector2(4,-4),TEXT,1)
		elif f.enemy == "SiegeTroll":
			draw_line(Vector2(4,-10),Vector2(12,-22),GOLD,3)
			box(9,-23,8,5,Color("#ad7855"))
		else:
			draw_line(Vector2(3,-8),Vector2(11,-16),TEXT,1.5)
		if f.traits.bomb > 0:
			draw_circle(Vector2(-6,-9),3.2,Color("#ff9a49"))
			box(-8,-14,2,2,GOLD)
		if f.traits.venom > 0 or f.poison > 0:
			draw_arc(Vector2(0,-10),10,0,TAU,18,Color(GREEN,0.55),1)
		draw_set_transform(Vector2.ZERO)
		bar(p+Vector2(-7,-25*size),14,2,f.hp/f.max_hp,body)
		if f.enemy == "SiegeTroll":
			centered(p+Vector2(0,-57),ENEMY_LABELS[f.enemy],11,body)
	for shot in state.projectiles:
		var d := 1 if shot.side == "Player" else -1
		var p := Vector2(shot.x,307)
		if shot.kind == "Arrow":
			draw_line(p-Vector2(9*d,0),p,GOLD,1.5)
			poly([p+Vector2(2*d,0),p-Vector2(2*d,2),p-Vector2(2*d,-2)],TEXT)
		else:
			draw_circle(p,4,Color("#b0a49a"))
			draw_line(p-Vector2(8*d,0),p,Color("#c58e6e"),2)

func draw_effects() -> void:
	for fx in effects:
		var p := board_point(fx.at)
		var t: float = 1.0 - fx.life / fx.duration
		var color := Color(fx.color,1.0-t)
		match fx.kind:
			"Impact", "Explosion", "Slam":
				var radius: float = lerpf(3.0,fx.radius,t)
				draw_set_transform(p,0,Vector2(1,0.35 if fx.kind != "Explosion" else 0.60))
				draw_arc(Vector2.ZERO,radius,PI,TAU,32,color,2,true)
				draw_arc(Vector2.ZERO,radius*0.72,PI,TAU,32,Color(color,0.36*(1.0-t)),4,true)
				if fx.kind == "Explosion":
					draw_circle(Vector2.ZERO,radius*0.64,Color(color,0.18*(1.0-t)),true,-1,true)
					for i in 7:
						var ray := Vector2.from_angle(PI+i*PI/6.0)*radius
						draw_line(ray*0.64,ray*0.88,color,2,true)
				draw_set_transform(Vector2.ZERO)
				for i in 9:
					var dust := p + Vector2((i-4)*radius*0.21,-(4+i%3*5)*sin(t*PI))
					draw_circle(dust,3*(1.0-t)+1,color)
			"Forged", "Sprung", "Split":
				var radius: float = lerpf(4.0,fx.radius,t)
				draw_arc(p,radius,0,TAU,22,color,1.5,true)
				for i in 6:
					var dot := p + Vector2.from_angle(i*TAU/6.0)*radius
					box(dot.x,dot.y,2,2,color)
			_:
				centered(p-Vector2(0,14*t),fx.kind,10,color)
