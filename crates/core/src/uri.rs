//! The badge URL format.
//!
//! ```text
//! /badge/<label>-<message>-<color>.svg        label + message + color
//! /badge/<message>-<color>.svg                no label
//! /badge.svg?label=..&message=..&color=..     same thing as query params
//! ```
//!
//! Escapes inside the path (same as shields.io): `--` is a literal `-`,
//! `__` is a literal `_`, and a single `_` is a space. Optional query params
//! on either form: `labelColor`, `style`, `emoji`, `anim` (any number of
//! animations), `size` (0.5 to 4, e.g. `size=2`), `speed` (0.25 to 4) and
//! `compact` (keep an animated badge at its normal size).
//!
//! Links carry the rendering version they were made with, right after `/badge/`:
//! `/badge/v1/<label>-<message>-<color>.svg` and `/badge/v1.svg?label=..`. A
//! versioned link draws the same badge forever (see [`crate::render::VERSION`]);
//! without a version, a link means "the newest" and may change.
//!
//! The server only ever *parses* ([`parse_request`]); the browser app only
//! ever *builds* ([`build_badge_url`]). Both live here so they can't drift.

use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

use crate::render::{
    anims_to_param, factor_to_param, parse_anims, parse_factor, BadgeOpts, SIZE_RANGE, SPEED_RANGE,
};

const DASH: char = '\u{0}';
const UNDER: char = '\u{1}';

/// What `encodeURIComponent` leaves alone, so URLs stay identical to the ones
/// earlier versions produced.
const COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

// ---------------------------------------------------------------- parsing

#[derive(Debug, PartialEq, Eq)]
pub struct Segment {
    pub label: String,
    pub message: String,
    pub color: Option<String>,
}

fn decode_part(s: &str) -> String {
    s.replace('_', " ").replace(DASH, "-").replace(UNDER, "_")
}

/// Parse the (already percent-decoded) last path segment of `/badge/<segment>`.
pub fn parse_segment(segment: &str) -> Segment {
    let seg = match segment.len().checked_sub(4) {
        Some(at) if segment.is_char_boundary(at) && segment[at..].eq_ignore_ascii_case(".svg") => {
            &segment[..at]
        }
        _ => segment,
    };
    let seg = seg
        .replace("--", &DASH.to_string())
        .replace("__", &UNDER.to_string());
    let parts: Vec<&str> = seg.split('-').collect();
    match parts.as_slice() {
        [only] => Segment {
            label: String::new(),
            message: decode_part(only),
            color: None,
        },
        [message, color] => Segment {
            label: String::new(),
            message: decode_part(message),
            color: Some(decode_part(color)),
        },
        // 3+ parts: first is the label, last the color, anything between is the message
        [label, middle @ .., color] => Segment {
            label: decode_part(label),
            message: middle
                .iter()
                .map(|p| decode_part(p))
                .collect::<Vec<_>>()
                .join("-"),
            color: Some(decode_part(color)),
        },
        [] => unreachable!("split always yields at least one part"),
    }
}

/// First value for `key` in a parsed query string (like `URLSearchParams.get`).
fn first<'a>(query: &'a [(String, String)], key: &str) -> Option<&'a str> {
    query
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

