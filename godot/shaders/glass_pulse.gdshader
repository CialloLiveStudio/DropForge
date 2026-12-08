shader_type canvas_item;
uniform float phase = 0.0;
varying vec4 tint;
void vertex() { tint = COLOR; }
void fragment() {
    vec4 lens = texture(TEXTURE, UV) * tint;
    float wave = 0.5 + 0.5 * sin(phase + UV.y * 1.5);
    COLOR = vec4(lens.rgb * (0.88 + 0.32 * wave), lens.a);
}
