extends "res://scripts/forge_art.gd"

const CAPTIONS := ["PINBALL FORTRESS", "SIEGE CRYSTAL  /  SHATTER", "HERO FORGE  /  RESONANCE", "FLAG 05  /  SIEGE TROLL"]
var exhibit:=0

func present(index:int)->void:
	exhibit=index
	queue_redraw()

func _draw()->void:
	label(558,139,CAPTIONS[exhibit],17,PAPER)
	line(558,151,616,151,GOLD,2)
