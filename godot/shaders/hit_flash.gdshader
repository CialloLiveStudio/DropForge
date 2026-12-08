shader_type canvas_item;
void fragment() {
    vec4 c = texture(TEXTURE, UV);
    COLOR = vec4(mix(vec3(0.87, 0.98, 0.94), vec3(1.0), c.r), c.a);
}
