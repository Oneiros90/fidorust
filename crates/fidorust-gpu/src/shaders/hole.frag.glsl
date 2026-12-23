uniform float u_show_grid;
in vec3 v_hole;
void main() {
    vec2 world = world_position();
    if (length(world - v_hole.xy) > v_hole.z) discard;
    frag = u_show_grid > 0.5 ? background(world) : vec4(u_bg, 1.0);
}
