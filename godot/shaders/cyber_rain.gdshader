shader_type canvas_item;
render_mode unshaded;
uniform float bridge_time;
void fragment() {
	vec2 p = UV * vec2(720.,308.);
	float lane = floor((p.x + p.y * 0.27) / 13.);
	float seed = fract(sin(lane*93.17)*4375.5);
	float x = fract((p.x + p.y * 0.27) / 13.);
	float y = fract(p.y/85. - bridge_time*(2.8+seed) + seed*15.);
	float rain = (1.-smoothstep(0.,0.09,x))*smoothstep(0.80,0.99,y);
	float road = smoothstep(0.66,0.98,UV.y);
	float ripple = pow(max(0.,cos(p.y*1.6 + bridge_time*3. + sin(p.x*0.041))),12.);
	vec3 neon = mix(vec3(0.,0.94,1.),vec3(1.,0.,0.33),smoothstep(-0.5,0.7,sin(p.x*0.027)));
	COLOR = vec4(neon, rain*0.51 + road*ripple*(0.09+0.09*cos(p.x*0.08)));
}
