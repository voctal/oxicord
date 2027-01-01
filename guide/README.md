# Guide

Built with [VitePress](https://vitepress.dev). Run these from the `guide/` folder:

```sh
pnpm install # first time only
pnpm dev --open
```

Other commands:

```sh
pnpm build     # build the site to dist/
pnpm preview   # serve the built site
pnpm lint      # oxlint
pnpm fmt       # oxfmt
pnpm typecheck # tsrs
```

The pages are in `src/`.
The sidebar is generated from `src/SUMMARY.md`
(if you change the summary, you will have to restart: `pnpm dev`).

## Deploy

The site is hosted on [Orion](https://orionhost.xyz). To deploy it, run the deployment
workflow. It needs the `ORION_TOKEN` secret and the `ORION_SERVER_ID` variable
in the repository settings.

Startup commands:

```sh
pnpm install --prod --frozen-lockfile
NO_UPDATE_CHECK=1 ./node_modules/.bin/serve dist -l tcp://0.0.0.0:$SERVER_PORT
```

### Redirects

`src/public/serve.json` has the redirects.
They only work with `serve`, not with `pnpm dev` or `pnpm preview`.

## mdBook

The same pages work with [mdBook](https://rust-lang.github.io/mdBook/):

```sh
cargo install mdbook # first time only
mdbook serve --open
```

## Writing pages

### Callouts

```md
> [!NOTE]
> Extra information.

> [!TIP]
> A helpful suggestion.

> [!IMPORTANT]
> Something the reader must know.

> [!WARNING]
> Something that can go wrong.

> [!CAUTION]
> Danger: something that can cause damage.
```

There is no `[!DANGER]` type. Use `[!CAUTION]`.

### Collapsible sections

Use plain HTML. Keep the blank lines, so the Markdown inside is rendered.

````md
<details>
<summary>Show the example</summary>

Any **Markdown** works here, including code blocks:

```rust
println!("hello");
```

</details>
````

Add `open` (`<details open>`) to have it expanded by default.
