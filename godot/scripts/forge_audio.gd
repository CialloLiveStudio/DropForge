extends Node

const RATE:=22050
const STEPS:=[0,2,4,7,9]
const NOTES:={"Plunge":0,"Clack":2,"Pop":4,"Ramp":7,"Orbit":9,"Barrage":0,"Multi":12,
	"Drain":-12,"Skill":12,"Sling":2,"Charge":7,"Pulse":4,"Drop":0,"Spinner":9,
	"Kickback":2,"Alarm":-10,"Shock":-12,"Meteor":0,"MeteorImpact":-12,"Chevron":7,"Surge":12,"BallReady":12}
var samples:Dictionary={}
var players:Array[AudioStreamPlayer]=[]
var voice:=0

func _ready()->void:
	for cue in NOTES:samples[cue]=synthesize(cue)
	for i in 10:
		var player:=AudioStreamPlayer.new()
		player.volume_db=-13
		add_child(player)
		players.append(player)

func combo_pitch(combo:int)->float:
	var n:=clampi(combo,0,9)
	return pow(2,(float(STEPS[n%5])+12*(n/5))/12)

func play_cue(cue:String,pitch:=1.0)->void:
	var player:=players[voice]
	voice=(voice+1)%players.size()
	player.stream=samples[cue]
	player.pitch_scale=pitch
	player.play()

func synthesize(cue:String)->AudioStreamWAV:
	var chord:=cue in ["Barrage","Meteor","MeteorImpact","Shock","Chevron","Surge","Multi","Skill"]
	var duration:=0.72 if chord or cue=="BallReady" else (0.10 if cue in ["Clack","Spinner"] else 0.32)
	var hz:=220*pow(2,float(NOTES[cue])/12)
	var data:=PackedByteArray()
	data.resize(roundi(duration*RATE)*2)
	for i in data.size()/2:
		var t:=float(i)/RATE
		var a:=TAU*hz*t
		var amp:=minf(t/0.004,1)*pow(1-t/duration,2.4)
		# Soft electric-piano fundamental, glass partials with a shorter decay.
		var note:=0.52*sin(a+0.75*exp(-20*t)*sin(2*a))+0.16*sin(a*3.01)*exp(-14*t)
		if chord:
			note+=0.19*sin(1.4983*a)+0.13*sin(1.2599*a)+0.11*sin(2.006*a)*exp(-8*t)
			note+=0.26*sin(TAU*(52*t+0.9*(1-exp(-20*t))))*exp(-11*t)
		if cue=="Drop":
			note=sin(TAU*1480*t)*exp(-110*t)+0.5*sin(TAU*185*t)*exp(-34*t)
		if cue=="BallReady":
			note=0.8*sin(TAU*(1750*t+sin(t*480)))*exp(-160*t)
			for k in 2:
				var age:=t-0.045-0.135*k
				if age>=0:
					var phase:=TAU*(740 if k==0 else 1110)*age
					note+=minf(age*320,1)*exp(-7*age)*(0.62*sin(phase)+0.18*sin(phase*2.71))
		data.encode_s16(i*2,roundi(clampf(note*amp,-1,1)*21000))
	var stream:=AudioStreamWAV.new()
	stream.format=AudioStreamWAV.FORMAT_16_BITS
	stream.mix_rate=RATE
	stream.data=data
	return stream
