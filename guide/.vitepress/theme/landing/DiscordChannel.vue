<script setup lang="ts">
import { withBase } from "vitepress";

defineProps<{
    channel: string;
    /**
     * The slash command the message replies to.
     */
    command?: string;
}>();
</script>

<template>
    <div class="discord">
        <div class="channel"><span aria-hidden="true">#</span> {{ channel }}</div>

        <div class="messages">
            <div class="message">
                <div v-if="command" class="usage">
                    <span class="user">Nath</span> used <span class="command">/{{ command }}</span>
                </div>
                <img class="avatar" :src="withBase('/ferris.png')" alt="" />
                <div class="body">
                    <div class="author">Ferris <span class="app">APP</span></div>
                    <slot />
                </div>
            </div>
        </div>

        <div class="composer" aria-hidden="true">Message #{{ channel }}</div>
    </div>
</template>

<style scoped>
.discord {
    --d-bg: #fff;
    --d-line: #e3e4e8;
    --d-soft: #f0f1f4;
    --d-text: #2e3035;
    --d-muted: #62656e;
    --d-link: #0b65c9;

    display: flex;
    flex-direction: column;
    width: 100%;
    max-width: 27rem;
    min-height: 19rem;
    overflow: hidden;
    border-radius: 8px;
    background: var(--d-bg);
    box-shadow: 0 1.25rem 3rem rgb(10 12 50 / 35%);
    color: var(--d-text);
    font-size: 0.9375rem;
    line-height: 1.375rem;
}

.dark .discord {
    --d-bg: #1f2024;
    --d-line: #2d2e34;
    --d-soft: #2a2b31;
    --d-text: #e0e1e5;
    --d-muted: #9b9ea8;
    --d-link: #6db3ff;
}

.channel {
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--d-line);
    font-weight: 600;
}

.channel span {
    color: var(--d-muted);
}

.messages {
    display: flex;
    flex: 1;
    flex-direction: column;
    justify-content: flex-end;
    padding: 1rem;
}

.message {
    display: grid;
    grid-template-columns: 2.5rem 1fr;
    column-gap: 0.875rem;
}

.usage {
    position: relative;
    grid-column: 2;
    margin-bottom: 0.25rem;
    color: var(--d-muted);
    font-size: 0.8125rem;
}

/* The line between the command and the avatar */
.usage::before {
    content: "";
    position: absolute;
    top: 0.6rem;
    right: calc(100% + 0.25rem);
    width: 1.75rem;
    height: 0.8rem;
    border: solid var(--d-muted);
    border-width: 2px 0 0 2px;
    border-start-start-radius: 6px;
    opacity: 0.5;
}

.user {
    color: var(--d-text);
    font-weight: 500;
}

.command {
    color: var(--d-link);
}

.avatar {
    width: 2.5rem;
    height: 2.5rem;
    padding: 0.25rem;
    border-radius: 50%;
    background: #ffffff00;
    object-fit: contain;
}

.body {
    grid-column: 2;
    min-width: 0;
}

.author {
    font-weight: 600;
}

.app {
    margin-inline-start: 0.125rem;
    padding: 0.0625rem 0.3125rem;
    border-radius: 3px;
    background: #5865f2;
    color: #fff;
    font-size: 0.6875rem;
    vertical-align: 1px;
}

.composer {
    margin: 0 1rem 1rem;
    padding: 0.625rem 1rem;
    border-radius: 8px;
    background: var(--d-soft);
    color: var(--d-muted);
}

.body :deep(p) {
    margin: 0;
}

.body :deep(.link) {
    color: var(--d-link);
}

.body :deep(.embed) {
    margin-top: 0.25rem;
    padding: 0.75rem 1rem;
    border-inline-start: 4px solid #f74c00;
    border-radius: 4px;
    background: var(--d-soft);
    font-size: 0.875rem;
}

.body :deep(.embed code) {
    padding: 0.125rem 0.25rem;
    border-radius: 3px;
    background: var(--d-line);
    font-size: 0.8125rem;
}
</style>
