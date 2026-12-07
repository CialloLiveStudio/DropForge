extends Node

const RATE := 22050
const VOICES := 10

var samples: Dictionary = {}
var players: Array[AudioStreamPlayer] = []
var next_voice := 0

func _ready() -> void:
	for cue in ["Forged", "Sprung", "Split", "Impact", "Explosion", "Victory"]:
		samples[cue] = synthesize(cue)
	for i in VOICES:
		var player := AudioStreamPlayer.new()
		player.volume_db = -12.0
		add_child(player)
		players.append(player)

func play_cue(cue: String) -> void:
	if not samples.has(cue):
		return
	var player := players[next_voice]
	next_voice = (next_voice + 1) % VOICES
	player.stream = samples[cue]
	player.play()

func synthesize(cue: String) -> AudioStreamWAV:
	var duration: float = {"Forged": 0.13, "Sprung": 0.22, "Split": 0.24,
		"Impact": 0.18, "Explosion": 0.32, "Victory": 0.79}[cue]
	var data := PackedByteArray()
	data.resize(int(duration * RATE) * 2)
	var rng := RandomNumberGenerator.new()
	rng.seed = 917
	for i in data.size() / 2:
		var t := float(i) / RATE
		var u := t / duration
		var envelope := minf(t / 0.005, 1.0) * pow(1.0 - u, 2.0)
		var noise := rng.randf_range(-1.0, 1.0)
		var value := 0.0
		match cue:
			"Forged": value = 0.7 * sin(TAU * 790 * t) + 0.2 * sin(TAU * 1580 * t)
			"Sprung": value = sin(TAU * (510 * t - 940 * t * t))
			"Split": value = 0.5 * sin(TAU * 620 * t) + 0.4 * sin(TAU * 932 * t)
			"Impact": value = 0.7 * sin(TAU * (112 * t - 175 * t * t)) + 0.18 * noise
			"Explosion": value = 0.48 * noise + 0.5 * sin(TAU * (86 * t - 84 * t * t))
			"Victory":
				var beat := int(t / 0.15)
				var hz: float = [392.0, 494.0, 587.0, 784.0, 784.0, 784.0][beat]
				value = 0.8 * sin(TAU * hz * fmod(t, 0.15)) * minf(fmod(t, 0.15) * 180.0, 1.0)
		data.encode_s16(i * 2, int(value * envelope * 12500.0))
	var stream := AudioStreamWAV.new()
	stream.format = AudioStreamWAV.FORMAT_16_BITS
	stream.mix_rate = RATE
	stream.data = data
	return stream
