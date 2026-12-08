shader_type canvas_item;
render_mode unshaded, blend_add;
uniform float age;
uniform float phase;
uniform bool warning;
uniform sampler2D grain : repeat_enable, filter_linear;
uniform sampler2D arc_mask : filter_linear;
void fragment() {
    float noise=texture(grain, UV*vec2(4.0,2.0)+vec2(-phase,age)).r;
    float blade=texture(arc_mask,UV+vec2(0.0,(noise-0.5)*(0.02+age*0.13))).r;
    float erosion=blade+noise*0.44-age*0.82;
    vec3 color=mix(vec3(0.08,1.0,0.62),vec3(1.0,0.85,0.59),smoothstep(0.12,0.52,erosion));
    COLOR=vec4(color,smoothstep(0.18,0.38,erosion)*blade*(warning ? 0.62 : 1.0));
}
