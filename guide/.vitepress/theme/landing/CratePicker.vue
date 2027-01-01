<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from "vue";
import { cratesIo, docsRs } from "../../links.ts";

interface Crate {
    name: string;
    details: string;
    tokio?: boolean;
}

const version = "0.1";

const crates: Crate[] = [
    { name: "rscord", details: "Client, API methods, interaction helpers", tokio: true },
    { name: "rscord_api_types", details: "Discord objects, routes and events" },
    { name: "rscord_gateway", details: "Gateway connection and sharding", tokio: true },
    { name: "rscord_rest", details: "HTTP client for the REST API", tokio: true },
    { name: "rscord_builders", details: "Commands, embeds, components" },
    { name: "rscord_interactions", details: "Verified HTTP interactions" },
    { name: "rscord_collectors", details: "Collect messages and interactions", tokio: true },
    { name: "rscord_cache", details: "Cache with your own models", tokio: true },
    { name: "rscord_formatters", details: "Mentions, timestamps, markdown" },
    { name: "rscord_snowflake", details: "Typed IDs" },
    { name: "rscord_cdn", details: "CDN URLs" },
    { name: "rscord_patterns", details: "Regexes for Discord formats" },
    { name: "rscord_utils", details: "Utilities to build a bot" },
];

const picked = ref(["rscord", "rscord_api_types", "rscord_gateway", "rscord_builders"]);

const dependencies = computed(() => {
    const selected = crates.filter((crate) => picked.value.includes(crate.name));

    const lines = selected.map(({ name }) => {
        const gateway = name === "rscord_api_types" && picked.value.includes("rscord_gateway");
        return { name, version, features: gateway ? ["gateway"] : [] };
    });

    if (selected.some((crate) => crate.tokio)) {
        lines.push({ name: "tokio", version: "1", features: ["macros", "rt-multi-thread"] });
    }

    return lines;
});

const list = (features: string[]) => features.map((feature) => `"${feature}"`).join(", ");

const toml = computed(() =>
    [
        "[dependencies]",
        ...dependencies.value.map(({ name, version, features }) =>
            features.length
                ? `${name} = { version = "${version}", features = [${list(features)}] }`
                : `${name} = "${version}"`,
        ),
        "",
    ].join("\n"),
);

const copyLabel = ref("Copy");
let timer: ReturnType<typeof setTimeout> | undefined;

async function copy() {
    try {
        await navigator.clipboard.writeText(toml.value);
        copyLabel.value = "Copied";
    } catch {
        copyLabel.value = "Copy failed";
    }

    clearTimeout(timer);
    timer = setTimeout(() => (copyLabel.value = "Copy"), 2000);
}

onBeforeUnmount(() => clearTimeout(timer));
</script>

<template>
    <div class="picker">
        <fieldset class="crates">
            <legend class="visually-hidden">Crates to add</legend>
            <label v-for="crate in crates" :key="crate.name" class="crate">
                <input v-model="picked" type="checkbox" :value="crate.name" />
                <span class="crate-name">{{ crate.name }}</span>
                <span class="crate-details">{{ crate.details }}</span>
            </label>
        </fieldset>

        <div class="output">
            <div class="file">
                <div class="file-bar">
                    <span>Cargo.toml</span>
                    <button type="button" class="copy-toml" aria-live="polite" @click="copy">
                        {{ copyLabel }}
                    </button>
                </div>
                <!-- prettier-ignore -->
                <pre tabindex="0" aria-label="Cargo.toml dependencies"><code><span class="line"><b>[dependencies]</b></span><span v-for="it in dependencies" :key="it.name" class="line"><b>{{ it.name }}</b> = <template v-if="it.features.length">{ version = <i>"{{ it.version }}"</i>, features = [<i>{{ list(it.features) }}</i>] }</template><i v-else>"{{ it.version }}"</i></span></code></pre>
            </div>
            <p class="note">
                Every crate is on
                <a :href="cratesIo">crates.io</a>, and its documentation on
                <a :href="docsRs">docs.rs</a>.
            </p>
        </div>
    </div>
