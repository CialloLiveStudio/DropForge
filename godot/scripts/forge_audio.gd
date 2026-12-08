extends Node

const RATE := 22050
const LENGTH := {"Meteor":0.34,"MeteorImpact":0.26,"Shock":0.62,"Alarm":0.32,"Plunge":0.16,"Clack":0.08,"Pop":0.19,"Ramp":0.42,"Orbit":0.38,"Barrage":0.55,"Multi":0.84,"Drain":0.38,"Skill":0.28,"Sling":0.11,"Charge":0.35,"Pulse":0.28,"Drop":0.13,"Spinner":0.09,"Kickback":0.24}
var samples:Dictionary={}
var players:Array[AudioStreamPlayer]=[]
var voice:=0

func _ready() -> void:
	for cue in LENGTH: samples[cue]=synthesize(cue)
	for i in 10:
		var player:=AudioStreamPlayer.new()
		player.volume_db=-12
		add_child(player)
		players.append(player)

func play_cue(cue:String,pitch:=1.0) -> void:
	if not samples.has(cue): return
	var player:=players[voice]
	voice=(voice+1)%players.size()
	player.stream=samples[cue]
	player.pitch_scale=pitch
	player.play()

func synthesize(cue:String) -> AudioStreamWAV:
	var duration:float=LENGTH[cue]
	var data:=PackedByteArray()
	data.resize(int(duration*RATE)*2)
	var rng:=RandomNumberGenerator.new()
	rng.seed=917
	for i in data.size()/2:
		var t:=float(i)/RATE
		var u:=t/duration
		var env:=minf(t/0.003,1.0)*pow(1.0-u,2.0)
		var noise:=rng.randf_range(-1,1)
		var s:=0.0
		match cue:
			"Meteor": s=sin(TAU*(1900*t-1950*t*t))*(0.65+0.18*sin(TAU*45*t))+0.15*noise
			"MeteorImpact": s=0.7*sin(TAU*(125*t-180*t*t))+0.6*noise*exp(-22*t)
			"Shock": s=sin(TAU*(100*t-58*t*t))+0.35*noise*exp(-9*t)
			"Alarm": s=sin(TAU*86*t)*(0.6+0.4*cos(TAU*6*t))
			"Clack","Drop": s=0.5*noise*exp(-90*t)+0.6*sin(TAU*184*t)
			"Plunge","Sling": s=sin(TAU*(320*t-440*t*t))+0.2*noise
			"Pop","Skill": s=0.65*sin(TAU*660*t)+0.3*sin(TAU*990*t)
			"Spinner","Kickback","Ramp","Orbit","Charge","Pulse": s=0.65*sin(TAU*(180*t+680*t*t))+0.22*noise*sin(PI*u)
			"Barrage": s=0.5*noise+0.6*sin(TAU*(84*t-48*t*t))
			"Drain": s=sin(TAU*(440*t-430*t*t))
			"Multi":
				var hz:float=[392.,494.,587.,784.,988.,1175.][mini(5,int(u*6))]
				s=sin(TAU*hz*t)*minf(fmod(u*6,1.0)*12,1.0)
		data.encode_s16(i*2,int(clampf(s,-1,1)*env*16000))
	var stream:=AudioStreamWAV.new()
	stream.format=AudioStreamWAV.FORMAT_16_BITS
	stream.mix_rate=RATE
	stream.data=data
	return stream
