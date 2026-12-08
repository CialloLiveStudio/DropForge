shader_type canvas_item;
void fragment() {
    vec4 c = texture(TEXTURE, UV);
    COLOR = vec4(mix(vec3(0.50, 1.0, 0.83), vec3(1.0, 0.96, 0.78), c.r), c.a);
}
