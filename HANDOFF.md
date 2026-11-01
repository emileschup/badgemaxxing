# badgemaxxing: handoff

Status as of 26 Oct 2026. Everything below is on `main` (6 commits). Nothing is deployed yet and nothing has been pushed to GitHub.

## What it is

README badges where **the URL is the badge**: `/badge/<label>-<message>-<color>.svg?style=…&anim=…`. The URL carries the text, colors, style and animations, and the server draws the SVG on request. There's also a gallery of 318 ready-made badges and a builder that writes the link for you.

## Architecture (the one rule that shapes everything)

**The server does the minimum; the browser does everything else.**

- **Server** (`crates/server`, Rust + axum): turns a badge URL into an SVG, because GitHub fetches README images itself and the browser can't help there. It also serves the page's 4 static files and `/healthz`.
- **Browser** (`crates/web`, Rust compiled to WebAssembly): gallery, search, builder, every preview and link building. Browsing and building send **zero** badge requests. The only request is one startup check that lights the "● live" indicator.
- **Shared** (`crates/core`): the renderer, URL parse/build, catalog and snippets. It does no I/O, compiles for both native and wasm32, and means the preview is *exactly* what the server draws (tested byte for byte).

There is no hand-written JavaScript. The only JS is wasm-bindgen's generated loader (~24 KB) plus one `init()` line in `index.html`.

```
crates/core     render.rs (SVG + animations), uri.rs (parse/build), catalog.rs, share.rs
  data/         catalog.txt (317 built-in), community.txt (PR-able), compiled in
  tests/        golden.json + golden.rs, animations.rs
crates/server   app.rs (routes, headers), main.rs (env, graceful shutdown), tests/http.rs
crates/web      state.rs (all page logic, tested natively), app.rs (DOM wiring), static/ (index.html, style.css)
xtask           cargo xtask web (build wasm into dist/) | cargo xtask dev (build + run server)
```

## Run and test

```sh
rustup target add wasm32-unknown-unknown   # once
cargo xtask dev                            # http://localhost:8787
cargo test --workspace                     # 72 tests
cargo clippy --workspace --all-targets -- -D warnings
cargo xtask web                            # wasm must compile (CI does this too)
```

