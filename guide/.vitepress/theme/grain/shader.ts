export const vertexShader = `
attribute vec2 position;

void main() {
    gl_Position = vec4(position, 0.0, 1.0);
}`;

export const fragmentShader = `
precision highp float;

uniform vec2 resolution;
uniform float ratio;
uniform float time;
uniform float corner;
uniform float ribbon;
uniform float wavelength;
uniform float level;
uniform float swell;
uniform float grain;
uniform vec3 base;
uniform vec3 start;
uniform vec3 end;
uniform vec3 light;

float random(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

// Waves in front of each other, bright at their crest and darker below
float waves(vec2 uv) {
    float x = uv.x * resolution.x / ratio / wavelength * 6.2832;
    float shade = 0.0;

    for (int i = 0; i < 4; i++) {
        float n = float(i);
        float crest = level * (1.0 - n * 0.24)
            + swell * sin(x * (0.62 + n * 0.17) + time * (0.34 + n * 0.07) + n * 2.1)
            + swell * 0.45 * sin(x * (1.31 - n * 0.13) - time * (0.27 + n * 0.05) + n * 4.7);
        float depth = (crest - uv.y) / level;
        float wave = exp(-max(depth, 0.0) * 3.2) * (0.62 + n * 0.12);
        shade = mix(shade, wave, smoothstep(-0.22, 0.04, depth));
    }

    // Fades out below a wavy line too, instead of filling the bottom
    if (ribbon > 0.5) {
        float edge = level * 0.36
            + swell * 0.7 * sin(x * 0.83 - time * 0.29 + 1.3)
            + swell * 0.3 * sin(x * 1.57 + time * 0.23 + 4.0);
        shade *= smoothstep(-0.16, 0.2, (uv.y - edge) / level);
    }

    return shade;
}

// Dark at the top left, bright at the opposite corner
float glow(vec2 uv) {
    vec2 p = uv - vec2(0.3 + 0.05 * sin(time * 0.21), 1.0);
    float shade = length(p * vec2(1.0, 1.05));
    shade += 0.06 * sin(uv.x * 5.0 + uv.y * 2.0 + time * 0.31);
    shade += 0.05 * sin(uv.y * 6.0 - uv.x * 3.0 - time * 0.24);
    return smoothstep(0.3, 1.25, shade);
}

void main() {
    vec2 uv = gl_FragCoord.xy / resolution;
    float noise = random(floor(gl_FragCoord.xy)) - 0.5;

    float shade = corner > 0.5 ? glow(uv) : waves(uv);
    // No grain on the flat parts, so they blend with the page
    shade = clamp(shade + noise * grain * smoothstep(0.0, 0.2, shade), 0.0, 1.0);

    vec3 tint = mix(start, end, smoothstep(0.1, 0.9, uv.x + noise * 0.12));
    vec3 color = mix(base, tint, smoothstep(0.0, 0.72, shade));
    // Keeps some of the tint, so each side has its own highlights
    color = mix(color, mix(tint, light, 0.65), smoothstep(0.55, 0.95, shade));

    gl_FragColor = vec4(color, 1.0);
}`;
