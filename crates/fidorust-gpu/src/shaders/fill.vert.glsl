layout(location=0) in vec2 pos;
layout(location=1) in vec4 color;
out vec4 v_color;
void main() {
    gl_Position = screen_to_clip(world_to_screen(pos));
    v_color = color;
}
