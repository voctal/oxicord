<script setup lang="ts">
import DefaultTheme from "vitepress/theme";
import logo from "../../../docs/images/rscord-text.svg";
import { announcement } from "../announcement.ts";
import GrainBackground from "./grain/GrainBackground.vue";

const waves = ["#5a1806", "#96300c", "#7c2208", "#c9521c"] as const;
</script>

<template>
    <DefaultTheme.Layout>
        <template #layout-top>
            <a v-if="announcement.enabled" class="announcement" :href="announcement.link">
                <GrainBackground
                    :colors="waves"
                    :wavelength="760"
                    :level="0.8"
                    :swell="0.18"
                    :grain="0.25"
                />
                <span class="announcement-text">{{ announcement.text }}</span>
                <svg
                    class="announcement-arrow"
                    viewBox="0 0 16 16"
                    width="14"
                    height="14"
                    aria-hidden="true"
                >
                    <path
                        d="M2.5 8h10M8.5 3.5 13 8l-4.5 4.5"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.75"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                    />
                </svg>
            </a>
        </template>
        <template #nav-bar-title-before>
            <img class="logo" :src="logo" width="671" height="187" alt="Rscord" />
        </template>
    </DefaultTheme.Layout>
</template>
