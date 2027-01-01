import type { HeadConfig, TransformContext } from "vitepress";
import { discordCardJson } from "./discord-card.ts";
import { banner, site } from "./links.ts";

/**
 * - Open Graph tags on every page
 *
 * - Discord embed on the home page
 */
export function linkPreview({
    page,
    pageData,
    title,
    description,
}: TransformContext): HeadConfig[] {
    // "page" is the path of the Markdown file
    if (page === "404.md") return [];

    const isHome = page === "index.md";
    const path = page.replace(/(^|\/)index\.md$/, "$1").replace(/\.md$/, "");
    const property = (name: string, content: string): HeadConfig => [
        "meta",
        { property: name, content },
    ];

    const head: HeadConfig[] = [
        property("og:site_name", "Rscord"),
        property("og:type", "website"),
        property("og:title", isHome ? title : pageData.title),
        property("og:description", description),
        property("og:url", `${site}/${path}`),
        property("og:image", banner.url),
        property("og:image:width", banner.width),
        property("og:image:height", banner.height),
        property("og:image:alt", banner.alt),
        ["meta", { name: "twitter:card", content: "summary_large_image" }],
    ];

    if (isHome) {
        head.push([
            "script",
            { id: "discord:component-embed", type: "application/json" },
            discordCardJson(),
        ]);
    }

    return head;
}
