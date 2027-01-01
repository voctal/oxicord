<script setup lang="ts">
import "@fontsource/fira-sans/latin-600.css";
import "@fontsource/fira-sans/latin-700.css";
import { useData } from "vitepress";
import { computed, ref } from "vue";
import GrainBackground from "../grain/GrainBackground.vue";
import CratePicker from "./CratePicker.vue";
import DiscordChannel from "./DiscordChannel.vue";
import GitHubStars from "./GitHubStars.vue";
import { cratesIo, discord, docsRs, repository, repositoryName } from "../../links.ts";
import logo from "../../../../docs/images/rscord-full.svg";

const { isDark } = useData();

const heroColors = computed(() =>
    isDark.value
        ? (["#17181f", "#8f2f08", "#3d47b8", "#c9b4c4"] as const)
        : (["#ffffff", "#ffc9b0", "#c3c8ff", "#ffffff"] as const),
);
const resultColors = ["#3a45c4", "#5865f2", "#7a84ff", "#dfe2ff"] as const;
const communityColors = ["#08080f", "#4450d6", "#6f7bff", "#f1f2ff"] as const;

const examples = [
    { id: "gateway", title: "Gateway bot" },
    { id: "http", title: "HTTP-only app" },
    { id: "script", title: "Script" },
] as const;

const active = ref(0);
const tabs = ref<HTMLButtonElement[]>([]);

function select(index: number) {
    active.value = (index + examples.length) % examples.length;
    tabs.value[active.value]?.focus();
}
</script>

<template>
    <div class="landing">
        <section class="hero">
            <GrainBackground
                :colors="heroColors"
                shape="ribbon"
                :wavelength="1300"
                :level="0.42"
                :swell="0.035"
            />
            <div class="hero-text">
                <h1>Discord API libraries for Rust</h1>
                <p>
                    Build a gateway bot, an HTTP-only app or a small script. Everything is typed,
                    and split into crates you can use on their own.
                </p>
                <div class="actions">
                    <a class="button primary" href="/introduction">
                        Get started
                        <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
                            <path
                                d="M2.5 8h10M8.5 3.5 13 8l-4.5 4.5"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                            />
                        </svg>
                    </a>
                    <a class="button" :href="repository">
                        <svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true">
                            <path
                                fill="currentColor"
                                d="M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z"
                            />
                        </svg>
                        GitHub
                        <GitHubStars :repository="repositoryName" />
                    </a>
                </div>
            </div>
            <div class="hero-logo">
                <img :src="logo" width="695" height="502" alt="" />
            </div>
        </section>

        <section aria-labelledby="examples-title">
            <h2 id="examples-title" class="title">What you can build</h2>

            <div class="tabs" role="tablist" aria-labelledby="examples-title">
                <button
                    v-for="(example, index) in examples"
                    :id="`tab-${example.id}`"
                    :key="example.id"
                    ref="tabs"
                    type="button"
                    role="tab"
                    :aria-selected="active === index"
                    :aria-controls="`panel-${example.id}`"
                    :tabindex="active === index ? 0 : -1"
                    @click="active = index"
                    @keydown.left.prevent="select(index - 1)"
                    @keydown.right.prevent="select(index + 1)"
                    @keydown.home.prevent="select(0)"
                    @keydown.end.prevent="select(-1)"
                >
                    {{ example.title }}
                </button>
            </div>

            <div class="panels">
                <div class="panels-background">
                    <GrainBackground :colors="resultColors" :wavelength="700" :level="0.8" />
                </div>
                <div
                    v-for="(example, index) in examples"
                    :id="`panel-${example.id}`"
                    :key="example.id"
                    class="panel"
                    :class="{ active: active === index }"
                    role="tabpanel"
                    :aria-labelledby="`tab-${example.id}`"
                >
                    <div class="code vp-doc">
                        <slot :name="example.id" />
                    </div>
                    <div class="result">
                        <DiscordChannel
                            v-if="example.id === 'gateway'"
                            channel="general"
                            command="hello"
                        >
                            <p>Hello, Nath!</p>
                        </DiscordChannel>
                        <DiscordChannel
                            v-else-if="example.id === 'http'"
                            channel="rust"
                            command="crate"
                        >
                            <div class="embed">
                                <strong>Important message</strong>
                                <p>
                                    rscord is a cool crate (maybe)
                                </p>
                            </div>
                        </DiscordChannel>
                        <DiscordChannel v-else channel="releases">
                            <p>
                                <strong>v2.4.0</strong> is live!
                                <span class="link">Read the changelog</span>
                            </p>
                        </DiscordChannel>
                    </div>
                </div>
            </div>
        </section>

        <section aria-labelledby="crates-title">
            <div class="title">
                <h2 id="crates-title">Take only the crates you need</h2>
                <p>Select them here, then paste the result in your project.</p>
            </div>
            <CratePicker />
        </section>

        <section class="status" aria-labelledby="status-title">
            <div class="status-text">
                <h2 id="status-title">Still in development</h2>
                <p>
                    Most crates are usable, but there are frequent breaking changes and some
                    features are missing.
                </p>
                <a class="button" href="/introduction/status">See the project status</a>
            </div>
            <div>
                <h3>Some working things</h3>
                <ul>
                    <li>REST API methods and interaction helpers</li>
                    <li>Gateway with sharding, resuming and compression</li>
                    <li>Builders for commands, embeds, components and modals</li>
                    <li>HTTP interactions with signature checks</li>
                </ul>
            </div>
            <div>
                <h3>Some missing things</h3>
                <ul class="missing">
                    <li>REST rate limits</li>
                    <li>Caching every resource</li>
                    <li>Voice audio</li>
                    <li>Pagination and a framework</li>
                </ul>
            </div>
        </section>

        <section class="community">
            <div class="community-card">
                <GrainBackground :colors="communityColors" shape="corner" :grain="0.3" />
                <h2>Come build with us</h2>
                <p>
                    Ask for help, report what's missing, or see how
                    <a href="https://github.com/orionhosting/orion-bot">Orion Bot</a> uses Rscord.
                </p>
                <a class="button on-discord" :href="discord">Join the Discord server</a>
            </div>
        </section>

        <footer class="footer">
            <span>Rscord is open source, under the Apache 2.0 license.</span>
            <a :href="cratesIo">crates.io</a>
            <a :href="docsRs">docs.rs</a>
            <a :href="repository">GitHub</a>
            <a :href="discord">Discord</a>
        </footer>
    </div>
