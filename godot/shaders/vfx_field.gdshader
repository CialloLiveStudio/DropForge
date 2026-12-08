shader_type canvas_item;
render_mode unshaded, blend_add;
uniform float age;
uniform float phase;
uniform bool warning;
uniform int kind;
uniform float impact;
uniform sampler2D cells : repeat_enable, filter_linear;
uniform sampler2D ring_mask : filter_linear;
void fragment() {
    vec2 p=UV*2.0-1.0;
    float r=length(p);
    float edge=texture(cells,UV*vec2(2.6,1.15)).r;
    float rim=texture(ring_mask,UV).r;
    float cracks=exp(-edge*14.0);
    vec3 color;
    float a;
    if (kind==3) {
        float grow=smoothstep(r-0.12,r+0.15,0.24+age*3.0);
        color=mix(vec3(0.17,0.49,0.83),vec3(0.85,0.99,1.0),cracks);
        a=grow*(0.21+0.78*cracks+0.32*rim);
    } else if (kind==4) {
        vec2 q=p*vec2(6.0,3.5);
        vec2 step_size=vec2(1.0,1.732);
        vec2 h1=mod(q,step_size)-step_size*0.5;
        vec2 h2=mod(q-step_size*0.5,step_size)-step_size*0.5;
        vec2 h=abs(dot(h1,h1)<dot(h2,h2)?h1:h2);
        float hex=smoothstep(0.43,0.49,max(h.x,dot(h,vec2(0.5,0.866))));
        float ripple=impact*(0.5+0.5*cos(38.0*r-phase*25.0));
        color=mix(vec3(0.09,0.78,0.64),vec3(1.0,0.87,0.48),rim+ripple);
        a=(0.1+0.31*hex+rim*0.8+ripple*0.3)*(1.0-smoothstep(0.0,0.06,p.y));
    } else if (kind==5) {
        float bubble=sin(edge*13.0-phase*6.0)*0.5+0.5;
        color=mix(vec3(0.12,0.39,0.13),vec3(0.53,1.0,0.24),bubble);
        a=0.22+0.67*pow(bubble,5.0);
    } else {
        color=mix(vec3(1.0,0.36,0.06),vec3(1.0,0.92,0.58),cracks);
        a=cracks*smoothstep(r-0.1,r+0.12,age*3.0+0.2)+rim*0.6;
    }
    COLOR=vec4(color,a*(1.0-smoothstep(0.84,1.0,r))*(warning ? 0.45 : 1.0-smoothstep(0.8,1.0,age)));
}
