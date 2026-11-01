//! UI state and the text the page shows, with no DOM in sight so it can be
//! unit-tested natively (`cargo test`). `app.rs` is the thin layer that wires
//! this to the page.

use badgemaxxing_core::{
    catalog::{Badge, Catalog},
    render,
    render::{normalize_color, parse_factor, Anim, SIZE_RANGE, SPEED_RANGE, VERSION},
    share::{self, Format},
    uri::build_badge_url,
    BadgeOpts,
};

/// Badges shown per "page" of the gallery.
pub const PAGE: usize = 120;

/// The hero's examples: links, each next to the badge it draws.
pub fn hero_examples() -> Vec<BadgeOpts> {
    let ex = |label: &str, message: &str, color: &str, style: Option<&str>, anims: Vec<Anim>| {
        BadgeOpts {
            label: Some(label.into()),
            message: Some(message.into()),
            color: Some(color.into()),
            style: style.map(Into::into),
            animations: anims,
            version: Some(VERSION),
            ..Default::default()
        }
    };
    vec![
        ex("build", "passing", "1a7f37", None, vec![]),
        ex("license", "MIT", "0969da", Some("flat-square"), vec![]),
        ex("status", "live", "cf222e", Some("pill"), vec![Anim::Blink]),
        ex("vibes", "immaculate", "8250df", None, vec![Anim::Shine]),
        ex("this repo", "is on fire", "bc4c00", None, vec![Anim::Fire]),
    ]
}

// ---------------------------------------------------------------- gallery

#[derive(Debug, Clone)]
pub struct Gallery {
    /// `None` = all categories.
    pub category: Option<String>,
    pub query: String,
    pub style: String,
    pub format: Format,
    pub shown: usize,
}

impl Default for Gallery {
    fn default() -> Self {
        Gallery {
            category: None,
            query: String::new(),
            style: "flat".into(),
            format: Format::Markdown,
            shown: PAGE,
        }
    }
}

impl Gallery {
    /// Indices into `catalog.badges` that match the current filters.
    pub fn matches(&self, catalog: &Catalog) -> Vec<usize> {
        catalog.search(self.category.as_deref(), &self.query)
    }

    /// The part of `matches` currently on screen.
    pub fn page<'a>(&self, matches: &'a [usize]) -> &'a [usize] {
        &matches[..matches.len().min(self.shown)]
    }

    pub fn has_more(&self, total: usize) -> bool {
        total > self.shown
    }

    pub fn show_more(&mut self) {
        self.shown += PAGE;
    }

    pub fn select_category(&mut self, category: Option<String>) {
        self.category = category;
        self.shown = PAGE;
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.shown = PAGE;
    }

    /// What gets copied when a badge is clicked: a live link in the chosen format.
    pub fn snippet(&self, badge: &Badge, base: &str) -> String {
        // a unique badge has its own fixed address; style doesn't apply to it
        if !badge.unique.is_empty() {
            let url = format!("{base}{}", badgemaxxing_core::unique::path(&badge.unique));
            return share::snippet(self.format, &url, &badge.alt());
        }
        let opts = BadgeOpts {
            version: Some(VERSION),
            ..badge.opts(&self.style)
        };
        let url = build_badge_url(base, &opts);
        share::snippet(self.format, &url, &badge.alt())
    }
}

pub fn result_count_text(n: usize) -> String {
    format!("{n} badge{}", if n == 1 { "" } else { "s" })
}

// ---------------------------------------------------------------- builder

/// The builder's size choices: (`<option value>`, text). `""` is the normal size.
pub const SIZES: [(&str, &str); 6] = [
    ("0.75", "small (0.75×)"),
    ("", "normal (1×)"),
    ("1.5", "large (1.5×)"),
    ("2", "big (2×)"),
    ("3", "huge (3×)"),
    ("4", "massive (4×)"),
];

/// The builder's animation speeds: (`<option value>`, text). `""` is normal.
pub const SPEEDS: [(&str, &str); 5] = [
    ("0.5", "slow (0.5×)"),
    ("", "normal (1×)"),
    ("1.5", "quick (1.5×)"),
    ("2", "fast (2×)"),
    ("3", "hyper (3×)"),
];

