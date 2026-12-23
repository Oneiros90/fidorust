layout(location=0) in vec2 corner;
layout(location=1) in vec2 center;
layout(location=2) in vec2 radii;
layout(location=3) in vec2 inner_stroke;
layout(location=4) in vec4 color;
out vec4 v_color;
out vec2 v_uv;
out vec2 v_radii;
out float v_inner;
out float v_stroke;
void main() {
    float pad = max(inner_stroke.y, 0.175) * 0.5 + 4.0 / max(u_zoom, 0.01);
    vec2 offset = corner * (max(radii, vec2(0.001)) + vec2(pad));
    gl_Position = screen_to_clip(world_to_screen(center + offset));
    v_color = color;
    v_uv = offset / max(radii, vec2(1e-4));
    v_radii = radii;
    v_inner = inner_stroke.x;
    v_stroke = inner_stroke.y;
}
