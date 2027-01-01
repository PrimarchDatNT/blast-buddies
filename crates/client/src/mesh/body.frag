#version 300 es
// How a boss takes the light: the sun over the viewer's left shoulder, the sky, what the
// floor throws back, and a cold light from behind that draws its edge.
precision highp float;

in vec3 v_at, v_face, v_color;
in vec4 v_mat;
in vec3 v_more;
flat in int v_kind;

uniform float ink;
uniform vec3 lights[3]; // in its veins: at the hands, over the shoulders, at the end of the tail
uniform vec3 rage_light;
uniform vec3 floor_light;
uniform vec4 mood;      // how bright its veins are, rage, how white (just hit), how far its lids are open
uniform float time;

out vec4 color;

const vec3 EYE = vec3(0.0, 0.7660444, 0.6427876);
const vec3 SUN = vec3(-0.4619, 0.4219, 0.7801);
const vec3 BACK = vec3(0.60, -0.72, 0.35);
const int VEINS = 1, LENS = 2, STEEL = 3;

vec3 lin(vec3 c) { return c * c * (c * 0.305306 + 0.682171) + c * 0.012523; }

void main() {
    // the ground cuts it off, in a clean line
    float over = clamp(v_at.z / max(fwidth(v_at.z), 1e-5) + 0.5, 0.0, 1.0);
    if (over <= 0.0 || v_at.z < -0.02) discard;
    float lit = v_more.x, run = v_more.y, rage = v_more.z * mood.y;
    vec3 base = lin(v_color);
    if (ink > 0.0) {
        vec3 line = mix(base * 0.10, vec3(0.008, 0.006, 0.020), 0.6);
        color = vec4(sqrt(mix(line, vec3(1.0), mood.z * 0.9)), 1.0) * over;
        return;
    }
    vec3 n = normalize(v_face);
    float own = v_mat.z, thru = v_mat.w;
    float facing = clamp(dot(n, EYE), 0.0, 1.0), sun = dot(n, SUN);
    float day = smoothstep(-0.10, 1.0, sun) * 0.65 + smoothstep(0.28, 0.50, sun) * 0.35;
    vec3 around = mix(floor_light * 0.42, vec3(0.20, 0.26, 0.60), 0.5 + 0.5 * n.z) * lit * (0.5 + 0.5 * lit);
    vec3 c = base * (around + vec3(1.45, 1.34, 1.16) * day * mix(lit, 1.0, 0.40));
    c += base * thru * 0.45 * (1.0 - day) * (0.4 + 0.6 * lit);

    // nothing of it shines: only its edge catches a little of the cold light behind it
    float edge = pow(1.0 - facing, 2.6) * smoothstep(-0.10, 0.75, dot(n, BACK));
    c += base * edge * vec3(1.2, 1.3, 2.4) * mix(lit, 1.0, 0.4);
    // dull metal: each of its flat sides a tone of its own; horn, bone and fin a little deep too
    c *= v_kind == STEEL ? mix(0.34, 0.74, smoothstep(-0.1, 0.9, sun)) : v_kind == VEINS ? 1.0 : 0.82;

    if (v_kind == VEINS) {
        // each colour holds for a while: half of one and half of the other is grey
        vec3 light = run < 0.5 ? mix(lin(lights[0]), lin(lights[1]), smoothstep(0.35, 0.90, run * 2.0)) : mix(lin(lights[1]), lin(lights[2]), run * 2.0 - 1.0);
        light = mix(light, lin(rage_light), rage);
        // what runs in them runs from the tail to the hands
        float beat = 0.5 + 0.5 * sin(run * 26.0 + time * (4.0 + 5.0 * mood.y));
        float k = own * (0.35 + 0.65 * mood.x) * (0.80 + 0.45 * beat * beat);
        bool tube = v_color.r > 0.99;
        c = tube ? mix(c * 0.0, light * 1.15 + vec3(0.10) * own * own * beat, 1.0) : c * (1.0 - 0.35 * own) + light * k * 0.55;
    } else if (v_kind == LENS) {
        float open = smoothstep(0.0, 0.10, mood.w - abs(run * 2.0 - 1.0));
        vec3 light = mix(base, lin(rage_light), rage) * (1.1 + 0.9 * facing * facing);
        c = mix(vec3(0.02, 0.012, 0.05), light, open);
    } else {
        c += base * own * (v_kind == STEEL ? 1.0 : 1.5);
    }

    // sand on what stands in it
    c = mix(c, c * 0.55 + floor_light * 0.10, 1.0 - smoothstep(0.0, 0.16, v_at.z));
    // deep colours: fuller, and the darker ones darker still
    c = max(mix(vec3(dot(c, vec3(0.2126, 0.7152, 0.0722))), c, 1.18), 0.0);
    c *= mix(0.72, 1.0, smoothstep(0.0, 0.55, max(max(c.r, c.g), c.b)));
    c = mix(c, vec3(1.0), mood.z);
    // bright colours run into white, not into a flat patch
    c = c / (1.0 + max(max(c.r, c.g), c.b) * 0.16) * 1.06;
    color = vec4(pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0) * over;
}