pub fn parse_size(value: &str) -> Option<u16> {
    parse_factor(value, SIZE_RANGE)
}

pub fn parse_speed(value: &str) -> Option<u16> {
    parse_factor(value, SPEED_RANGE)
}

#[derive(Debug, Clone)]
pub struct Builder {
    pub label: String,
    pub message: String,
    pub color: String,
    pub label_color: String,
    pub style: String,
    pub emoji: String,
    pub animations: Vec<Anim>,
    pub size: Option<u16>,
    pub speed: Option<u16>,
    pub compact: bool,
    /// One field in one color: the label (and its color) are left out.
    pub mono: bool,
    /// A brand logo name (`rust`), empty for none.
    pub logo: String,
}

impl Default for Builder {
    fn default() -> Self {
        Builder {
            label: "badge".into(),
            message: "builder".into(),
            color: "#ec4899".into(),
            label_color: "#555555".into(),
            style: "flat".into(),
            emoji: "🗿".into(),
            animations: Vec::new(),
            size: None,
            speed: None,
            compact: false,
            mono: false,
            logo: String::new(),
        }
    }
}

impl Builder {
    /// What the preview and the link are built from. An empty message shows as "…"
    /// so the preview never collapses.
    pub fn opts(&self) -> BadgeOpts {
        let message = self.message.trim();
        BadgeOpts {
            label: Some(if self.mono {
                String::new()
            } else {
                self.label.trim().to_string()
            }),
            message: Some(if message.is_empty() { "…" } else { message }.to_string()),
            color: Some(self.color.trim().to_string()),
            label_color: if self.mono {
                None
            } else {
                Some(self.label_color.trim().to_string())
            },
            style: Some(self.style.clone()),
            emoji: Some(self.emoji.trim().to_string()),
            animations: self.animations.clone(),
            size: self.size,
            speed: self.speed,
            compact: self.compact,
            version: Some(VERSION),
            logo: Some(self.logo.trim().to_lowercase()).filter(|l| !l.is_empty()),
            logo_color: None,
        }
    }

    pub fn svg(&self) -> String {
        render(&self.opts())
    }

    pub fn url(&self, base: &str) -> String {
        build_badge_url(base, &self.opts())
    }

    /// The builder after clicking a gallery badge: that badge's text, colors, emoji or
    /// logo and style, with this builder's animations, size and speed kept.
    pub fn load(&self, badge: &Badge, style: &str) -> Builder {
        Builder {
            label: badge.label.clone(),
            message: badge.message.clone(),
            color: badge.color.clone(),
            label_color: "#555555".into(),
            style: style.to_string(),
            emoji: if badge.logo().is_some() {
                String::new()
            } else {
                badge.emoji.clone()
            },
            mono: badge.label.is_empty(),
            logo: badge.logo().unwrap_or("").to_string(),
            ..self.clone()
        }
    }

    /// What the builder copies by default: Markdown, ready to paste in a README.
    pub fn readme(&self, base: &str) -> String {
        share::snippet(Format::Markdown, &self.url(base), &self.alt())
    }

    pub fn alt(&self) -> String {
        let o = self.opts();
        share::alt_text(
            o.label.as_deref().unwrap_or(""),
            o.message.as_deref().unwrap_or(""),
        )
    }

    pub fn download_name(&self) -> String {
        let raw = format!("{} {}", self.label.trim(), self.message.trim()).to_lowercase();
        let slug: String = raw
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-");
        format!("{}.svg", if slug.is_empty() { "badge" } else { &slug })
    }

    /// A line ready to paste into `data/community.txt`.
    pub fn catalog_row(&self, author: &str) -> Result<String, String> {
        let o = BadgeOpts {
            label: Some(if self.mono {
                String::new()
            } else {
                self.label.clone()
            }),
            logo: Some(self.logo.trim().to_lowercase()).filter(|l| !l.is_empty()),
            message: Some(self.message.clone()),
            color: Some(self.color.clone()),
            label_color: None,
            style: None,
            emoji: Some(self.emoji.clone()),
            // the catalog lists still, normal-size badges; the rest is added per link
            ..Default::default()
        };
        share::catalog_row(&o, author)
    }
}

