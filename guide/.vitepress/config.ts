import { copyFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitepress";
import { linkPreview } from "./embed.ts";
import { sidebarFromSummary } from "./sidebar.ts";

const repository = "https://github.com/voctal/rscord";

const images = new URL("../../docs/images/", import.meta.url);

export default defineConfig({
    title: "Rscord",
    description: "Rust libraries to interact with the Discord API",
    lang: "en",
    srcDir: "src",
    outDir: "dist",
    srcExclude: ["SUMMARY.md"],
    cleanUrls: true,
    // TODO: remove this when the guide is finished
    ignoreDeadLinks: true,
    transformHead: linkPreview,
    // Link previews need a fixed URL, and imported images get a hash in their name
    buildEnd: ({ outDir }) =>
        copyFile(new URL("rscord-banner.webp", images), join(outDir, "banner.webp")),
    vite: {
        server: {
            fs: {
                // The logo is imported from the rscord crate, outside of the guide
                allow: [fileURLToPath(new URL("..", import.meta.url)), fileURLToPath(images)],
            },
        },
    },
    themeConfig: {
        // The logo is in theme/Layout.vue, and already contains the name
        siteTitle: false,
        nav: [
            { text: "Guide", link: "/introduction", activeMatch: "^/(?!index).+" },
            { text: "Documentation", link: "https://docs.rs/rscord" },
            {
                text: "Resources",
                items: [
                    { text: "Discord API docs", link: "https://discord.com/developers/docs" },
                    { text: "Rust Book", link: "https://doc.rust-lang.org/stable/book" },
                ],
            },
        ],
        sidebar: sidebarFromSummary(new URL("../src/SUMMARY.md", import.meta.url)),
        outline: "deep",
        search: { provider: "local" },
        editLink: { pattern: `${repository}/edit/main/guide/src/:path` },
        socialLinks: [
            { icon: "github", link: repository },
            { icon: "discord", link: "https://discord.gg/aWQYDpxRmG" },
        ],
    },
});