</template>

<style scoped>
.landing {
    --rust: #f74c00;
    --rust-text: #b83800;
    --on-rust: #210a00;
    --discord: #5865f2;
    --discord-text: #4350d8;
    --gutter: 1.5rem;
    --display: "Fira Sans", var(--vp-font-family-base);

    max-width: var(--vp-layout-max-width);
    margin-inline: auto;
    color: var(--vp-c-text-1);
}

.dark .landing {
    --rust-text: #ff8a57;
    --discord-text: #a3abff;
}

.landing :deep(.visually-hidden) {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
}

section {
    border-bottom: var(--frame-border);
}

h1,
h2 {
    margin: 0;
    font-family: var(--display);
    font-weight: 700;
    letter-spacing: -0.02em;
    text-wrap: balance;
}

h1 {
    font-size: clamp(2.75rem, 5.6vw, 5rem);
    line-height: 1.02;
}

h2 {
    font-size: clamp(1.875rem, 1.5rem + 1.4vw, 2.75rem);
    line-height: 1.1;
}

h3 {
    margin: 0 0 1rem;
    font-size: 1rem;
    font-weight: 600;
}

p {
    margin: 0;
    text-wrap: pretty;
}

.title {
    padding: clamp(3rem, 6vw, 5rem) var(--gutter) 2rem;
}

.title p {
    margin-top: 0.75rem;
    color: var(--vp-c-text-2);
    font-size: 1.0625rem;
}

/* Buttons */

.actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
}

.button {
    display: inline-flex;
    align-items: center;
    gap: 0.625rem;
    min-height: 3rem;
    padding: 0 1rem;
    border: 1px solid var(--vp-c-divider);
    border-radius: 6px;
    background: var(--vp-c-bg);
    color: var(--vp-c-text-1);
    font-weight: 600;
    transition:
        background-color 0.15s,
        border-color 0.15s;
}

.button:hover {
    border-color: var(--vp-c-text-3);
}

.button.primary {
    border-color: var(--vp-c-text-1);
    background: var(--vp-c-text-1);
    color: var(--vp-c-bg);
}

.button.primary svg {
    transition: transform 0.2s;
}

.button.primary:hover svg {
    transform: translateX(3px);
}

.landing :deep(:is(a, button):focus-visible) {
    outline: 2px solid var(--rust);
    outline-offset: 2px;
}

/* Hero */

/* The waves separate it from the next section, instead of a line */
.hero {
    border-bottom: 0;
    position: relative;
    display: grid;
}

/* The waves keep the same height when the hero gets taller, on small screens */
.hero .grain {
    /* The bottom of the canvas is empty, so it can go over the next section */
    inset-block: auto -3rem;
    height: min(100%, 24rem);
}

.hero-text {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: clamp(3rem, 6vw, 5rem) var(--gutter);
}

.hero-text p {
    max-width: 34rem;
    margin: 1.5rem 0 2.25rem;
    color: var(--vp-c-text-2);
    font-size: 1.1875rem;
    line-height: 1.6;
}

.hero-logo {
    position: relative;
    display: grid;
    place-items: center;
    padding: 0 var(--gutter) 11rem;
}

