extends RefCounted

# Mirrors Game::pack_round. The cabinet snapshot remains responsible for table geometry.
enum Hero { HP, MAX_HP, CHARGE, DOWN, X, Y, ANIM, TIER, LANE, WIDTH }
enum Enemy { ID, KIND, HP, MAX_HP, X, Y, LANE, INTENT, DAMAGE, COLUMN, INTERRUPTIBLE, STUN, VULNERABLE, ARMOR_BREAK, WIDTH }
enum Ball { ID, MICRO, FADE, RADIUS, WIDTH }
const HERO_KINDS := [12, 9, 11, 10]
const NAMES := ["PALADIN", "BERSERKER", "HACKER", "DEMOLISHER"]
const COLORS := [Color("#68F1E0"), Color("#FF8366"), Color("#BCADFF"), Color("#FFD166")]
const COLUMNS := ["LEFT", "CENTER", "RIGHT"]

var raw: PackedFloat32Array
var resolving: bool
var load_fraction: float
var speed: float
var beat: int
var shield: float
var column: int
var target_x: float
var revive_hits: int
var revive_pos: Vector2
var heroes: int
var enemies: int
var balls: int
var images: int
var enemy_start: int
var ball_start: int
var image_start: int

func unpack(snapshot: PackedFloat32Array) -> void:
	raw = snapshot
	resolving = raw[0] == 1
	load_fraction = raw[1]
	speed = raw[2]
	beat = roundi(raw[3] * 60)
	shield = raw[4]
	column = int(raw[5])
	target_x = raw[6]
	revive_hits = int(raw[7])
	revive_pos = Vector2(raw[8], raw[9])
	heroes = int(raw[10])
	enemies = int(raw[11])
	balls = int(raw[12])
	enemy_start = 13 + heroes * Hero.WIDTH
	ball_start = enemy_start + enemies * Enemy.WIDTH
	image_start = ball_start + balls * Ball.WIDTH + 1
	images = int(raw[image_start - 1])
	assert(raw.size() == image_start + 2 * images + 1)

func hero(slot: int, field: Hero) -> float:
	return raw[13 + slot * Hero.WIDTH + field]

func enemy(slot: int, field: Enemy) -> float:
	return raw[enemy_start + slot * Enemy.WIDTH + field]

func ball(slot: int, field: Ball) -> float:
	return raw[ball_start + slot * Ball.WIDTH + field]

func afterimage(i: int) -> Vector2:
	return Vector2(raw[image_start + 2*i], raw[image_start + 2*i + 1])
