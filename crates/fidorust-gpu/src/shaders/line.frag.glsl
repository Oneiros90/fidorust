#version 300 es
precision highp float;
in vec4 v_color;
in float v_across;
out vec4 frag;
void main() {
    // Antialiasing also draws the pixels that the line only touches, with their centre outside.
    // Without them thin lines are sharper.
    if (abs(v_across) > 1.0) discard;
    frag = v_color;
}