/// Combine an optional path segment with the query string into render options.
/// Query params win over the path.
pub fn badge_opts(segment: Option<&Segment>, query: &[(String, String)]) -> BadgeOpts {
    BadgeOpts {
        label: Some(
            first(query, "label")
                .map(str::to_string)
                .unwrap_or_else(|| segment.map(|s| s.label.clone()).unwrap_or_default()),
        ),
        message: Some(
            first(query, "message")
                .map(str::to_string)
                .unwrap_or_else(|| segment.map(|s| s.message.clone()).unwrap_or_default()),
        ),
        color: first(query, "color")
            .map(str::to_string)
            .or_else(|| segment.and_then(|s| s.color.clone())),
        label_color: first(query, "labelColor")
            .or_else(|| first(query, "labelcolor"))
            .map(str::to_string),
        style: first(query, "style").map(str::to_string),
        emoji: Some(first(query, "emoji").unwrap_or("").to_string()),
        // `?anim=shine,blink` (also `?anim=shine&anim=blink`), any number of them
        animations: parse_anims(
            &query
                .iter()
                .filter(|(k, _)| k == "anim")
                .map(|(_, v)| v.as_str())
                .collect::<Vec<_>>()
                .join(","),
        ),
        size: first(query, "size").and_then(|s| parse_factor(s, SIZE_RANGE)),
        speed: first(query, "speed").and_then(|s| parse_factor(s, SPEED_RANGE)),
        // `?compact`, `?compact=1`, `?compact=true`... anything but an explicit no
        // set by `parse_request` from the path (`/badge/v1/...`)
        version: None,
        logo: first(query, "logo").map(str::to_string),
        logo_color: first(query, "logoColor")
            .or_else(|| first(query, "logocolor"))
            .map(str::to_string),
        compact: first(query, "compact").is_some_and(|v| {
            !["0", "false", "no", "off"].contains(&v.trim().to_ascii_lowercase().as_str())
        }),
    }
}

/// What a request path means.
// lives only while a request is parsed, so the size of the Badge variant doesn't matter
#[allow(clippy::large_enum_variant)]
#[derive(Debug, PartialEq, Eq)]
pub enum Parsed {
    /// Not a badge route at all (the caller can fall through to static files).
    NotBadge,
    /// A badge route with a malformed percent-escape.
    BadUrl,
    Badge(BadgeOpts),
}

/// The whole server-side job: request path (+ query string) -> render options.
pub fn parse_request(path: &str, query: Option<&str>) -> Parsed {
    let pairs: Vec<(String, String)> = query
        .map(|q| form_urlencoded::parse(q.as_bytes()).into_owned().collect())
        .unwrap_or_default();

    let (version, path) = split_version(path);
    let with_version = |o: BadgeOpts| Parsed::Badge(BadgeOpts { version, ..o });
    if path == "/badge.svg" {
        return with_version(badge_opts(None, &pairs));
    }
    let Some(raw) = path.strip_prefix("/badge/") else {
        return Parsed::NotBadge;
    };
    if raw.is_empty() || raw.contains('/') {
        return Parsed::NotBadge;
    }
    let Ok(decoded) = percent_decode_str(raw).decode_utf8() else {
        return Parsed::BadUrl;
    };
    with_version(badge_opts(Some(&parse_segment(&decoded)), &pairs))
}

