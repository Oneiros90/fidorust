#version 300 es
precision highp float;
uniform vec2 u_pan;
uniform float u_zoom;
uniform vec2 u_res;

/// Pixels from the top left corner.
vec2 world_to_screen(vec2 world) {
    return world * u_zoom + u_pan;
}

vec4 screen_to_clip(vec2 px) {
    vec2 unit = px / u_res;
    return vec4(unit.x * 2.0 - 1.0, 1.0 - unit.y * 2.0, 0.0, 1.0);
}
