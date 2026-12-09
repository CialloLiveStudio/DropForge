extends Node

const RATE:=22050
const STEPS:=[0,3,5,7,10]
const NOTES:={"BoostEjector":7,"Revive":12,"Quickhack":9,"Resolution":-12,"Overclock":4,"UltImpact":-8,"Cannon":0,"Sandy":-5,"IceGlitch":-2,"Defuse":-7,"Heartbeat":-24,"Plunge":0,"Clack":2,"Pop":4,"Ramp":7,"Orbit":9,"Barrage":0,"Multi":12,
	"Drain":-12,"Skill":12,"Sling":2,"Charge":7,"Pulse":4,"Drop":0,"Spinner":9,
	"Kickback":2,"Alarm":-10,"Shock":-12,"Meteor":0,"MeteorImpact":-12,"Chevron":7,"Surge":12,"BallReady":12}
var enabled:=true
var samples:Dictionary={}
var players:Array[AudioStreamPlayer2D]=[]
var voice:=0

func _ready()->void:
	for cue in NOTES:samples[cue]=synthesize(cue)
	for i in 10:
		var player:=AudioStreamPlayer2D.new()
		player.attenuation=0
		player.max_distance=1800
		player.panning_strength=1.6
		player.volume_db=-13
		add_child(player)
		players.append(player)

func combo_pitch(combo:int)->float:
	var n:=clampi(combo,0,9)
	return pow(2,(float(STEPS[n%5])+12*(n/5))/12)

func play_cue(cue:String,pitch:=1.0,at:=Vector2(360,520))->void:
	if not enabled:return
	var player:=players[voice]
	voice=(voice+1)%players.size()
	player.stream=samples[cue]
	player.position=at
	player.pitch_scale=pitch
	player.play()

func synthesize(cue:String)->AudioStreamWAV:
	var chord:=cue in ["Barrage","Meteor","MeteorImpact","Shock","Chevron","Surge","Multi","Skill","Resolution","Overclock","UltImpact","Cannon","Revive"]
	var duration:=0.72 if chord or cue=="BallReady" else (0.10 if cue in ["Clack","Spinner"] else 0.32)
	var hz:=185*pow(2,float(NOTES[cue])/12)
	var data:=PackedByteArray()
	data.resize(roundi(duration*RATE)*2)
	for i in data.size()/2:
		var t:=float(i)/RATE
		var a:=TAU*hz*t
		var amp:=minf(t/0.004,1)*pow(1-t/duration,2.4)
		# Detuned saw partials and a sub oscillator.
		var note:=0.40*sin(a)+0.20*sin(a*1.007)+0.19*sin(a*0.5)+0.14*sin(2*a)+0.07*sin(3*a)
		if chord:
			note+=0.19*sin(1.4983*a)+0.13*sin(1.1892*a)+0.11*sin(2.006*a)*exp(-8*t)
			note+=0.26*sin(TAU*(52*t+0.9*(1-exp(-20*t))))*exp(-11*t)
		var noise:=fmod(sin(i*78.233)*43758.5453,1.0)
		match cue:
			"BoostEjector":note=0.70*sin(a*(0.65+2.5*t))+0.14*noise
			"Quickhack":note=sin(a*(1.0+floor(t*27)/4))*exp(-7*t)
			"Revive":
				note=0.5*sin(a)*exp(-6*t)
				if t>0.13:note+=sin(1.5*TAU*hz*(t-0.13))*exp(-6*(t-0.13))
			"Resolution":note=0.55*note+0.48*sin(TAU*(64*t+2*(1-exp(-18*t))))+0.20*noise*exp(-8*t)
			"Sandy":note=(0.28*noise+0.7*sin(a*(4.5-6*t)))*sin(PI*t/duration)
			"Heartbeat":note=sin(TAU*49*t)*(exp(-32*t)+0.75*exp(-40*absf(t-0.14)))
			"IceGlitch":note=0.75*noise*float((i/138)%3!=0)+0.25*sin(a*4)
			"Defuse":note=0.5*noise*exp(-30*t)+0.7*sin(a*(1+9*t))+0.4*sin(a/2)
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