/// `/badge/v1/<segment>` -> (1, `/badge/<segment>`) and `/badge/v1.svg` -> (1, `/badge.svg`).
/// Links without a version mean "the newest".
fn split_version(path: &str) -> (Option<u16>, String) {
    let Some(rest) = path.strip_prefix("/badge/v") else {
        return (None, path.to_string());
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (number, after) = rest.split_at(digits);
    match (number.parse::<u16>(), after) {
        (Ok(v), ".svg") => (Some(v), "/badge.svg".to_string()),
        (Ok(v), after) if after.starts_with('/') => (Some(v), format!("/badge{after}")),
        _ => (None, path.to_string()),
    }
}

// ---------------------------------------------------------------- building

/// Escape one piece of text for the path form.
pub fn encode_part(s: &str) -> String {
    let t = s.replace('-', "--").replace('_', "__").replace(' ', "_");
    utf8_percent_encode(&t, COMPONENT).to_string()
}

fn bare(c: &str) -> &str {
    let c = c.trim();
    c.strip_prefix('#').unwrap_or(c)
}

/// Build a shareable badge URL. `base` must end with `/`.
///
/// Defaults are left out so links stay short: a grey label color, the flat
/// style and an empty emoji don't appear in the URL.
pub fn build_badge_url(base: &str, o: &BadgeOpts) -> String {
    let label = o.label.as_deref().unwrap_or("").trim();
    let message = o.message.as_deref().unwrap_or("").trim();
    let color = match o.color.as_deref() {
        Some(c) if !c.trim().is_empty() => bare(c),
        _ => "blue",
    };

    let mut url = String::from(base);
    url.push_str("badge/");
    // the version comes first: it says how to read everything after it
    if let Some(v) = o.version {
        url.push_str(&format!("v{v}/"));
    }
    if !label.is_empty() {
        url.push_str(&encode_part(label));
        url.push('-');
    }
    url.push_str(&encode_part(message));
    url.push('-');
    url.push_str(&encode_part(color));
    url.push_str(".svg");

    let mut query = Vec::new();
    if let Some(lc) = o.label_color.as_deref() {
        let lc = bare(lc);
        if !lc.is_empty() && !lc.eq_ignore_ascii_case("555555") && !lc.eq_ignore_ascii_case("grey")
        {
            query.push(format!("labelColor={}", utf8_percent_encode(lc, COMPONENT)));
        }
    }
    if let Some(style) = o.style.as_deref() {
        if !style.is_empty() && style != "flat" {
            query.push(format!("style={}", utf8_percent_encode(style, COMPONENT)));
        }
    }
    if let Some(emoji) = o.emoji.as_deref() {
        if !emoji.is_empty() {
            query.push(format!("emoji={}", utf8_percent_encode(emoji, COMPONENT)));
        }
    }
    if let Some(logo) = o.logo.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
        query.push(format!("logo={}", utf8_percent_encode(logo, COMPONENT)));
        if let Some(c) = o.logo_color.as_deref().map(bare).filter(|c| !c.is_empty()) {
            query.push(format!("logoColor={}", utf8_percent_encode(c, COMPONENT)));
        }
    }
    if let Some(size) = o.size.filter(|&s| s != 100) {
        query.push(format!("size={}", factor_to_param(size)));
    }
    if !o.animations.is_empty() {
        // names are plain ascii and commas are fine in a query string, so keep it readable
        query.push(format!("anim={}", anims_to_param(&o.animations)));
        // speed only means something for animated badges
        if let Some(speed) = o.speed.filter(|&s| s != 100) {
            query.push(format!("speed={}", factor_to_param(speed)));
        }
        if o.compact {
            query.push("compact=1".into());
        }
    }
    if !query.is_empty() {
        url.push('?');
        url.push_str(&query.join("&"));
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Anim;

    fn seg(s: &str) -> (String, String, Option<String>) {
        let s = parse_segment(s);
        (s.label, s.message, s.color)
    }

    #[test]
    fn three_parts() {
        assert_eq!(
            seg("build-passing-brightgreen.svg"),
            ("build".into(), "passing".into(), Some("brightgreen".into()))
        );
    }

    #[test]
    fn escapes() {
        assert_eq!(
            seg("made_with-dash--and__under-ec4899.svg"),
            (
                "made with".into(),
                "dash-and_under".into(),
                Some("ec4899".into())
            )
        );
    }

    #[test]
    fn two_and_one_parts() {
        assert_eq!(
            seg("solo-blue.svg"),
            ("".into(), "solo".into(), Some("blue".into()))
        );
        assert_eq!(seg("just.svg"), ("".into(), "just".into(), None));
    }

    #[test]
    fn unescaped_dashes_in_the_middle_are_tolerated() {
        assert_eq!(
            seg("lbl-some-long-message-red.svg"),
            ("lbl".into(), "some-long-message".into(), Some("red".into()))
        );
    }

    #[test]
    fn svg_extension_is_optional_and_case_insensitive() {
        assert_eq!(parse_segment("a-b-red"), parse_segment("a-b-red.SVG"));
    }

    #[test]
    fn non_ascii_does_not_panic() {
        assert_eq!(parse_segment("ü.sv-é.svg").message, "ü.sv");
        assert_eq!(parse_segment("é").message, "é");
    }

    #[test]
    fn query_overrides_path() {
        let s = parse_segment("a-b-red.svg");
        let q = vec![
            ("message".to_string(), "override".to_string()),
            ("style".to_string(), "pill".to_string()),
        ];
        let o = badge_opts(Some(&s), &q);
        assert_eq!(o.label.as_deref(), Some("a"));
        assert_eq!(o.message.as_deref(), Some("override"));
        assert_eq!(o.color.as_deref(), Some("red"));
        assert_eq!(o.style.as_deref(), Some("pill"));
    }

    #[test]
    fn routes() {
        assert_eq!(parse_request("/", None), Parsed::NotBadge);
        assert_eq!(parse_request("/badge/", None), Parsed::NotBadge);
        assert_eq!(parse_request("/badge/a/b", None), Parsed::NotBadge);
        assert_eq!(parse_request("/badges/x.svg", None), Parsed::NotBadge);
        assert_eq!(
            parse_request("/badge/%E0%A4%A-red.svg", None),
            Parsed::BadUrl
        );
        match parse_request("/badge.svg", Some("message=hi&color=red")) {
            Parsed::Badge(o) => assert_eq!(o.message.as_deref(), Some("hi")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn encode_matches_encode_uri_component() {
        assert_eq!(encode_part("a-b_c d"), "a--b__c_d");
        assert_eq!(encode_part("100% / ?&# done"), "100%25_%2F_%3F%26%23_done");
        assert_eq!(encode_part("café ✓"), "caf%C3%A9_%E2%9C%93");
        assert_eq!(encode_part("it's (ok)! ~*."), "it's_(ok)!_~*.");
    }

    #[test]
    fn builder_shape() {
        let o = |label: &str, message: &str, color: &str| BadgeOpts {
            label: Some(label.into()),
            message: Some(message.into()),
            color: Some(color.into()),
            ..Default::default()
        };
        let b = "https://x.test/";
        assert_eq!(
            build_badge_url(b, &o("build", "passing", "#44cc11")),
            "https://x.test/badge/build-passing-44cc11.svg"
        );
        assert_eq!(
            build_badge_url(b, &o("", "solo", "blue")),
            "https://x.test/badge/solo-blue.svg"
        );
        let full = BadgeOpts {
            style: Some("pill".into()),
            label_color: Some("#222".into()),
            emoji: Some("🔥".into()),
            ..o("my label", "x", "red")
        };
        assert_eq!(
            build_badge_url(b, &full),
            "https://x.test/badge/my_label-x-red.svg?labelColor=222&style=pill&emoji=%F0%9F%94%A5"
        );
        // defaults stay out of the URL
        let plain = BadgeOpts {
            style: Some("flat".into()),
            label_color: Some("#555555".into()),
            emoji: Some(String::new()),
            ..o("a", "b", "red")
        };
        assert!(!build_badge_url(b, &plain).contains('?'));
        // missing color falls back to blue
        let no_color = BadgeOpts {
            color: None,
            ..o("a", "b", "")
        };
        assert!(build_badge_url(b, &no_color).ends_with("-blue.svg"));
    }

    #[test]
    fn build_then_parse_round_trips_awkward_text() {
        let all = Anim::ALL.to_vec();
        let cases = [
            ("build", "passing", "44cc11", None, None, "", vec![]),
            (
                "my label",
                "a-b_c d",
                "ec4899",
                Some("pill"),
                Some("222222"),
                "🔥",
                vec![Anim::Shine, Anim::Blink],
            ),
            ("", "100% / ?&# done", "blue", None, None, "", all),
            (
                "ünï",
                "çödé ✓",
                "red",
                Some("for-the-badge"),
                None,
                "",
                vec![Anim::Typing],
            ),
            ("a", "it's \"quoted\" <b>", "red", None, None, "", vec![]),
        ];
        for (label, message, color, style, lc, emoji, animations) in cases {
            let opts = BadgeOpts {
                label: Some(label.into()),
                message: Some(message.into()),
                color: Some(color.into()),
                style: style.map(Into::into),
                label_color: lc.map(Into::into),
                emoji: Some(emoji.into()),
                animations,
                ..Default::default()
            };
            let url = build_badge_url("/", &opts);
            let (path, query) = match url.split_once('?') {
                Some((p, q)) => (p, Some(q)),
                None => (url.as_str(), None),
            };
            let Parsed::Badge(back) = parse_request(path, query) else {
                panic!("{url} did not parse");
            };
            assert_eq!(back, opts, "{url}");
        }
    }

    #[test]
    fn animations_in_the_url() {
        let opts = |q: &str| match parse_request("/badge/a-b-red.svg", Some(q)) {
            Parsed::Badge(o) => o.animations,
            other => panic!("{other:?}"),
        };
        assert_eq!(opts("anim=shine"), vec![Anim::Shine]);
        // order, duplicates, case, separators and repeats all collapse to one canonical list
        assert_eq!(
            opts("anim=blink,SHINE,blink"),
            vec![Anim::Shine, Anim::Blink]
        );
        assert_eq!(opts("anim=blink+shine"), vec![Anim::Shine, Anim::Blink]);
        assert_eq!(opts("anim=blink%20shine"), vec![Anim::Shine, Anim::Blink]);
        assert_eq!(
            opts("anim=blink&anim=shine"),
            vec![Anim::Shine, Anim::Blink]
        );
        // unknown names are ignored rather than breaking the badge
        assert_eq!(
            opts("anim=nonsense,typing,%3Cscript%3E"),
            vec![Anim::Typing]
        );
        assert_eq!(opts("anim="), vec![]);
        assert_eq!(opts("style=pill"), vec![]);
        // every animation at once
        assert_eq!(
            opts(&format!(
                "anim={}",
                Anim::ALL
                    .iter()
                    .rev()
                    .map(|a| a.name())
                    .collect::<Vec<_>>()
                    .join(",")
            )),
            Anim::ALL.to_vec()
        );
    }

    #[test]
    fn size_and_speed_in_the_url() {
        let opts = |q: &str| match parse_request("/badge/a-b-red.svg", Some(q)) {
            Parsed::Badge(o) => (o.size, o.speed),
            other => panic!("{other:?}"),
        };
        assert_eq!(opts("size=2&speed=0.5"), (Some(200), Some(50)));
        assert_eq!(opts("size=1.5x&speed=3"), (Some(150), Some(300)));
        // out of range is clamped, 1x and junk mean "normal"
        assert_eq!(opts("size=99&speed=0"), (Some(400), Some(25)));
        assert_eq!(opts("size=1&speed=1.00"), (None, None));
        assert_eq!(opts("size=big&speed=NaN"), (None, None));
        assert_eq!(opts("size=inf&speed=-inf"), (None, None));

        let o = BadgeOpts {
            label: Some(String::new()),
            message: Some("x".into()),
            color: Some("red".into()),
            emoji: Some(String::new()),
            size: Some(150),
            speed: Some(200),
            ..Default::default()
        };
        // speed is left out of still badges, where it would do nothing
        assert_eq!(build_badge_url("/", &o), "/badge/x-red.svg?size=1.5");
        let animated = BadgeOpts {
            animations: vec![Anim::Fire],
            ..o
        };
        let url = build_badge_url("/", &animated);
        assert_eq!(url, "/badge/x-red.svg?size=1.5&anim=fire&speed=2");
        let (path, query) = url.split_once('?').unwrap();
        assert_eq!(parse_request(path, Some(query)), Parsed::Badge(animated));
    }

    #[test]
    fn built_links_use_the_canonical_anim_list() {
        let o = BadgeOpts {
            message: Some("x".into()),
            color: Some("red".into()),
            animations: vec![Anim::Bounce, Anim::Shine, Anim::Bounce],
            ..Default::default()
        };
        assert_eq!(
            build_badge_url("/", &o),
            "/badge/x-red.svg?anim=shine,bounce"
        );
    }
}

#[cfg(test)]
mod compact_tests {
    use super::*;
    use crate::render::Anim;

    fn compact(q: &str) -> bool {
        match parse_request("/badge/a-b-red.svg", Some(q)) {
            Parsed::Badge(o) => o.compact,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn compact_in_the_url() {
        for on in ["compact", "compact=1", "compact=true", "compact=YES"] {
            assert!(compact(on), "{on}");
        }
        for off in [
            "",
            "compact=0",
            "compact=false",
            "compact=no",
            "compact=off",
        ] {
            assert!(!compact(off), "{off}");
        }
        let o = BadgeOpts {
            message: Some("x".into()),
            color: Some("red".into()),
            compact: true,
            ..Default::default()
        };
        // only animated badges carry it: a still badge is already its normal size
        assert_eq!(build_badge_url("/", &o), "/badge/x-red.svg");
        let animated = BadgeOpts {
            animations: vec![Anim::Fire],
            ..o
        };
        assert_eq!(
            build_badge_url("/", &animated),
            "/badge/x-red.svg?anim=fire&compact=1"
        );
    }
}

#[cfg(test)]
mod version_tests {
    use super::*;
    use crate::render::VERSION;

    fn parse(path: &str, q: Option<&str>) -> BadgeOpts {
        match parse_request(path, q) {
            Parsed::Badge(o) => o,
            other => panic!("{path}: {other:?}"),
        }
    }

    #[test]
    fn version_in_the_path() {
        let v1 = parse("/badge/v1/build-passing-green.svg", None);
        assert_eq!(v1.version, Some(1));
        assert_eq!(v1.label.as_deref(), Some("build"));
        let q = parse("/badge/v1.svg", Some("message=hi"));
        assert_eq!((q.version, q.message.as_deref()), (Some(1), Some("hi")));
        // no version: the newest
        assert_eq!(parse("/badge/build-passing-green.svg", None).version, None);
        // a message that merely starts with "v" is not a version
        let msg = parse("/badge/v1.2.3-blue.svg", None);
        assert_eq!(
            (msg.version, msg.message.as_deref()),
            (None, Some("v1.2.3"))
        );
        assert_eq!(parse("/badge/version-1-blue.svg", None).version, None);
        assert_eq!(parse_request("/badge/v1/", None), Parsed::NotBadge);
        assert_eq!(parse_request("/badge/v1/a/b.svg", None), Parsed::NotBadge);
    }

    #[test]
    fn built_links_carry_the_version_and_round_trip() {
        let o = BadgeOpts {
            label: Some("my label".into()),
            message: Some("x".into()),
            color: Some("red".into()),
            style: Some("pill".into()),
            version: Some(VERSION),
            ..Default::default()
        };
        let url = build_badge_url("/", &o);
        assert_eq!(
            url,
            format!("/badge/v{VERSION}/my_label-x-red.svg?style=pill")
        );
        let (path, query) = url.split_once('?').unwrap();
        let back = parse(path, Some(query));
        assert_eq!(back.version, Some(VERSION));
        assert_eq!(build_badge_url("/", &back), url);
        let latest = BadgeOpts { version: None, ..o };
        assert_eq!(
            build_badge_url("/", &latest),
            "/badge/my_label-x-red.svg?style=pill"
        );
    }

    #[test]
    fn unknown_versions_still_draw_a_badge() {
        let at = |v: Option<u16>| {
            BadgeOpts {
                version: v,
                ..Default::default()
            }
            .render_version()
        };
        assert_eq!(at(None), VERSION);
        assert_eq!(at(Some(0)), 1);
        assert_eq!(at(Some(VERSION)), VERSION);
        // a link from a newer server gets the newest version this one knows
        assert_eq!(at(Some(VERSION + 5)), VERSION);
    }
}
