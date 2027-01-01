#version 300 es
// A boss's points, each held by up to four bones, seen by the game's camera.
// Lengths are its own; x right, y towards the viewer, z up.
layout(location = 0) in vec3 at;    // ten-thousandths, on the axes of its body
layout(location = 1) in vec2 extra; // how much light gets there, where on a run of light it is
layout(location = 2) in vec3 face;
layout(location = 3) in float kind;
layout(location = 4) in vec4 color; // and how much of it turns with rage
layout(location = 5) in vec4 mat;   // gloss and metal (not drawn: nothing shines), light of its own, light through it
layout(location = 6) in vec4 bone;
layout(location = 7) in vec4 hold;

uniform vec4 bones[108]; // three rows to each
uniform vec4 frame;      // from where it shows to the picture: scale and shift
uniform float ink;       // how wide the line round it is; 0 for itself

out vec3 v_at, v_face, v_color;
out vec4 v_mat;
out vec3 v_more;         // light that gets there, run, rage
flat out int v_kind;

const float SP = 0.6427876, CP = 0.7660444;

void main() {
    vec4 r0 = vec4(0.0), r1 = vec4(0.0), r2 = vec4(0.0);
    for (int i = 0; i < 4; i++) {
        int b = int(bone[i]) * 3;
        r0 += bones[b] * hold[i];
        r1 += bones[b + 1] * hold[i];
        r2 += bones[b + 2] * hold[i];
    }
    vec4 p = vec4(at * 1e-4, 1.0);
    vec3 w = vec3(dot(r0, p), dot(r1, p), dot(r2, p));
    vec3 n = normalize(vec3(dot(r0.xyz, face), dot(r1.xyz, face), dot(r2.xyz, face)));
    vec2 to = vec2(w.x, w.y * SP - w.z * CP);
    float near = w.y * CP + w.z * SP;
    if (ink > 0.0) {
        vec2 out_ = vec2(n.x, n.y * SP - n.z * CP);
        to += out_ / max(length(out_), 0.25) * ink;
        near -= ink * 5.0;
    }
    gl_Position = vec4(to * frame.xy + frame.zw, -near * 0.2, 1.0);
    v_at = w;
    v_face = n;
    v_color = color.rgb;
    v_mat = mat;
    v_more = vec3(extra, color.a);
    v_kind = int(kind + 0.5);
}
