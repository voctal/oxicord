import { defineConfig } from "vitepress";
import { sidebarFromSummary } from "./sidebar.ts";

const repository = "https://github.com/voctal/oxicord";

export default defineConfig({
    title: "Oxicord",
    description: "Rust libraries to interact with the Discord API",
    lang: "en",
    srcDir: "src",
    outDir: "dist",
    srcExclude: ["SUMMARY.md"],
    cleanUrls: true,
    // TODO: remove this when the guide is finished
    ignoreDeadLinks: true,
    themeConfig: {
        logo: "/ferris.png",
        nav: [
            { text: "Guide", link: "/introduction", activeMatch: "^/(introduction|app)" },
            { text: "Installation", link: "/setup/rust", activeMatch: "^/setup" },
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
