#version 300 es
precision highp float;
uniform vec4 u_rect;
uniform vec2 u_res;
uniform vec3 u_color;
out vec4 frag;

const int BORDER = 2;
const float DASH = 6.0;
const float GAP = 4.0;

void main() {
    // Whole canvas pixels, from the top left corner.
    ivec2 px = ivec2(floor(vec2(gl_FragCoord.x, u_res.y - gl_FragCoord.y)));
    ivec2 lo = ivec2(round(min(u_rect.xy, u_rect.zw)));
    ivec2 hi = ivec2(round(max(u_rect.xy, u_rect.zw)));
    if (lo == hi) discard;
    if (any(lessThan(px, lo)) || any(greaterThan(px, hi))) discard;

    bool top = px.y < lo.y + BORDER;
    bool bottom = px.y > hi.y - BORDER;
    bool side = px.x < lo.x + BORDER || px.x > hi.x - BORDER;
    if (!(top || bottom || side)) discard;

    // Dashes are counted from the top left corner; where two edges meet, the top one wins, then
    // the sides.
    int along = top || !side ? px.x - lo.x : px.y - lo.y;
    if (mod(float(along), DASH + GAP) >= DASH) discard;

    frag = vec4(u_color, 1.0);
}
