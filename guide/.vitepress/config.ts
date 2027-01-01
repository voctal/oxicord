import { copyFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitepress";
import { linkPreview } from "./embed.ts";
import { discord, docsRs, repository } from "./links.ts";
import { sidebarFromSummary } from "./sidebar.ts";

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
    head: [["link", { rel: "icon", href: "/favicon.ico", sizes: "16x16 32x32 48x48" }]],
    transformHead: linkPreview,
    // Link previews need a fixed URL, and imported images get a hash in their name
    buildEnd: ({ outDir }) =>
        copyFile(new URL("rscord-banner.webp", images), join(outDir, "banner.webp")),
    vite: {
        server: {
            fs: {
                // The logos are imported from docs/images, outside of the guide
                allow: [fileURLToPath(new URL("..", import.meta.url)), fileURLToPath(images)],
            },
        },
    },
    themeConfig: {
        // The logo is in theme/Layout.vue, and already contains the name
        siteTitle: false,
        nav: [
            { text: "Guide", link: "/introduction", activeMatch: "^/(?!index).+" },
            { text: "Documentation", link: docsRs },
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
            { icon: "discord", link: discord },
        ],
    },
});
