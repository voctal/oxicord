import { banner, discord, repository, site } from "./links.ts";

type Emoji = { name: string; id?: string };
const emojis = {
    docs: { name: "class", id: "1588392888776003697" },
    crates: { name: "crates_logo", id: "1588394454983774299" },
    github: { name: "github_logo", id: "1588392846950404208" },
    start: { name: "ferris", id: "1588394515973275658" },
    discord: { name: "discord_logo", id: "1588393111011197020" },
} satisfies Record<string, Emoji>;

const text = (content: string) => ({ type: 10, content: content.trim() });

const image = (url: string, description: string) => ({
    type: 12, // Media gallery
    items: [{ media: { url }, description }],
});

const section = (content: string, accessory: object) => ({
    type: 9,
    components: [text(content)],
    accessory,
});

const menu = (...components: object[]) => ({ type: 25, groups: [{ components }] });

const menuLink = (emoji: Emoji, label: string, description: string | undefined, url: string) => ({
    type: 26,
    style: 3,
    label,
    description,
    url,
    emoji,
});

const collapsible = (...items: object[]) => ({ type: 24, items });

const collapsibleItem = (label: string, description: string, content: string) => ({
    label,
    description,
    components: [text(content)],
});

const buttons = (...components: object[]) => ({ type: 1, components });

const linkButton = (emoji: Emoji, label: string, url: string) => ({
    type: 2,
    style: 5,
    label,
    url,
    emoji,
});

const slashCommand = `
\`\`\`rs
let context = SlashContext::new(interaction, &client.api)?;
let hello = format!("Hello, {}!", context.user.username);

context.reply_with(|r| r.content(hello)).await?;
\`\`\`
Also for autocomplete, context menus, components and modals.
`;

const crates = `
- \`rscord\`: client, API methods, interaction helpers
- \`rscord_gateway\`: sharding, resuming, compression
- \`rscord_rest\`: HTTP client for the REST API
- \`rscord_interactions\`: HTTP interactions with signature checks
- \`rscord_builders\`: commands, embeds, components
- 10+ more

[Which crates do I need?](${site}/introduction/crates)
`;

const status = `
Most crates are usable today, but there are frequent breaking changes.

[Project status](${site}/introduction/status)
`;

/**
 * See <https://docs.discord.com/developers/link-previews/component-embeds>
 */
const card = {
    type: 17, // Container
    accent_color: 0xf74c00,
    components: [
        image(banner.url, banner.alt),
        section(
            "### Build Discord bots and apps in Rust\nGateway bots, HTTP-only apps or small scripts. Everything is typed, and split into crates you can use on their own.",
            menu(
                menuLink(emojis.start, "Guide", undefined, "https://rscord.voctal.dev"),
                menuLink(emojis.docs, "Docs", undefined, "https://docs.rs/rscord"),
                menuLink(emojis.crates, "Crates", undefined, "https://crates.io/crates/rscord"),
                menuLink(emojis.github, "GitHub", undefined, repository),
            ),
        ),
        collapsible(
            collapsibleItem("Reply to a slash command", "With typed context helpers", slashCommand),
            collapsibleItem(
                "Take only the crates you need",
                "Gateway, REST, builders and more",
                crates,
            ),
            collapsibleItem("Still in development", "Project status", status),
        ),
        buttons(
            linkButton(emojis.start, "Get started", `${site}/introduction`),
            linkButton(emojis.discord, "Join our Discord", discord),
        ),
    ],
};

export function discordCardJson(): string {
    // "<" could close the script element
    const json = JSON.stringify({ component: card }).replaceAll("<", "\\u003c");
    const size = Buffer.byteLength(json);

    // Discord ignores the embed above this size
    if (size > 3000) {
        throw new Error(`The Discord card is too big: ${size} bytes, the limit is 3000`);
    }

    return json;
}