// ---------------------------------------------------------------- animation picker

/// The badge that shows what an animation does: its own name, doing it.
pub fn anim_preview(a: Anim) -> BadgeOpts {
    BadgeOpts {
        message: Some(a.name().to_string()),
        color: Some("#ec4899".into()),
        animations: vec![a],
        // a little bigger than a real badge, so the effect is easy to see
        size: Some(130),
        ..Default::default()
    }
}

/// Whether an animation matches the picker's search box: every word typed must
/// appear in its name, description or group ("text", "fire", "move"...).
pub fn anim_matches(a: Anim, query: &str) -> bool {
    let haystack = format!("{} {} {}", a.name(), a.describe(), a.group()).to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| haystack.contains(word))
}

/// What clicking the logo copies: the badgemaxxing badge, linking back to the site.
pub fn logo_snippet(base: &str) -> String {
    format!("[![badgemaxxing]({base}badgemaxxing.svg)]({base})")
}

/// The `#rrggbb` a color text box maps to, for syncing the color picker.
/// Accepts hex (`ec4899`, `#abc`) and names (`red`); `None` while the text isn't a color yet.
pub fn picker_hex(text: &str) -> Option<String> {
    let hex = normalize_color(Some(text), "");
    (hex.len() == 7).then_some(hex)
}

// ---------------------------------------------------------------- docs

fn doc_opts(
    label: &str,
    message: &str,
    color: &str,
    style: Option<&str>,
    emoji: Option<&str>,
) -> BadgeOpts {
    BadgeOpts {
        label: Some(label.into()),
        message: Some(message.into()),
        color: Some(color.into()),
        style: style.map(Into::into),
        emoji: emoji.map(Into::into),
        version: Some(VERSION),
        ..Default::default()
    }
}

/// The three example links in the docs. Built with the real URL builder, so they can't be wrong.
pub fn doc_examples() -> Vec<BadgeOpts> {
    vec![
        doc_opts("build", "passing", "brightgreen", None, None),
        doc_opts("made with", "love", "e5534b", Some("pill"), Some("❤️")),
        doc_opts(
            "dash-and",
            "under_score",
            "8250df",
            Some("for-the-badge"),
            None,
        ),
    ]
}

