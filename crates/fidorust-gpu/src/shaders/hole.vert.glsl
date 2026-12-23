layout(location=0) in vec2 corner;
layout(location=1) in vec3 hole;
out vec3 v_hole;
void main() {
    float pad = 2.0 / max(u_zoom, 0.01);
    gl_Position = screen_to_clip(world_to_screen(hole.xy + corner * (hole.z + pad)));
    v_hole = hole;
}