</template>

<style scoped>
.picker {
    display: grid;
    border-top: var(--frame-border);
}

.crates {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
}

.crate {
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 0.875rem;
    align-items: center;
    padding: 0.625rem var(--gutter);
    border-bottom: var(--frame-border);
    cursor: pointer;
    transition: background-color 0.15s;
}

.crate:hover {
    background: var(--vp-c-bg-soft);
}

.crate:has(:focus-visible) {
    outline: 2px solid var(--rust);
    outline-offset: -2px;
}

.crate input {
    appearance: none;
    display: grid;
    place-items: center;
    width: 1.125rem;
    height: 1.125rem;
    border: 1.5px solid var(--vp-c-text-3);
    border-radius: 3px;
    outline: none;
    cursor: pointer;
}

.crate input:checked {
    border-color: var(--rust);
    background: var(--rust);
}

.crate input:checked::before {
    content: "";
    width: 0.3125rem;
    height: 0.625rem;
    margin-top: -0.125rem;
    border: solid var(--on-rust);
    border-width: 0 2px 2px 0;
    transform: rotate(45deg);
}

.crate-name {
    font-family: var(--vp-font-family-mono);
    font-size: 0.875rem;
    font-weight: 600;
}

.crate-details {
    grid-column: 2;
    color: var(--vp-c-text-2);
    font-size: 0.875rem;
    line-height: 1.375rem;
}

.output {
    min-width: 0;
    padding: var(--gutter);
}

.file {
    overflow: hidden;
    border: var(--frame-border);
    border-radius: 6px;
    background: var(--vp-code-block-bg);
}

.file-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.5rem 0.5rem 0.5rem 1.25rem;
    border-bottom: var(--frame-border);
    color: var(--vp-c-text-2);
    font-family: var(--vp-font-family-mono);
    font-size: 0.8125rem;
}

.copy-toml {
    min-width: 5rem;
    padding: 0.25rem 0.75rem;
    border: var(--frame-border);
    border-radius: 4px;
    background: var(--vp-c-bg);
    color: var(--vp-c-text-1);
    font-family: var(--vp-font-family-base);
    font-weight: 500;
}

.copy-toml:hover {
    border-color: var(--vp-c-text-3);
}

pre {
    margin: 0;
    padding: 1.25rem 0;
    overflow-x: auto;
    scrollbar-width: thin;
    font-family: var(--vp-font-family-mono);
    font-size: 0.8125rem;
    line-height: 1.75;
}

code {
    display: block;
    width: fit-content;
    padding-inline: 1.25rem;
}

.line {
    display: block;
    white-space: pre;
}

.line b {
    color: var(--rust-text);
    font-weight: 500;
}

.line i {
    color: var(--discord-text);
    font-style: normal;
}

.note {
    margin: 1rem 0 0;
    color: var(--vp-c-text-2);
    font-size: 0.875rem;
}

.note a {
    color: var(--vp-c-text-1);
    text-decoration: underline;
    text-underline-offset: 3px;
}

@media (min-width: 40rem) {
    .crate {
        grid-template-columns: auto 12.5rem 1fr;
    }

    .crate-details {
        grid-column: auto;
    }
}

@media (min-width: 60rem) {
    .picker {
        grid-template-columns: minmax(0, 5fr) minmax(0, 6fr);
    }

    .crates {
        border-inline-end: var(--frame-border);
    }

    .crate {
        grid-template-columns: auto 1fr;
    }

    .crate-details {
        grid-column: 2;
    }

    .crate:last-child {
        border-bottom: 0;
    }

    .file {
        position: sticky;
        top: calc(var(--vp-layout-top-height, 0px) + var(--vp-nav-height) + var(--gutter));
    }
}

@media (min-width: 75rem) {
    .crate {
        grid-template-columns: auto 12.5rem 1fr;
    }

    .crate-details {
        grid-column: auto;
    }
}
</style>
