# Drizzle CSS

A classless-first CSS framework driven by CSS variables, bundled with the Rust [Lightning CSS](https://lightningcss.dev/) crate.

- **Classless by default** — bare semantic HTML renders well with zero classes or IDs.
- **Variables everywhere** — every color, size, weight, gutter, border, and radius is a CSS custom property. Override one to retheme.
- **Dark mode** — auto via `prefers-color-scheme`, with `.dark` / `.light` overrides for manual toggling.
- **Matched by structure** — patterns are recognised from the markup itself: a button-only form sits inline, a list whose items start with a checkbox (a Markdown task list) drops its bullets, an SVG in a button sits in the line, and a button holding only an icon (named by `aria-label`) is quiet.
- **Tables are plain** — add `.striped` for zebra rows and `.hover` for a row tint under the pointer; a cell with `aria-current="date"` is marked as today.
- **`.wide`** — breaks an element out of the reading column, up to `--container-width` and centred on its parent (a calendar, a wide table); use it on a child of the reading column, as inside a narrow or off-centre parent (a grid cell) it spills off the left edge. On `body`, widens the whole page.
- **Tiny** — single file, no runtime, no JS, no dependencies for consumers.

## Quick start

```html
<link rel="stylesheet" href="dist/drizzle.css">
<body>
  <h1>Hello</h1>
  <p>This page is styled. No classes were used.</p>
  <button>Go</button>
</body>
```

## Download (prebuilt)

Each tagged release publishes `drizzle.css` and `drizzle.min.css` as GitHub release assets. Pin a version or pull the latest:

```sh
# Latest
curl -O https://github.com/thombruce/drizzle/releases/latest/download/drizzle.min.css

# Pinned
curl -O https://github.com/thombruce/drizzle/releases/download/v0.1.0/drizzle.min.css
```

## Use in a Rust project

Add to `Cargo.toml`:

```toml
[dependencies]
drizzle-css = "0.1"
```

The CSS is compiled at build time and embedded as `&'static str` constants:

```rust
// Write to your output directory
std::fs::write(output_dir.join("drizzle.css"), drizzle_css::CSS_MIN)?;
```

Then reference it from generated HTML:

```html
<link rel="stylesheet" href="drizzle.css">
```

Both `drizzle_css::CSS` (readable) and `drizzle_css::CSS_MIN` (minified) are available.

## Build

The compiled CSS in `dist/` is committed, so consuming the library needs no build step — it embeds those files directly. To rebundle after editing `css/`, run the bundler (requires Rust stable; uses Lightning CSS to inline `@import`s, transform modern syntax for target browsers, and emit both readable and minified outputs):

```sh
cargo run --release --features build --bin drizzle-build
```

Produces (commit these):

- `dist/drizzle.css` — bundled, readable
- `dist/drizzle.min.css` — bundled, minified

## Demos

Live at **[drizzle.thombruce.com](https://drizzle.thombruce.com/)**, published from `main`. Locally, open any file in `demo/` in a browser:

| File | Showcases |
|---|---|
| `demo/index.html` | Overview + theme toggle |
| `demo/typography.html` | Headings, prose, code, blockquote, inline elements |
| `demo/forms.html` | Every input type, validation, buttons |
| `demo/tables.html` | Simple + captioned + zebra tables |
| `demo/lists.html` | ul, ol, dl, nested, task lists |
| `demo/palette.html` | 8 hues + 5 semantic aliases + alerts |
| `demo/components.html` | details, figure, dialog, cards, buttons |

## Customising

Override any variable on `:root`, inside `@layer tokens` (in a stylesheet loaded after Drizzle's):

```css
@layer tokens {
  :root {
    --color-link: #ff6b6b;
    --radius: 0;
    --font-family-base: "Inter", system-ui, sans-serif;
  }
}
```

Dark-theme values are single-sourced as `--dark-*` tokens, which dark mode swaps in for the light ones. Override one and both the OS-driven and `.dark`-toggled paths pick it up; these needn't be in a layer:

```css
:root {
  --dark-color-link: #ff9b9b;
}
```

Why the layer: Drizzle's rules sit in cascade layers, and dark mode's swap (`--color-link: var(--dark-color-link)`) is in the `dark` layer, after `tokens`. A light override in `@layer tokens` loses to that swap, as it should. Outside any layer it would beat the swap too, and dark mode would keep your light colours.

### Variable reference (summary)

| Group | Variables |
|---|---|
| Palette | `--color-{red,orange,yellow,green,blue,indigo,violet,pink}` |
| Semantic | `--color-{error,warning,success,info,question}`, `--color-error-text` (the error red, readable as text) |
| Surface | `--color-{bg,surface,surface-2,text,muted,border,link,link-hover,on-link}` |
| Dark | `--dark-color-{bg,surface,surface-2,text,muted,border,link,link-hover,on-link}`, `--dark-shadow{,-sm,-lg}` |
| Type | `--font-family-{sans,mono,serif,base}`, `--font-size-{xs,sm,base,lg,xl,h1..h6}` |
| Weight | `--font-weight-{light,normal,medium,bold,heading}` |
| Spacing | `--gutter-{xs,sm,md,lg,xl,2xl}` |
| Border | `--border-width-{thin,,thick}`, `--border-style`, `--border` |
| Radius | `--radius-{sm,,lg,full}` |
| Shadow | `--shadow-{sm,,lg}` |
| Layout | `--container-width`, `--content-width` |
| Icons | `--icon-size` |

See `css/tokens.css` for the full list and defaults.

For anything other than the variables, styles of your own that aren't in a layer win over Drizzle's, whatever their specificity.

Variables built from others (`--color-error-text` from `--color-error` and `--color-text`, `--color-error` from `--color-red`) are worked out on `:root`. Override the inputs on `:root` and the derived ones follow; override them on a nested element (a `.card`) and only rules using the input directly change there.

## Project layout

```
css/             # source modules (entry: drizzle.css)
src/lib.rs       # library — embeds committed dist/ as CSS and CSS_MIN constants
src/main.rs      # drizzle-build bin — bundles css/ → dist/ (needs --features build)
demo/            # demo HTML pages
dist/            # committed build output (embedded by the library)
Cargo.toml
```

## License

MIT.
