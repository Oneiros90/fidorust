layout(location=0) in vec2 corner;
layout(location=1) in vec4 ab;
layout(location=2) in float width;
layout(location=3) in vec4 color;
out vec4 v_color;
/// From -1 to 1 between the sides of the line.
out float v_across;
void main() {
    vec2 a = ab.xy;
    vec2 b = ab.zw;
    vec2 dir = (b - a) / max(length(b - a), 0.001);
    vec2 normal = vec2(-dir.y, dir.x);
    float half_w = (max(width, 0.175) + 0.6 / u_zoom) * 0.5;
    // The caps extend past both ends.
    vec2 pos = mix(a, b, corner.x * 0.5 + 0.5) + (normal * corner.y + dir * corner.x) * half_w;
    gl_Position = screen_to_clip(world_to_screen(pos));
    v_color = color;
    v_across = corner.y;
}
