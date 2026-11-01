//! The machine-readable side of the site, for AI agents. People never see it.
//!
//! * [`llms_txt`]: `/llms.txt`, everything an agent needs to write a badge link by hand
//! * [`llms_full_txt`]: `/llms-full.txt`, the same plus every gallery badge with its link
//! * [`describe_json`]: `/badge/....json`, what a badge link means (and its canonical
//!   link and snippets), so an agent can read a badge back or check one it built
//!
//! All of it is generated from the same tables the renderer uses, so the docs can't
//! drift from what the server actually draws.

use std::fmt::Write;

use crate::{
    catalog::{Catalog, MAX_LABEL, MAX_MESSAGE},
    logos,
    render::{factor_to_param, normalize_color, Anim, BadgeOpts, STYLES, SWATCHES, VERSION},
    share::{alt_text, snippet, Format},
    unique,
    uri::build_badge_url,
};

/// `/llms.txt`. `base` is the public site root and must end with `/`.
pub fn llms_txt(base: &str) -> String {
    let mut s = String::new();
    let v = VERSION;
    let _ = write!(
        s,
        "# badgemaxxing\n\n\
> README badges where the URL is the badge. Build a link, paste it into Markdown, done: \
no account, no API key, no upload. The server draws the SVG from the URL on every request.\n\n\
## Make a badge\n\n\
Path form (preferred):\n\n\
    {base}badge/v{v}/<label>-<message>-<color>.svg\n\
    {base}badge/v{v}/<message>-<color>.svg          (no label)\n\n\
Query form (no escaping rules to remember, good for arbitrary text):\n\n\
    {base}badge/v{v}.svg?label=<label>&message=<message>&color=<color>\n\n\
Escaping in the path form: `_` or `%20` is a space, `__` is a literal `_`, `--` is a literal `-`. \
Percent-encode everything else that isn't URL-safe (emoji, `%` as `%25`, `?` as `%3F`, `#` as `%23`, `/` as `%2F`). \
Label max {MAX_LABEL} chars, message max {MAX_MESSAGE}.\n\n\
Always keep the `v{v}` in links you write: versioned links render identically forever. \
Without it a link means \"the newest renderer\" and may change.\n\n\
Paste as Markdown: `![label: message]({base}badge/v{v}/label-message-blue.svg)`\n\n\
## Read or check a badge\n\n\
Replace the trailing `.svg` with `.json` (query string unchanged) to get what a link means, as JSON:\n\n\
    GET {base}badge/v{v}/build-passing-brightgreen.json\n\
    GET {base}badge/v{v}.json?label=build&message=passing&color=brightgreen\n\n\
The response has every resolved option (colors as hex, animations with descriptions) plus \
`url` (the canonical link), `markdown` and `html` snippets. Unknown animations are dropped and \
out-of-range numbers are clamped, so comparing `url` with your link shows what was ignored. \
This is also the safest way to build a link: send the query form with raw text and use the `url` it returns. \
A bad link returns HTTP 400 with `{{\"error\": \"...\"}}`.\n\n\
## Query parameters (both forms)\n\n\
- `label`, `message`, `color`: override the path\n\
- `labelColor`: left side color (default `555`)\n\
- `style`: {styles} (default `flat`)\n\
- `emoji`: an emoji before the text, percent-encoded (`emoji=%F0%9F%9A%80` is 🚀)\n\
- `logo`: a brand logo by name (see list below); `logoColor`: hex, a color name, or `brand`\n\
- `size`: 0.5 to 4 (e.g. `size=2`)\n\
- `anim`: comma-separated animations, any number, they all stack (`anim=fire,glitch`)\n\
- `speed`: animation speed, 0.25 to 4\n\
- `compact=1`: keep an animated badge at normal badge size (clips flames, glow etc.)\n\n\
## Colors\n\n\
Hex without `#` (`ec4899`, `f80`) or a name: {named}. Also `success`, `important`, `critical`, \
`informational`, `inactive`, `grey`, `white`.\n\n",
        styles = code_list(STYLES.iter().copied()),
        named = code_list(SWATCHES.iter().copied().chain(["yellowgreen", "cyan"])),
    );

    s.push_str("## Animations\n\n");
    for group in Anim::GROUPS {
        let _ = writeln!(s, "{group}:");
        for a in Anim::ALL.into_iter().filter(|a| a.group() == group) {
            let _ = writeln!(s, "- `{}`: {}", a.name(), a.describe());
        }
        s.push('\n');
    }

    let _ = write!(
        s,
        "## Logos\n\n`logo=` accepts: {}.\n\n",
        code_list(logos::all().iter().map(|l| l.name))
    );

    s.push_str("## Unique badges\n\nHand-drawn, fixed: no options except `?size=`. Use as is.\n\n");
    for u in &unique::BADGES {
        let _ = writeln!(
            s,
            "- `{base}{}`: {}",
            unique::path(u.slug),
            alt_text(u.label, u.message)
        );
    }

    let _ = write!(
        s,
        "\n## Examples\n\n\
- `{base}badge/v{v}/build-passing-brightgreen.svg`\n\
- `{base}badge/v{v}/made_with-Rust-dea584.svg?logo=rust`\n\
- `{base}badge/v{v}/tests-trust_me-d29922.svg?anim=aurora`\n\
- `{base}badge/v{v}/tokens-maxxed-8250df.svg?emoji=%F0%9F%AA%99&anim=marquee,burnout,lava&compact=1`\n\
- `{base}badge/v{v}.svg?label=coverage&message=150%25&color=brightgreen&style=for-the-badge`\n\n\
## More\n\n\
- [{base}llms-full.txt]({base}llms-full.txt): this file plus all {} ready-made gallery badges with their links\n",
        Catalog::get().badges.len()
    );
    s
}

