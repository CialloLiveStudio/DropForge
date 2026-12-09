shader_type canvas_item;
void fragment() {
	vec2 p = (UV - vec2(.46,.28)) * vec2(1.2,1.);
	float light = exp(-dot(p,p)*9.);
	vec2 grid = abs(fract(UV*vec2(20.,25.)+.5)-.5) / fwidth(UV*vec2(20.,25.));
	float line = 1.-smoothstep(.0,1.,min(grid.x,grid.y));
	COLOR = vec4(vec3(.0314,.0431,.0863)+light*vec3(.029,.047,.061)+line*.019,1.);
}