Env vars: `PORT` (8787), `HOST` (0.0.0.0), `STATIC_DIR` (dist), `PUBLIC_URL` (https://badgemaxxing.com/, the root written into links in `/llms.txt` and `.json` badges).

**AI agents (hidden from users):** `/llms.txt` (URL format, every animation, logo, color) and `/llms-full.txt` (+ the whole gallery with links) are generated from the renderer's own tables in `core/src/ai.rs`, so they can't drift. Any badge link with `.json` instead of `.svg` returns what it means plus its canonical link and Markdown. The only trace on the page is a `<link rel="alternate">` in `<head>`. Docker: `docker build -t badgemaxxing . && docker run -p 8787:8787 badgemaxxing`.

## What's been verified

| Check | Result |
|---|---|
| `cargo test --workspace` | 72 pass (core 34, animations 10, golden 2, http 13, web 13) |
| clippy `-D warnings`, `fmt --check` | clean, whole workspace incl. xtask |
| Golden output | 199 URLs render the exact SVG the original JS renderer produced; the link builder reproduces each URL |
| Catalog port | all 1,272 catalog renders (318 × 4 styles) identical to the old JS output (one-off check, not in the suite) |
| Animations | all 64 combinations × 4 styles × tricky text parse as XML with consistent ids/`url(#)`/keyframes/reduced-motion; two deliberate mutations were caught |
| Real browser (Playwright + Chromium) | 32 gallery/builder checks + 19 animation checks pass: every animation moves inside an `<img>`, "reduce motion" freezes them, the page makes exactly 1 badge request, no console errors, no horizontal scroll at 375 px |

The Playwright scripts were throwaway and are **not in the repo**. Worth adding (see next steps).

## Not verified yet (do these first)

1. **The official toolchain path.** The sandbox couldn't download the `wasm32` target, so the wasm was built with Ubuntu's rustc 1.91 + a patched rust-src + `-Zbuild-std` + `wasm-ld`. The code needed no changes for that, but `rustup target add` + `cargo xtask web` (what CI, Docker and users run) has never actually run.
2. **Docker build.** There was no Docker daemon in the sandbox.
3. **GitHub workflows** (`ci.yml`, `docker.yml`, `pages.yml`): written, never run.
4. **Animated badges on a real GitHub README.** Other people use CSS-animated SVGs on GitHub profiles, so it's expected to work, but GitHub's image proxy (camo) hasn't been tried. Quick test: `cloudflared tunnel --url http://localhost:8787`, then put the tunnel URL in a README.

## Decisions and why

- **Links are versioned (`/badge/v1/...`, `/badge/v1.svg?...`)** so a badge never changes after it's pasted. Unversioned links mean "the newest" and may change. Changing how existing badges look means a new version gated on `BadgeOpts::render_version()`; v1 is pinned by `tests/golden.json` (still) and `tests/frozen_v1.txt` (animated, append-only via `cargo test -p badgemaxxing-core --test frozen -- --ignored`).
- **URL format follows shields.io** (`_` = space, `--` = `-`, `__` = `_`) so it's familiar.
- **Still badges are frozen byte-for-byte** (`tests/golden.json`). A golden failure means existing badges in people's READMEs would change. **Don't regenerate it** to make a test pass.
- **Animations are an opt-in separate code path** in `render.rs`. Each one owns its own element/property, which is why any combination stacks. There's no limit on how many, by the owner's request. The URL list is canonical (sorted in `Anim::ALL` order, deduped, unknown names ignored) so equal badges share one link and one cache entry.
- **Errors are badges** (red, HTTP 400), so a typo shows something readable instead of a broken image.
- **Security headers on SVGs:** a CSP that blocks scripts (`style-src 'unsafe-inline'` is required for animations), `nosniff`, CORS `*`, and a day of edge caching. All text is XML-escaped and capped (label 60, message 100).
- **The catalog lives in text files** (`label|message|color|emoji`; community adds `|author`), validated by `cargo test` with file:line errors. Catalog entries are still badges; the format has no animation column.
- **No JS by design.** The old Node CLI, the JS GitHub Action and the static `/badges/<name>.svg` files were removed in that move.

## Gotchas (each cost time once)

- **wasm-bindgen as a library** (`xtask`) defaults to omitting the default `.wasm` path, unlike the CLI. Without `.omit_default_module_path(false)`, `init()` has nothing to fetch and the page sits on "Loading…".
- **`wasm-bindgen` and `wasm-bindgen-cli-support` must be the exact same version** (pinned `=0.2.129` in the root `Cargo.toml`). Bump them together.
- **Emoji in URLs must be percent-encoded.** Browsers do this, but some HTTP stacks reject raw UTF-8 in the request line. The builder encodes for you.
- **xtask finds the repo via `CARGO_MANIFEST_DIR` at compile time.** If you share a `CARGO_TARGET_DIR` between two checkouts, a cached xtask can build the *other* checkout. (This bit me during verification; it's harmless in a normal clone.)
- **History contains a stray `.wrangler/` folder** (empty local cache files from a Cloudflare test, nothing sensitive) in commits `8f1056b`–`6379eb0`. It's deleted and gitignored now. Squash before publishing if you want it gone from history.

## Hosting on github.io

GitHub Pages only serves fixed files, so it can host **the gallery and builder** (they run in the browser) but **not the badge links**, which need code running per request.

- **Recommended: Pages for the site + the server somewhere else.** Set `<meta name="badgemaxxing-api" content="https://your-server/">` in `crates/web/static/index.html`, then run the manual `pages.yml` workflow. Server options: the Docker image on Fly.io, Railway, Render or a VPS. A Cloudflare Worker running `crates/core` compiled to wasm is also an option (free tier; core has no I/O so it should port, but this hasn't been built).
- **Pages only, no server:** possible only for a fixed set of badges pre-rendered at build time (e.g. 318 catalog × 4 styles = 1,272 files). Custom text, colors and animations from the builder would **not** work. README `data:` URIs aren't an escape hatch either, since GitHub doesn't render them.

## Suggested next steps

1. Push to GitHub, let CI run, and fix anything the real toolchain/Docker surfaces (items 1–3 above).
2. Pick hosting (see above), deploy, and test an animated badge in a real README.
3. Commit the Playwright tests (gallery/builder + animations-in-`<img>`) and run them in CI.
4. Optional features discussed but not built: an "animate" option in the gallery's copy settings; an animation column in the catalog; a Rust CLI subcommand to write badge files (replacing the removed Node CLI).

## Commit history

```
88a60f9 Add stackable badge animations
5e4f573 Move all work to the browser as Rust/WebAssembly; drop JavaScript
6379eb0 Rename project to maxxing
55a9501 Rewrite the backend in Rust with axum
8f1056b Render badges on the fly from the URL
067f42f badgemaxing: 300+ badges, builder, Pages workflow
```