.hero-logo img {
    width: min(100%, 32rem);
    height: auto;
}

/* Examples */

.tabs {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    border-block: var(--frame-border);
}

.tabs button {
    padding: 1rem 0.5rem;
    color: var(--vp-c-text-2);
    font-size: 0.9375rem;
    font-weight: 600;
    transition: color 0.15s;
}

.tabs button + button {
    border-inline-start: var(--frame-border);
}

.tabs button:hover {
    color: var(--vp-c-text-1);
}

.tabs button[aria-selected="true"] {
    box-shadow: inset 0 -3px var(--rust);
    color: var(--vp-c-text-1);
}

.tabs button:focus-visible {
    outline-offset: -4px;
}

/* All the panels are in the same cell, so changing tab doesn't move the page */
.panels {
    position: relative;
    display: grid;
}

/* Behind the message, the code covers the rest */
.panels-background {
    position: absolute;
    inset: auto 0 0;
    height: 28rem;
    background: var(--discord);
}

.panel {
    position: relative;
    display: grid;
    grid-area: 1 / 1;
    grid-template-rows: 1fr auto;
    grid-template-columns: minmax(0, 1fr);
    visibility: hidden;
}

.panel.active {
    visibility: visible;
}

.code {
    background: var(--vp-code-block-bg);
}

.code :deep(div[class*="language-"]) {
    height: 100%;
    margin: 0;
    border-radius: 0;
}

.code :deep(pre code) {
    padding-inline: var(--gutter);
}

.result {
    display: grid;
    place-items: center;
    padding: 2.5rem var(--gutter);
}

/* Status */

.status {
    display: grid;
    gap: 2.5rem;
    padding: clamp(3rem, 6vw, 5rem) var(--gutter);
}

.status-text p {
    max-width: 28rem;
    margin: 1rem 0 1.75rem;
    color: var(--vp-c-text-2);
}

.status ul {
    margin: 0;
    padding: 0;
    list-style: none;
}

.status li {
    position: relative;
    padding: 0.625rem 0 0.625rem 1.75rem;
    border-top: var(--frame-border);
    font-size: 0.9375rem;
}

.status li::before {
    content: "";
    position: absolute;
    top: 1.0625rem;
    left: 0.125rem;
    width: 0.625rem;
    height: 0.625rem;
    border: 2px solid var(--rust);
    border-radius: 50%;
    background: var(--rust);
}

.status .missing li::before {
    border-color: var(--vp-c-text-3);
    background: none;
}

/* Community */

.community {
    padding: 0.5rem;
}

.community-card {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: center;
    min-height: 26rem;
    padding: 3rem calc(var(--gutter) - 0.5rem);
    overflow: hidden;
    border-radius: 6px;
    background: linear-gradient(150deg, #08080f 30%, #4450d6 75%, #a9b0ff);
    color: #fff;
}

.community-card > :not(canvas) {
    position: relative;
}

.community h2 {
    font-size: clamp(2.25rem, 1.5rem + 2.6vw, 3.75rem);
}

.community p {
    max-width: 30rem;
    margin: 1rem 0 2rem;
    font-size: 1.0625rem;
}

.community p a {
    text-decoration: underline;
    text-underline-offset: 3px;
}

.community a:focus-visible {
    outline-color: #fff;
}

.on-discord,
.on-discord:hover {
    border-color: #fff;
    background: #fff;
    color: #2a339c;
}

.on-discord:hover {
    background: #e6e8ff;
}

.footer {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1.5rem;
    padding: 1.5rem var(--gutter);
    color: var(--vp-c-text-2);
    font-size: 0.875rem;
}

.footer span {
    margin-inline-end: auto;
}

.footer a:hover {
    color: var(--vp-c-text-1);
}

@media (min-width: 48rem) {
    .landing {
        --gutter: 2rem;
    }

    .button {
        padding-inline: 1.25rem;
    }
}

@media (min-width: 60rem) {
    .hero {
        grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
        min-height: min(41rem, 80vh);
    }

    /* Leaves room for the waves */
    .hero-text,
    .hero-logo {
        padding-block: 4rem 9rem;
    }

    .panels-background {
        inset: 0 0 0 60%;
        height: auto;
    }

    .panel {
        grid-template-rows: auto;
        grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    }

    /* Keeps the message in view while scrolling the code */
    .result {
        align-items: start;
        padding-block: 4rem;
    }

    .result > * {
        position: sticky;
        top: calc(var(--vp-layout-top-height, 0px) + var(--vp-nav-height) + 4rem);
    }

    .status {
        grid-template-columns: 5fr 4fr 3fr;
    }
}
</style>

<style>
/* The "Return to top" bar on small screens is only useful in the guide */
.Layout:has(.landing) .VPLocalNav {
    display: none;
}
</style>
