shader_type canvas_item;
varying vec4 tint;
void vertex() {
	tint = COLOR;
}
void fragment() {
	vec4 surface = texture(TEXTURE, UV);
	// Magenta vertex tint marks the individual sprite that received damage.
	bool flash = tint.r > .99 && tint.g < .01 && tint.b > .99;
	COLOR = flash ? vec4(mix(surface.rgb, vec3(1.), .90), surface.a) : surface * tint;
}
