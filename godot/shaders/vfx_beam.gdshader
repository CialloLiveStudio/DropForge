shader_type canvas_item;
render_mode unshaded, blend_add;
uniform float age;
uniform float phase;
uniform bool warning;
uniform sampler2D grain : repeat_enable, filter_linear;
void fragment() {
    vec2 p = UV;
    float large = texture(grain, vec2(p.x * 3.0 - phase, p.y * 0.34)).r - 0.5;
    float fine = texture(grain, vec2(p.x * 11.0 + phase * 1.4, p.y)).r - 0.5;
    float d = abs(p.y - 0.5 - large * 0.38 - fine * 0.16);
    float node = pow(0.5 + 0.5*cos(p.x*48.0-phase*16.0), 9.0);
    float core = exp(-d*d*900.0);
    float flame = exp(-d*(10.0-node*4.0));
    vec3 color = mix(vec3(0.,.94,1.), vec3(.99,.93,.04), step(.45,core));
    float ends = smoothstep(0.0,0.09,p.x)*smoothstep(0.0,0.18,1.0-p.x);
    COLOR=vec4(color, ends*(flame+core*0.3)*(warning ? 0.48 : 1.0-smoothstep(0.7,1.0,age)));
}
