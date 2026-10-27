# 🏅 badgemaxxing
[![badgemaxxing](http://127.0.0.1:8787/badgemaxxing.svg)](http://127.0.0.1:8787/)
The biggest issue with in most repos is the obvious lack of badge. Many people think that the

**The URL is the badge.** Put the text, colors and style in a link and the badge is drawn from it. No signup, no files to commit. There are also 300+ ready-made badges to browse.


```md
![build passing](https://your-host/badge/build-passing-brightgreen.svg)
![made with love](https://your-host/badge/made_with-love-e5534b.svg?style=pill)
```



| In the path | Means |
|---|---|
| `_` | a space |
| `--` | a literal `-` |
| `__` | a literal `_` |

Optional query params on either form (query params win over the path):

| Param | Example | Default |
|---|---|---|
| `style` | `flat` `flat-square` `pill` `for-the-badge` | `flat` |
| `labelColor` | `222`, `#222222`, `grey` | `555555` |
| `emoji` | `%F0%9F%94%A5` (percent-encode it) | none |
| `logo` | a brand logo before the text: `rust`, `python`, `docker`… (113 from [Simple Icons](https://simpleicons.org), listed in `crates/core/data/logos.txt`) | none |
| `logoColor` | the logo's color: hex, a name, or `brand` for the brand's own color | the text color |
| `size` | `0.75`, `1.5`, `2`, `3` (from 0.5 to 4) | `1` |
| `speed` | `0.5` (slower), `2` (twice as fast), from 0.25 to 4; animated badges only | `1` |
| `compact` | `1`: keep an animated badge the size of a normal one; whatever the animation draws outside it (flames, glow, room to swing) is cut off | off |
| `color` | in the query form only | `blue` |

### Animations

Add `anim=` with any of these, comma-separated. There's no limit: stack as many as you like, up to all sixty-four.

```
/badge/build-passing-brightgreen.svg?anim=shine
/badge/status-live-red.svg?anim=blink,pulse
/badge/build-on_fire-e05d44.svg?anim=fire,shake&size=2
/badge/vibes-immaculate-ec4899.svg?anim=rainbow,sparkle&speed=2
```

| `anim` | What it does |
|---|---|
| `shine` | a light sweep across the badge |
| `pulse` | the message side glows on and off |
| `gradient` | the message color drifts to a neighbouring hue and back, keeping the text readable |
| `blink` | a blinking dot before the message, like "● live" (the badge gets 10 px wider to fit it) |
| `typing` | the message types itself out, letter by letter |
| `bounce` | the whole badge does a small bounce now and then |
| `rainbow` | a rainbow flows across the whole badge (the text turns white) |
| `sparkle` | little stars twinkle on the badge |
| `glow` | a neon glow in the message color breathes around the badge |
| `float` | the badge floats gently up and down |
| `shake` | the badge shakes now and then, like a notification |
| `marquee` | the message scrolls through like a news ticker |
| `fire` | two rows of flames flicker along the top edge, with embers (16 px taller) |
| `engulf` | fire climbs up from under the badge and along both sides |
| `burning` | the message itself burns, on a charred background |
| `haze` | the badge wobbles like hot air, with a warm glow underneath |
| `pixelfire` | 8-bit flames along the top edge |
| `fireline` | a dashed line of fire runs around the edge |
| `torch` | a flame burns at the start of the badge, like an animated emoji (14 px wider) |
| `burnout` | the badge burns away from the bottom up, then fades back in (every 5 s) |
| `lava` | the message background turns into rising fire |
| `soulfire` | ghostly green flames rise from the top edge |
| `glitch` | the message splits into cyan and magenta copies that jitter now and then |
| `wave` | the letters of the message ride a wave, one after another |
| `decode` | scrambled symbols resolve into the message, like a hacker movie |
| `caret` | a text cursor blinks after the message |
| `slot` | the message drops in like a slot machine reel, then rolls away |
| `handwriting` | the message outline draws itself, then fills in |
| `underline` | a line draws itself under the message, then slides away |
| `neon` | neon tubes that hum and flicker on a dark background |
| `dots` | three dots bounce after the message |
| `swing` | the badge hangs from a nail on two strings and swings |
| `jelly` | squash and stretch, like the badge is made of jelly |
| `rubber` | a stretchy twang sideways, then it snaps back |
| `tada` | a shrink, a wiggle and a grow |
| `flip` | the badge flips over like a coin now and then |
| `pop` | a quick pop with overshoot |
| `lift` | the badge lifts off the page over a shrinking shadow |
| `slide` | the badge zooms in from the left, sits, then leaves to the right |
| `ghost` | the badge drifts and fades in and out |
| `echo` | the badge sways and leaves fading copies behind it |
| `heartbeat` | lub-dub, with an ECG blip running through the message |
| `matrix` | green digits rain down behind the message on a black screen |
| `progress` | a thin bar fills along the bottom, then restarts |
| `barber` | diagonal stripes slide across the message, like a running build |
| `gold` | the message side turns to gold that catches the light |
| `holo` | a pastel rainbow sheen glides across, like a holographic sticker |
| `aurora` | soft green and violet lights drift behind the message |
| `night` | stars twinkle on a midnight blue message, with a shooting star |
| `ocean` | two layers of waves roll along the bottom |
| `equalizer` | little music bars bounce before the message |
| `spinner` | a small spinner before the message |
| `radar` | a dot before the message sends out rings |
| `ripple` | outlines of the badge ripple outwards |
| `trace` | a bright spark races around the edge |
| `ants` | a dashed selection outline marches around the badge |
| `rgb` | a rainbow border spins around the badge |
| `electric` | lightning crackles around the badge and flashes it |
| `snow` | snow falls past a badge wearing a cap of snow |
| `hearts` | little hearts float up from the badge |
| `emojirain` | emoji tumble down over the badge (its own emoji, if it has one) |
| `cat` | a cat pokes its head over the top now and then |
| `hello` | a hand waves hello at the start of the badge |
| `invader` | a pixel space invader marches along the top |

Animations that reach past the badge (`glow`, `swing`, `snow`, most of the fire ones...) add room around it, and a few take a slot of their own (`torch`, `hello`, `spinner`, `radar`, `equalizer`, `caret`, `dots`); when you stack several, the badge gets the most room any one of them needs. `haze` moves its noise with SVG's own `<animate>`, which "reduce motion" can't pause, so for those viewers the wobble is switched off instead.

Each animation moves its own layer of the badge, so every combination plays together. Order and duplicates don't matter (`blink,shine` and `shine,shine,blink` give the same badge and the same link), and unknown names are ignored, so a typo still gives you a working badge. `?anim=shine&anim=blink` works too.

The animations are CSS inside the SVG (plus one SVG `<animate>` for `haze`), with no script, so they play wherever the badge is shown as an image. Anyone who has turned on "reduce motion" in their system settings sees a still badge. Badges without `anim` or `size` are byte-for-byte the same as before.

### Mono badges

A badge with no label is one field in one color, like the tech stack badges on profile READMEs: `/badge/v1/Rust-000000.svg?logo=rust`. The builder's **Mono** switch makes one, and the gallery's *Tech stack* category has 62 ready-made. The logos come from Simple Icons (CC0); the brands belong to their owners.

### How maxxed is your README?

The site's *Check* section takes a public GitHub repo and counts the badges in its README: it ranks it (from *NPC README* to *Ascended*), groups the badges by service (shields.io, GitHub Actions, Codecov, badgemaxxing…), and suggests gallery badges for what's missing. The visitor's browser asks GitHub's API for the README directly, so nothing goes through the server; without a login GitHub allows 60 checks an hour per visitor. The found badges are listed as text, not loaded, so those services don't see the visit.

### Achievements

The site keeps a trophy shelf for the visitor. Nothing on it is shown, or hinted at, until it's earned, and each trophy is a one-of-a-kind badge. Trophies are saved in the visitor's browser only, so there's no account and nothing on the server.

### The logo

`/badgemaxxing.svg` (or `/badgemaxxing`) is the project's own logo: a "badge | maxxing" badge with a power-up effect (a charge bar fills, the badge flashes, the "xx" punches up and sparks fly) that no badge link can ask for. It takes `?size=` like a badge. It isn't versioned and may change with the site.

### Versions

Every link the builder and the gallery make carries the rendering version it was made with, right after `/badge/`: `/badge/v1/...`. A versioned link keeps drawing exactly the same badge forever: when the look of existing badges changes, that becomes `/badge/v2/...`, and only links that ask for `v2` get it. A link without a version follows the newest look, so use versioned links in READMEs. A link from a newer server than the one answering gets the newest version that server knows, rather than a broken image.

New animations and options don't need a new version, since no existing link can use them. Version 1 is pinned by tests: `tests/golden.json` for still badges and `tests/frozen_v1.txt` for animated ones (append-only).

### Colors

Colors accept hex (`ec4899`, `#ec4899`, `e49`) or a name: `brightgreen green yellowgreen yellow orange red blue lightgrey grey purple pink teal cyan indigo black white success important critical informational inactive`.

Responses are plain SVG with a strict CSP (an SVG served this way can't run script), a day of edge caching, and open CORS. Bad input gets a red error badge (HTTP 400) instead of a broken image. Text is capped at 60 characters (label) and 100 (message). Only `GET` and `HEAD` are allowed. `/healthz` returns `ok`.

## Add a badge to the gallery

Add one line to [`crates/core/data/community.txt`](crates/core/data/community.txt) and open a pull request. The builder's **Copy catalog line** button writes it for you:

```
vibes|immaculate|#ec4899|✨|your-github-handle
```

Use `@name` instead of an emoji for a brand logo (`|Rust|#000000|@rust|you`).

The fields are label, message, color, emoji and author; only the message is required. `cargo test` validates the file, so CI tells you if a line is wrong. Built-in badges live in `crates/core/data/catalog.txt` in the same format.

## Run it

You need [Rust](https://rustup.rs) and the WebAssembly target (one-time):

```sh
rustup target add wasm32-unknown-unknown
cargo xtask dev        # builds the browser app into dist/, then runs the server
cargo xtask dev --all-trophies   # same, with every trophy unlocked to look at (saves nothing; never deploy it)
```

Open **http://localhost:8787**. Separately:

```sh
cargo xtask web                                  # build the browser app into dist/
cargo run --release --package badgemaxxing-server     # run the server (serves dist/)
```

The server alone (`cargo run --release -p badgemaxxing-server`) already serves every badge link. `dist/` only adds the gallery page.

| Variable | Default | |
|---|---|---|
| `PORT` | `8787` | |
| `HOST` | `0.0.0.0` | use `127.0.0.1` to keep it local |
| `STATIC_DIR` | `dist` | the folder `cargo xtask web` writes |

## Deploy

**Docker** works on Fly.io, Railway, Render, Cloud Run, a VPS, or anywhere else that runs containers:

```sh
docker build -t badgemaxxing .
docker run --rm -p 8787:8787 badgemaxxing
```

The image builds both the wasm app and the server with Rust. The final image is distroless and non-root, holding only the binary and `dist/`. The *Publish image* workflow pushes it to `ghcr.io/<you>/badgemaxxing` on every push to `main`; make the package public once, then point your host at it.

Badges are pure functions of their URL, so a CDN in front of the server (for example Cloudflare on your domain) serves nearly every request from cache. GitHub also proxies and caches README images itself.

**Gallery on GitHub Pages too?** The page runs entirely in the browser, so it can be hosted anywhere static. Set `<meta name="badgemaxxing-api" content="https://your-server/">` in `crates/web/static/index.html` so its links point at your server, then run the manual `pages.yml` workflow.

## Develop

```sh
cargo test --workspace     # renderer, animations (all 64 combinations x 4 styles), URL format, golden output, catalog data, HTTP, page logic
cargo clippy --workspace --all-targets -- -D warnings
cargo xtask web            # check the browser app compiles to wasm
```

```
crates/core     renderer, URL parse/build, catalog + search, snippets (no I/O: native + wasm)
  data/         catalog.txt and community.txt, compiled in
  tests/        golden.json: URLs and the exact SVG each must produce
crates/server   axum: /badge/..., /badge.svg, /healthz, static files
crates/web      the page: state.rs (logic, tested natively) + app.rs (DOM) + static/ (HTML, CSS)
xtask           cargo xtask web | dev
```

`crates/core/tests/golden.json` freezes the exact output of 199 badge URLs. Treat a failure there as a sign that existing badges in people's READMEs would change, not as a fixture to regenerate.

The only JavaScript in the project is the ~24 KB loader that wasm-bindgen generates at build time (browsers can't start WebAssembly without it), plus the one line in `index.html` that calls it.

## License

MIT. Badge text that names languages, frameworks and tools is plain text; those names belong to their respective owners.
