#version 300 es
precision highp float;
uniform vec2 u_pan;
uniform float u_zoom;
uniform vec2 u_res;
uniform vec2 u_grid;
uniform vec3 u_bg;
uniform vec3 u_gridcol;
out vec4 frag;

/// Position of this fragment in the drawing.
vec2 world_position() {
    vec2 screen = vec2(gl_FragCoord.x, u_res.y - gl_FragCoord.y);
    return (screen - u_pan) / u_zoom;
}

/// 1 on the lines of a grid, 0 between them.
float grid_line(vec2 world, vec2 pitch) {
    vec2 to_line = abs(fract(world / pitch - 0.5) - 0.5);
    vec2 blank = smoothstep(vec2(0.0), fwidth(world / pitch) * 1.5, to_line);
    return 1.0 - min(blank.x, blank.y);
}

/// The grid, with a stronger line every five.
vec4 background(vec2 world) {
    vec2 pitch = max(u_grid, vec2(1.0));
    float ink = grid_line(world, pitch) * 0.35 + grid_line(world, pitch * 5.0) * 0.25;
    return vec4(mix(u_bg, u_gridcol, ink), 1.0);
}
