<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { fragmentShader, vertexShader } from "./shader.ts";

const props = withDefaults(
    defineProps<{
        /**
         * `#rrggbb` (colors: background, left side, right side, brightest parts)
         */
        colors: readonly [string, string, string, string];
        /**
         * "ribbon" is "waves" with a wavy bottom edge.
         */
        shape?: "waves" | "ribbon" | "corner";
        /**
         * Width of a wave in pixels.
         */
        wavelength?: number;
        /**
         * Height of the waves, from 0 to 1.
         */
        level?: number;
        /**
         * How much the waves move up and down, from 0 to 1.
         */
        swell?: number;
        grain?: number;
        speed?: number;
    }>(),
    { shape: "waves", wavelength: 900, level: 0.5, swell: 0.08, grain: 0.35, speed: 1 },
);

/**
 * It moves slowly, so it doesn't need all the frames of the screen.
 */
const frameTime = 1000 / 30;

const canvas = ref<HTMLCanvasElement>();
const ready = ref(false);

let gl: WebGLRenderingContext | null = null;
let program: WebGLProgram | null = null;
let frame = 0;
let time = 20;
let last = 0;
let visible = false;
let motion: MediaQueryList | undefined;
let resizeObserver: ResizeObserver | undefined;
let visibilityObserver: IntersectionObserver | undefined;

function createProgram(gl: WebGLRenderingContext) {
    const program = gl.createProgram();

    for (const [type, source] of [
        [gl.VERTEX_SHADER, vertexShader],
        [gl.FRAGMENT_SHADER, fragmentShader],
    ] as const) {
        const shader = gl.createShader(type);
        if (!shader) return null;
        gl.shaderSource(shader, source);
        gl.compileShader(shader);
        gl.attachShader(program, shader);
    }

    gl.linkProgram(program);
    return gl.getProgramParameter(program, gl.LINK_STATUS) ? program : null;
}

/**
 * Returns whether the background can be drawn (Without WebGL, the CSS background stays).
 */
function setup() {
    gl = canvas.value?.getContext("webgl", { alpha: false, antialias: false }) ?? null;
    program = gl && createProgram(gl);
    if (!gl || !program) return false;

    gl.useProgram(program);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    // One triangle on the whole canvas
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(gl.getAttribLocation(program, "position"), 2, gl.FLOAT, false, 0, 0);
    return true;
}

function setNumber(name: string, value: number) {
    if (gl && program) gl.uniform1f(gl.getUniformLocation(program, name), value);
}

function setColor(name: string, hex: string) {
    const value = Number.parseInt(hex.slice(1), 16);
    if (gl && program) {
        gl.uniform3f(
            gl.getUniformLocation(program, name),
            ((value >> 16) & 255) / 255,
            ((value >> 8) & 255) / 255,
            (value & 255) / 255,
        );
    }
}

/**
 * Sends the size and the options to the shader, only needed when they change.
 */
function update() {
    const element = canvas.value;
    if (!gl || !program || !element?.clientWidth) return;

    const ratio = Math.min(window.devicePixelRatio, 1.5);
    element.width = Math.round(element.clientWidth * ratio);
    element.height = Math.round(element.clientHeight * ratio);
    gl.viewport(0, 0, element.width, element.height);
    gl.uniform2f(gl.getUniformLocation(program, "resolution"), element.width, element.height);

    setNumber("ratio", ratio);
    setNumber("corner", props.shape === "corner" ? 1 : 0);
    setNumber("ribbon", props.shape === "ribbon" ? 1 : 0);
    setNumber("wavelength", props.wavelength);
    setNumber("level", props.level);
    setNumber("swell", props.swell);
    setNumber("grain", props.grain);
    setColor("base", props.colors[0]);
    setColor("start", props.colors[1]);
    setColor("end", props.colors[2]);
    setColor("light", props.colors[3]);
    draw();
}

function draw() {
    if (!gl) return;
    setNumber("time", time);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    ready.value = true;
}

function loop(now: number) {
    frame = requestAnimationFrame(loop);

    const elapsed = now - last;
    if (elapsed < frameTime - 2) return;

    // After a pause, continue from the same place
    time += (Math.min(elapsed, 100) / 1000) * props.speed;
    last = now;
    draw();
}

/**
 * Only animates on screen, and when the visitor didn't ask for less motion.
 */
function play() {
    cancelAnimationFrame(frame);
    if (gl && visible && !motion?.matches) frame = requestAnimationFrame(loop);
}

function onContextLost() {
    cancelAnimationFrame(frame);
    gl = null;
    ready.value = false;
}

onMounted(() => {
    if (!canvas.value || !setup()) return;

    motion = matchMedia("(prefers-reduced-motion: reduce)");
    motion.addEventListener("change", play);

    resizeObserver = new ResizeObserver(update);
    resizeObserver.observe(canvas.value);

    visibilityObserver = new IntersectionObserver(([entry]) => {
        visible = entry?.isIntersecting ?? false;
        play();
    });
    visibilityObserver.observe(canvas.value);
});

watch(() => ({ ...props }), update);

onBeforeUnmount(() => {
    cancelAnimationFrame(frame);
    motion?.removeEventListener("change", play);
    resizeObserver?.disconnect();
    visibilityObserver?.disconnect();
    gl?.getExtension("WEBGL_lose_context")?.loseContext();
    gl = null;
});
</script>

<template>
    <canvas
        ref="canvas"
        class="grain"
        :class="{ ready }"
        aria-hidden="true"
        @webglcontextlost="onContextLost"
    />
</template>

<style scoped>
.grain {
    position: absolute;
    inset: 0;
    display: block;
    width: 100%;
    height: 100%;
    opacity: 0;
    transition: opacity 0.6s;
    pointer-events: none;
}

.grain.ready {
    opacity: 1;
}
</style>
