layout(location=0) in vec2 corner;
layout(location=1) in vec2 center;
uniform float u_radius;
out vec2 v_px;
void main() {
    v_px = corner * (u_radius + 1.0);
    gl_Position = screen_to_clip(world_to_screen(center) + v_px);
}