/// `/llms-full.txt`: [`llms_txt`] plus the whole gallery, one ready link per badge.
pub fn llms_full_txt(base: &str) -> String {
    let mut s = llms_txt(base);
    let cat = Catalog::get();
    s.push_str("\n## Gallery\n\nReady-made badges by category, as Markdown. Add query parameters (style, anim...) to any of them.\n");
    for c in &cat.categories {
        let _ = writeln!(s, "\n### {}\n", c.title);
        for b in cat.badges.iter().filter(|b| b.category == c.id) {
            let url = if b.unique.is_empty() {
                build_badge_url(
                    base,
                    &BadgeOpts {
                        version: Some(VERSION),
                        ..b.opts("flat")
                    },
                )
            } else {
                format!("{base}{}", unique::path(&b.unique))
            };
            let _ = writeln!(s, "- {}", snippet(Format::Markdown, &url, &b.alt()));
        }
    }
    s
}

/// What a badge link means, as JSON (see the module docs). `opts` comes from
/// [`crate::uri::parse_request`]; `base` must end with `/`.
pub fn describe_json(base: &str, opts: &BadgeOpts) -> String {
    let url = build_badge_url(
        base,
        &BadgeOpts {
            version: Some(opts.render_version()),
            ..opts.clone()
        },
    );
    let label = opts.label.as_deref().unwrap_or("").trim();
    let message = opts.message.as_deref().unwrap_or("").trim();
    let alt = alt_text(label, message);
    let opt_str = |v: &Option<String>| {
        v.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map_or("null".into(), json_str)
    };
    let style = opts
        .style
        .as_deref()
        .filter(|s| STYLES.contains(s))
        .unwrap_or("flat");
    let logo = opts
        .logo
        .as_deref()
        .and_then(logos::find)
        .map_or("null".into(), |l| json_str(l.name));
    let anims = opts
        .animations
        .iter()
        .map(|a| {
            format!(
                "{{\"name\":{},\"description\":{},\"group\":{}}}",
                json_str(a.name()),
                json_str(a.describe()),
                json_str(a.group())
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let factor = |v: Option<u16>| v.map_or("1".into(), factor_to_param);

    format!(
        "{{\"label\":{},\"message\":{},\"color\":{},\"labelColor\":{},\"style\":{},\
\"emoji\":{},\"logo\":{},\"logoColor\":{},\"animations\":[{anims}],\"size\":{},\"speed\":{},\
\"compact\":{},\"version\":{},\"alt\":{},\"url\":{},\"markdown\":{},\"html\":{}}}",
        json_str(label),
        json_str(message),
        json_str(&normalize_color(opts.color.as_deref(), "#007ec6")),
        json_str(&normalize_color(opts.label_color.as_deref(), "#555555")),
        json_str(style),
        opt_str(&opts.emoji),
        logo,
        opt_str(&opts.logo_color),
        factor(opts.size),
        factor(opts.speed),
        opts.compact,
        opts.render_version(),
        json_str(&alt),
        json_str(&url),
        json_str(&snippet(Format::Markdown, &url, &alt)),
        json_str(&snippet(Format::Html, &url, &alt)),
    )
}

/// `{"error": "..."}`
pub fn error_json(message: &str) -> String {
    format!("{{\"error\":{}}}", json_str(message))
}

fn code_list<'a>(items: impl Iterator<Item = &'a str>) -> String {
    items
        .map(|i| format!("`{i}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A JSON string literal.
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::uri::{parse_request, Parsed};

    const BASE: &str = "https://example.com/";

    fn json(path: &str, query: Option<&str>) -> serde_json::Value {
        let Parsed::Badge(o) = parse_request(path, query) else {
            panic!("not a badge: {path}");
        };
        serde_json::from_str(&describe_json(BASE, &o)).expect("valid JSON")
    }

    #[test]
    fn llms_txt_lists_every_animation_style_and_logo() {
        let s = llms_txt(BASE);
        for a in Anim::ALL {
            assert!(
                s.contains(&format!("`{}`", a.name())),
                "missing {}",
                a.name()
            );
        }
        for st in STYLES {
            assert!(s.contains(&format!("`{st}`")));
        }
        for l in logos::all() {
            assert!(s.contains(&format!("`{}`", l.name)));
        }
        assert!(s.contains("https://example.com/badge/v1/"));
    }

    #[test]
    fn llms_full_txt_has_every_gallery_badge() {
        let s = llms_full_txt(BASE);
        let n = s.lines().filter(|l| l.starts_with("- ![")).count();
        assert_eq!(n, Catalog::get().badges.len());
    }

    #[test]
    fn every_link_in_the_docs_parses() {
        for line in llms_full_txt(BASE).lines() {
            for (at, _) in line.match_indices(BASE) {
                let rest = &line[at + BASE.len() - 1..];
                let end = rest.find([')', '`', ' ']).unwrap_or(rest.len());
                let link = &rest[..end];
                if !link.starts_with("/badge") {
                    continue;
                }
                let (path, query) = link
                    .split_once('?')
                    .map_or((link, None), |(p, q)| (p, Some(q)));
                if path.contains('<') {
                    continue; // a template, not a link
                }
                assert!(
                    matches!(parse_request(path, query), Parsed::Badge(_)),
                    "{link}"
                );
            }
        }
    }

    #[test]
    fn describes_a_path_badge() {
        let j = json(
            "/badge/v1/made_with-Rust-dea584.svg",
            Some("anim=glitch,fire,nope&logo=rust&size=2"),
        );
        assert_eq!(j["label"], "made with");
        assert_eq!(j["message"], "Rust");
        assert_eq!(j["color"], "#dea584");
        assert_eq!(j["labelColor"], "#555555");
        assert_eq!(j["style"], "flat");
        assert_eq!(j["logo"], "rust");
        assert_eq!(j["size"], 2);
        assert_eq!(j["version"], 1);
        let names: Vec<_> = j["animations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        assert_eq!(names.len(), 2, "unknown animation dropped: {names:?}");
        assert!(names.contains(&"fire") && names.contains(&"glitch"));
        assert_eq!(
            j["markdown"],
            format!("![made with: Rust]({})", j["url"].as_str().unwrap())
        );
    }

    #[test]
    fn query_form_round_trips_to_the_same_canonical_link() {
        let a = json(
            "/badge.svg",
            Some("label=a-b_c&message=100%25+%22ok%22&color=red"),
        );
        let url = a["url"].as_str().unwrap();
        assert!(url.starts_with("https://example.com/badge/v1/"), "{url}");
        let path = url.strip_prefix("https://example.com").unwrap();
        let b = json(path, None);
        assert_eq!(b["label"], "a-b_c");
        assert_eq!(b["message"], "100% \"ok\"");
        assert_eq!(a["url"], b["url"]);
    }

    #[test]
    fn json_strings_escape_control_characters() {
        assert_eq!(json_str("a\"b\\c\n\u{1}"), "\"a\\\"b\\\\c\\n\\u0001\"");
    }
}
