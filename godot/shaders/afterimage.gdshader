shader_type canvas_item;
render_mode unshaded;
varying vec4 ink;
void vertex() { ink = COLOR; }
void fragment() {
	vec4 sample_color = texture(TEXTURE,UV);
	COLOR = vec4(ink.rgb*(0.60+0.40*sample_color.g), ink.a*sample_color.a);
}
