shader_type canvas_item;
void fragment() {
    vec2 edge = UV * 2.0 - 1.0;
    float vignette = smoothstep(0.0, 1.4, length(edge));
    COLOR = vec4(0.025, 0.01, 0.04, mix(0.08, 0.25, vignette));
}