pub fn doc_live(base: &str) -> String {
    doc_examples()
        .iter()
        .map(|o| {
            let alt = share::alt_text(
                o.label.as_deref().unwrap_or(""),
                o.message.as_deref().unwrap_or(""),
            );
            share::snippet(Format::Markdown, &build_badge_url(base, o), &alt)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn doc_query(base: &str) -> String {
    format!(
        "{base}badge/v{VERSION}.svg?label=hello&message=world&color=ec4899\n\
         {base}badge/v{VERSION}.svg?message=no%20label&color=blue&labelColor=222"
    )
}

pub fn doc_curl(base: &str) -> String {
    let url = build_badge_url(
        base,
        &doc_opts("build", "passing", "brightgreen", None, None),
    );
    format!("curl -o badge.svg \"{url}\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use badgemaxxing_core::uri::{parse_request, Parsed};

    #[test]
    fn hero_examples_are_links_the_server_draws_the_same() {
        for o in hero_examples() {
            let url = build_badge_url("/", &o);
            assert!(url.starts_with("/badge/v1/"), "{url}");
            let (path, query) = url
                .split_once('?')
                .map_or((url.as_str(), None), |(p, q)| (p, Some(q)));
            let Parsed::Badge(back) = parse_request(path, query) else {
                panic!("{url}");
            };
            assert_eq!(render(&back), render(&o), "{url}");
        }
    }

    #[test]
    fn gallery_paging() {
        let c = Catalog::get();
        let mut g = Gallery::default();
        let all = g.matches(c);
        assert_eq!(all.len(), c.badges.len());
        assert_eq!(g.page(&all).len(), PAGE);
        assert!(g.has_more(all.len()));
        g.show_more();
        assert_eq!(g.page(&all).len(), 2 * PAGE);
        // changing the filter goes back to the first page
        g.select_category(Some("license".into()));
        assert_eq!(g.shown, PAGE);
        let lic = g.matches(c);
        assert_eq!(lic.len(), c.count_in("license"));
        assert!(!g.has_more(lic.len()));
        g.show_more();
        g.set_query("mit".into());
        assert_eq!(g.shown, PAGE);
        assert_eq!(g.matches(c).len(), 1);
    }

    #[test]
    fn result_counts_pluralise() {
        assert_eq!(result_count_text(0), "0 badges");
        assert_eq!(result_count_text(1), "1 badge");
        assert_eq!(result_count_text(318), "318 badges");
    }

    #[test]
    fn clicking_a_badge_copies_a_live_link_in_the_chosen_format() {
        let c = Catalog::get();
        let mit = c.find("license", "MIT").unwrap();
        let mut g = Gallery::default();
        let base = "https://x.test/";
        assert_eq!(
            g.snippet(mit, base),
            "![license: MIT](https://x.test/badge/v1/license-MIT-0969da.svg)"
        );
        g.format = Format::Url;
        g.style = "pill".into();
        assert_eq!(
            g.snippet(mit, base),
            "https://x.test/badge/v1/license-MIT-0969da.svg?style=pill"
        );
        g.format = Format::Html;
        assert_eq!(
            g.snippet(mit, base),
            "<img src=\"https://x.test/badge/v1/license-MIT-0969da.svg?style=pill\" alt=\"license: MIT\">"
        );
    }

    #[test]
    fn every_catalog_link_the_gallery_hands_out_is_one_the_server_understands() {
        let c = Catalog::get();
        for style in badgemaxxing_core::STYLES {
            let g = Gallery {
                style: style.into(),
                format: Format::Url,
                ..Gallery::default()
            };
            for b in c.badges.iter().filter(|b| b.unique.is_empty()) {
                let url = g.snippet(b, "/");
                let (path, query) = match url.split_once('?') {
                    Some((p, q)) => (p, Some(q)),
                    None => (url.as_str(), None),
                };
                let Parsed::Badge(opts) = parse_request(path, query) else {
                    panic!("{url} is not a badge url");
                };
                // the link must render the same badge as the gallery preview shows
                assert_eq!(render(&opts), render(&b.opts(style)), "{url}");
            }
        }
    }

    #[test]
    fn builder_defaults_match_the_page() {
        let b = Builder::default();
        assert_eq!(b.alt(), "badge: builder");
        assert_eq!(
            b.url("https://x.test/"),
            "https://x.test/badge/v1/badge-builder-ec4899.svg?emoji=%F0%9F%97%BF"
        );
        assert!(b.svg().starts_with("<svg"));
    }

    #[test]
    fn builder_animations_go_into_the_link_and_the_preview() {
        let b = Builder {
            animations: vec![Anim::Typing, Anim::Shine],
            ..Builder::default()
        };
        let url = b.url("/");
        assert!(url.ends_with("&anim=shine,typing"), "{url}");
        let (path, query) = url.split_once('?').unwrap();
        let Parsed::Badge(opts) = parse_request(path, Some(query)) else {
            panic!("{url}");
        };
        // what the server draws for that link is exactly the browser preview
        assert_eq!(render(&opts), b.svg());
        assert!(b.svg().contains("@keyframes"));
        // ...and the catalog line stays a still badge
        assert_eq!(
            b.catalog_row("me").unwrap(),
            "badge|builder|#ec4899|🗿|me"
        );
    }

    #[test]
    fn builder_size_and_speed_go_into_the_link_and_the_preview() {
        for (value, _) in SIZES.iter().chain(&SPEEDS) {
            assert!(
                value.is_empty() || parse_size(value).is_some() || parse_speed(value).is_some()
            );
        }
        let b = Builder {
            animations: vec![Anim::Fire, Anim::Rainbow],
            size: parse_size("2"),
            speed: parse_speed("0.5"),
            ..Builder::default()
        };
        let url = b.url("/");
        assert!(
            url.ends_with("&size=2&anim=rainbow,fire&speed=0.5"),
            "{url}"
        );
        let (path, query) = url.split_once('?').unwrap();
        let Parsed::Badge(opts) = parse_request(path, Some(query)) else {
            panic!("{url}");
        };
        assert_eq!(render(&opts), b.svg());
        // "normal" adds nothing to the link
        assert_eq!(parse_size(""), None);
        assert_eq!(parse_speed(""), None);
        // the catalog line stays a plain badge
        assert_eq!(
            b.catalog_row("me").unwrap(),
            "badge|builder|#ec4899|🗿|me"
        );
    }

    #[test]
    fn the_builder_copies_readme_markdown_by_default() {
        let b = Builder::default();
        assert_eq!(
            b.readme("https://x.test/"),
            "![badge: builder](https://x.test/badge/v1/badge-builder-ec4899.svg?emoji=%F0%9F%97%BF)"
        );
    }

    #[test]
    fn animation_previews_and_search() {
        for a in Anim::ALL {
            let svg = render(&anim_preview(a));
            // the preview badge says the animation's name, and does it
            assert!(svg.contains(&format!(">{}<", a.name())), "{a:?}");
            assert!(svg.contains("@keyframes"), "{a:?}");
            assert!(anim_matches(a, ""));
            assert!(anim_matches(a, &a.name().to_uppercase()));
        }
        assert!(anim_matches(Anim::Cat, "cat"));
        assert!(anim_matches(Anim::Burning, "fire text"));
        assert!(!anim_matches(Anim::Cat, "fire"));
        // a group name finds the whole group
        let fire: Vec<_> = Anim::ALL
            .into_iter()
            .filter(|a| anim_matches(*a, "fire"))
            .collect();
        // (the torch is listed with the animated emoji, but "fire" still finds it)
        assert!(fire.len() >= 9, "{fire:?}");
        assert!(fire.contains(&Anim::Torch), "{fire:?}");
        assert!(!Anim::ALL.into_iter().any(|a| anim_matches(a, "zzz")));
    }

    #[test]
    fn mono_badges_with_a_logo() {
        let b = Builder {
            mono: true,
            message: "Rust".into(),
            color: "#000000".into(),
            emoji: String::new(),
            logo: " Rust ".into(),
            ..Builder::default()
        };
        // one field: no label, no label color; the logo name is normalised
        assert_eq!(b.url("/"), "/badge/v1/Rust-000000.svg?logo=rust");
        assert_eq!(b.alt(), "Rust");
        assert_eq!(b.catalog_row("me").unwrap(), "|Rust|#000000|@rust|me");
        let (path, query) = b
            .url("/")
            .split_once('?')
            .map(|(p, q)| (p.to_string(), q.to_string()))
            .unwrap();
        let Parsed::Badge(o) = parse_request(&path, Some(&query)) else {
            panic!();
        };
        assert_eq!(render(&o), b.svg());
    }

    #[test]
    fn a_gallery_badge_loads_into_the_builder() {
        let c = Catalog::get();
        let animated = Builder {
            animations: vec![Anim::Shine],
            speed: Some(200),
            ..Builder::default()
        };
        // a label badge: its text, colors and style; my animations stay
        let mit = c.find("license", "MIT").unwrap();
        let b = animated.load(mit, "pill");
        assert_eq!(
            (b.label.as_str(), b.message.as_str(), b.style.as_str()),
            ("license", "MIT", "pill")
        );
        assert!(!b.mono);
        assert_eq!(b.animations, vec![Anim::Shine]);
        assert_eq!(b.speed, Some(200));
        // the builder then draws exactly the gallery's badge (plus my animation)
        let still = Builder {
            animations: vec![],
            speed: None,
            ..b.clone()
        };
        assert_eq!(
            still.svg(),
            render(&BadgeOpts {
                version: Some(VERSION),
                ..mit.opts("pill")
            })
        );
        // a tech stack badge: one field, with its logo
        let rust = c.badges.iter().find(|b| b.logo() == Some("rust")).unwrap();
        let b = Builder::default().load(rust, "for-the-badge");
        assert!(b.mono);
        assert_eq!((b.logo.as_str(), b.emoji.as_str()), ("rust", ""));
        assert!(b.url("/").contains("logo=rust"));
    }

    #[test]
    fn the_logo_copies_a_badge_linking_home() {
        assert_eq!(
            logo_snippet("https://x.test/"),
            "[![badgemaxxing](https://x.test/badgemaxxing.svg)](https://x.test/)"
        );
    }

    #[test]
    fn builder_empty_message_does_not_collapse() {
        let b = Builder {
            message: "   ".into(),
            ..Builder::default()
        };
        assert_eq!(b.opts().message.as_deref(), Some("…"));
        assert!(b.svg().contains('…'));
    }

    #[test]
    fn builder_trims_and_drops_defaults_from_the_url() {
        let b = Builder {
            label: "  hi  ".into(),
            message: " there ".into(),
            color: " red ".into(),
            label_color: "#555555".into(),
            style: "flat".into(),
            emoji: "".into(),
            animations: Vec::new(),
            size: None,
            speed: None,
            compact: true,
            mono: false,
            logo: String::new(),
        };
        // compact only matters for animated badges, so it stays out of this link
        assert_eq!(b.url("/"), "/badge/v1/hi-there-red.svg");
    }

    #[test]
    fn download_names() {
        let mut b = Builder::default();
        assert_eq!(b.download_name(), "badge-builder.svg");
        b.label = "Build / Test!".into();
        b.message = "100%".into();
        assert_eq!(b.download_name(), "build-test-100.svg");
        b.label = "✨".into();
        b.message = "🔥".into();
        assert_eq!(b.download_name(), "badge.svg");
    }

    #[test]
    fn catalog_rows_from_the_builder() {
        let b = Builder::default();
        assert_eq!(
            b.catalog_row("me").unwrap(),
            "badge|builder|#ec4899|🗿|me"
        );
        let bad = Builder {
            message: "a|b".into(),
            ..Builder::default()
        };
        assert!(bad.catalog_row("me").is_err());
        let empty = Builder {
            message: "".into(),
            ..Builder::default()
        };
        assert!(empty.catalog_row("me").is_err());
    }

    #[test]
    fn picker_follows_the_text_box() {
        assert_eq!(picker_hex("#EC4899").as_deref(), Some("#ec4899"));
        assert_eq!(picker_hex("abc").as_deref(), Some("#aabbcc"));
        assert_eq!(picker_hex("red").as_deref(), Some("#e05d44"));
        assert_eq!(picker_hex("ec48"), None);
        assert_eq!(picker_hex(""), None);
        assert_eq!(picker_hex("not a color"), None);
    }

    #[test]
    fn doc_examples_are_valid_links() {
        let base = "https://x.test/";
        for line in doc_live(base).lines() {
            assert!(
                line.starts_with("![") && line.contains("](https://x.test/badge/"),
                "{line}"
            );
        }
        for o in doc_examples() {
            let url = build_badge_url("/", &o);
            let (path, query) = url
                .split_once('?')
                .map_or((url.as_str(), None), |(p, q)| (p, Some(q)));
            assert!(
                matches!(parse_request(path, query), Parsed::Badge(_)),
                "{url}"
            );
        }
        assert!(doc_query(base).contains("https://x.test/badge/v1.svg?label=hello"));
        assert!(doc_curl(base).starts_with(
            "curl -o badge.svg \"https://x.test/badge/v1/build-passing-brightgreen.svg\""
        ));
    }

    /// The docs and the counts are written into index.html too, for anything that reads
    /// the page without running it (AI agents, crawlers, no-JS). They must match what the
    /// wasm writes over them.
    #[test]
    fn static_page_matches_what_the_wasm_writes() {
        let html = include_str!("../static/index.html");
        let base = "https://badgemaxxing.com/";
        let esc = |s: String| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        };
        for (id, text) in [
            ("doc-live", doc_live(base)),
            ("doc-query", doc_query(base)),
            ("doc-curl", doc_curl(base)),
        ] {
            let want = format!("<pre id=\"{id}\">{}</pre>", esc(text));
            assert!(html.contains(&want), "index.html should have:\n{want}");
        }
        let n = Anim::ALL.len();
        assert!(html.contains(&format!("Search {n} animations")));
        assert!(html.contains(&format!("any of {n},")));
        assert!(html.contains("href=\"llms.txt\""));
    }
}
