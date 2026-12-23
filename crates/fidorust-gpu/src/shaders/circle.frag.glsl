#version 300 es
precision highp float;
in vec4 v_color;
in vec2 v_uv;
in vec2 v_radii;
in float v_inner;
in float v_stroke;
uniform float u_zoom;
out vec4 frag;
void main() {
    // v_uv = offset from the centre / radii: the ellipse is the unit circle in this space.
    // Turn the implicit f = length(v_uv) into an approximate signed distance in drawing units,
    // so that the stroke is equally wide all around very flat ellipses.
    float d = max(length(v_uv), 1e-5);
    vec2 inv_r = 1.0 / max(v_radii, vec2(1e-4));
    float grad = max(length(v_uv * inv_r / d), 1e-5);
    float dist = (d - 1.0) / grad;
    float fw = max(fwidth(dist), 1e-4);
    float a;
    if (v_stroke > 0.001) {
        // Opaque stroke: soft alpha tints thin curves toward the background on sRGB canvases.
        float half_w = 0.5 * (max(v_stroke, 0.175) + 0.6 / max(u_zoom, 0.01));
        if (abs(dist) > half_w) discard;
        a = 1.0;
    } else {
        a = 1.0 - smoothstep(-fw, fw, dist);
        if (v_inner > 0.01) {
            a *= smoothstep(-fw, fw, (d - v_inner) / grad);
        }
    }
    if (a < 0.004) discard;
    frag = vec4(v_color.rgb, v_color.a * a);
}
