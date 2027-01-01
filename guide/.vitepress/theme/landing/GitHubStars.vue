<script setup lang="ts">
import { onMounted, ref } from "vue";

const props = defineProps<{ repository: string }>();

const stars = ref<number>();
const format = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 });

// GitHub allows 60 requests per hour without a token, so keep the count cached for the session
onMounted(async () => {
    const key = `stars:${props.repository}`;

    try {
        const saved = sessionStorage.getItem(key);
        if (saved) {
            stars.value = Number(saved);
            return;
        }

        const response = await fetch(`https://api.github.com/repos/${props.repository}`);
        if (!response.ok) return;

        const { stargazers_count: count } = await response.json();
        if (typeof count !== "number") return;

        stars.value = count;
        sessionStorage.setItem(key, String(count));
    } catch {
        // The button works without the count
    }
});
</script>

<template>
    <span v-if="stars !== undefined" class="stars">
        <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
            <path
                fill="currentColor"
                d="M8 .25a.75.75 0 0 1 .673.418l1.882 3.815 4.21.612a.75.75 0 0 1 .416 1.279l-3.046 2.97.719 4.192a.751.751 0 0 1-1.088.791L8 12.347l-3.766 1.98a.75.75 0 0 1-1.088-.79l.72-4.194L.818 6.374a.75.75 0 0 1 .416-1.28l4.21-.611L7.327.668A.75.75 0 0 1 8 .25Z"
            />
        </svg>
        {{ format.format(stars) }}
        <span class="visually-hidden">{{ stars === 1 ? "star" : "stars" }}</span>
    </span>
</template>

<style scoped>
.stars {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    margin-inline-start: 0.25rem;
    color: var(--vp-c-text-2);
    font-weight: 500;
    font-variant-numeric: tabular-nums;
}
</style>
