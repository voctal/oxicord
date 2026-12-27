import { readFileSync } from "node:fs";
import type { DefaultTheme } from "vitepress";

type Item = DefaultTheme.SidebarItem;

/**
 * Builds the sidebar from SUMMARY.md.
 *
 * Chapters without a path (`[Title]()`) are shown without a link.
 */
export function sidebarFromSummary(path: URL): Item[] {
    const root: Item[] = [];
    let section = root;
    let parents: { indent: number; items: Item[] }[] = [];

    for (const line of readFileSync(path, "utf8").split(/\r?\n/)) {
        const heading = /^#\s+(.+)$/.exec(line);
        if (heading) {
            section = [];
            parents = [];
            root.push({ text: heading[1], items: section });
            continue;
        }

        const chapter = /^(\s*)(?:[-*]\s+)?\[(.+)\]\((.*)\)\s*$/.exec(line);
        if (!chapter) continue;

        const [, spaces = "", text = "", target = ""] = chapter;
        const indent = spaces.length;
        const item: Item = { text };
        if (target) item.link = `/${target.replace(/^\.\//, "").replace(/\.md$/, "")}`;

        parents = parents.filter((parent) => parent.indent < indent);
        const parent = parents.at(-1);
        if (parent) {
            parent.items.push(item);
        } else {
            section.push(item);
        }

        const items: Item[] = [];
        item.items = items;
        parents.push({ indent, items });
    }

    return root.map(withoutEmptyItems);
}

function withoutEmptyItems({ items, ...item }: Item): Item {
    return items?.length ? { ...item, items: items.map(withoutEmptyItems) } : item;
}
