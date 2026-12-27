<script setup lang="ts">
import DefaultTheme from "vitepress/theme";
import { announcement } from "../announcement.ts";
</script>

<template>
    <DefaultTheme.Layout>
        <template #layout-top>
            <a v-if="announcement.enabled" class="announcement" :href="announcement.link">
                <span class="announcement-text">{{ announcement.text }}</span>
                <span class="announcement-arrow" aria-hidden="true">→</span>
            </a>
        </template>
    </DefaultTheme.Layout>
</template>
