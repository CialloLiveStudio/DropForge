shader_type canvas_item;
render_mode unshaded;
uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_nearest;
uniform bool flash;
uniform float strength;
void fragment() {
	float band = floor(FRAGCOORD.y / 9.);
	float shift = sin(band*78.3 + floor(TIME*120.));
	vec2 uv = SCREEN_UV + vec2(step(0.89,abs(shift))*shift*0.011*strength,0.);
	vec2 dx = vec2(SCREEN_PIXEL_SIZE.x*4.*strength,0.);
	vec3 c = vec3(texture(screen,uv+dx).r,texture(screen,uv).g,texture(screen,uv-dx).b);
	if (flash) {
		float l = dot(c,vec3(.299,.587,.114));
		c = mix(vec3(.99,.96,1.),vec3(.035,.012,.07),step(.31,l));
		c = mix(c,vec3(1.,0.,.33),step(.46,l)*(1.-step(.62,l)));
	}
	COLOR=vec4(c*(1.-0.12*strength*step(2.,mod(FRAGCOORD.y,4.))),1.);
}
