<h1 align="center">
  <a href="https://badgemaxxing.com">
    <img src="https://badgemaxxing.com/badgemaxxing.svg?size=3" alt="badgemaxxing">
  </a>
</h1>


<p align="center">
  <b>The biggest issue in most repos is the obvious lack of badges.</b> badgemaxxing fixes that.
</p>

<p align="center">
  <a href="https://badgemaxxing.com"><b>badgemaxxing.com</b></a>
</p>

## ✏️ Make one

Write the label and the message, pick the colors, then pile on the animations: fire, glitch, neon, a waving hand, a disco ball, a cat peeking over the top… **78 of them, and they all stack.** Add a brand logo or an animated emoji, copy the Markdown, paste it in your README. The badge lives entirely in its link, so there's nothing to upload.
## 🔍 How maxxed is your README?

Paste any public GitHub repo and get the verdict: every badge in its README counted and scored, ranked from **NPC README** all the way up to **Ascended**, with suggestions for what's missing. Reach a new level and you unlock its badge, plus a few secret trophies along the way.

<p align="center">
  <img src="https://badgemaxxing.com/badge/v1/README-NPC-6e7781.svg" alt="README: NPC">
  →
  <img src="https://badgemaxxing.com/badge/v1/README-maxxed_out-f0b429.svg?anim=gold,shine,sparkle" alt="README: maxxed out">
  →
  <img src="https://badgemaxxing.com/badge/v1/README-ascended-8250df.svg?style=for-the-badge&anim=aura,rgb" alt="README: ascended">
</p>

## 🖼️ The gallery

400+ ready-made badges, one click to copy: status, licenses, tech stacks, contributing, AI, and the **Maxxing** family (`works on my machine`, `bugs | features`, `rewrite in rust | pending`…).

And the **unique** ones, with effects no link can stack.

<p align="center">
  <img src="https://badgemaxxing.com/unique/aura.svg" alt="aura: farming">
  <img src="https://badgemaxxing.com/unique/blackhole.svg" alt="README: black hole">
  <img src="https://badgemaxxing.com/unique/shatter.svg" alt="prod: shattered">
  <img src="https://badgemaxxing.com/unique/keyboard.svg" alt="cat: on keyboard">
</p>

## Add your badge to the gallery

One line in [`crates/core/data/community.txt`](crates/core/data/community.txt) and a pull request. The maker's **Copy catalog line** button writes it for you.

## Run it yourself

```sh
rustup target add wasm32-unknown-unknown
cargo xtask dev     # http://localhost:8787
```

Or `docker build -t badgemaxxing . && docker run -p 8787:8787 badgemaxxing`. Written in Rust, the page runs in your browser as WebAssembly, and nothing is tracked.

## License

MIT. Names of languages, frameworks and tools are plain text and belong to their owners.
