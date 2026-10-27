//! "How maxxed is your README?": find the badges in a GitHub README.
//!
//! Plain logic, no DOM or network (`app.rs` fetches the README), so it's tested
//! natively. The README comes from GitHub already rendered to HTML, so Markdown
//! images, `<img>` tags and reference-style images all arrive as `<img>`.

use badgemaxxing_core::{
    catalog::{Badge, Catalog},
    levels, trophies, unique,
    uri::{parse_request, Parsed},
};

/// `owner/repo` from what someone pastes: `owner/repo`, a github.com link (with or
/// without a path after it), or a clone URL.
pub fn parse_repo(input: &str) -> Option<(String, String)> {
    let s = input.trim();
    let s = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
        .unwrap_or(s);
    let s = s.strip_prefix("www.").unwrap_or(s);
    let s = s.strip_prefix("github.com/").unwrap_or(s);
    let s = s.strip_prefix("git@github.com:").unwrap_or(s);
    let mut parts = s.split(['/', '?', '#']).filter(|p| !p.is_empty());
    let owner = parts.next()?;
    let repo = parts.next()?.trim_end_matches(".git");
    let ok = |p: &str| {
        !p.is_empty()
            && p.len() <= 100
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    (ok(owner) && ok(repo) && !owner.contains('.')).then(|| (owner.to_string(), repo.to_string()))
}

/// The GitHub API address for a repo's README.
pub fn readme_api_url(owner: &str, repo: &str) -> String {
    format!("https://api.github.com/repos/{owner}/{repo}/readme")
}

/// Every image in rendered README HTML: its original address (GitHub proxies images
/// and keeps the original in `data-canonical-src`).
pub fn image_urls(html: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find("<img") {
        let tag = &rest[start..];
        let end = tag.find('>').unwrap_or(tag.len());
        let tag = &tag[..end];
        if let Some(url) = attr(tag, "data-canonical-src").or_else(|| attr(tag, "src")) {
            out.push(unescape(&url));
        }
        rest = &rest[start + end.max(4)..];
    }
    out
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!(" {name}=\"");
    let at = tag.find(&needle)? + needle.len();
    let value = &tag[at..];
    Some(value[..value.find('"')?].to_string())
}

fn unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

/// Which badge service an image comes from, or `None` when it isn't a badge.
pub fn badge_service(url: &str) -> Option<&'static str> {
    let u = url.to_ascii_lowercase();
    let host = u
        .split("://")
        .nth(1)
        .unwrap_or(&u)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    let path = &u[u.find(host).map_or(0, |i| i + host.len())..];
    let has = |s: &str| u.contains(s);
    let service = match host {
        _ if path.contains("/badge/v1/")
            || path.starts_with("/badgemaxxing")
            || path.starts_with("/badgemaxxer/")
            || path.starts_with("/unique/") =>
        {
            "badgemaxxing"
        }
        "img.shields.io" | "shields.io" | "raster.shields.io" => "shields.io",
        "badgen.net" | "flat.badgen.net" => "badgen",
        "github.com" if path.ends_with("/badge.svg") || path.contains("/workflows/") => {
            "GitHub Actions"
        }
        "codecov.io" | "app.codecov.io" => "Codecov",
        "coveralls.io" => "Coveralls",
        "badge.fury.io" => "badge.fury.io",
        "travis-ci.org" | "travis-ci.com" | "api.travis-ci.com" => "Travis CI",
        "circleci.com" | "dl.circleci.com" => "CircleCI",
        "ci.appveyor.com" => "AppVeyor",
        "readthedocs.org" | "readthedocs.com" => "Read the Docs",
        "docs.rs" | "deps.rs" => "docs.rs",
        "pkg.go.dev" | "goreportcard.com" => "Go",
        "snyk.io" => "Snyk",
        "sonarcloud.io" => "SonarCloud",
        "app.codacy.com" | "api.codacy.com" => "Codacy",
        "www.codefactor.io" | "codefactor.io" => "CodeFactor",
        "www.bestpractices.dev"
        | "bestpractices.coreinfrastructure.org"
        | "api.securityscorecards.dev" => "OpenSSF",
        "api.netlify.com" | "app.netlify.com" => "Netlify",
        "forthebadge.com" => "forthebadge",
        "badges.gitter.im" => "Gitter",
        "dcbadge.vercel.app" | "dcbadge.limes.pink" => "Discord",
        "img.buymeacoffee.com" | "ko-fi.com" if has("badge") || has("button") => "sponsor",
        _ if host.contains("badge") || path.ends_with("/badge.svg") || path.contains("/badge/") => {
            "other badges"
        }
        _ => return None,
    };
    Some(service)
}

/// The path (with its query) of a URL, keeping its case: `https://x.dev/a/b?c` -> `/a/b?c`.
fn path_of(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    rest.find('/').map_or("", |i| &rest[i..])
}

/// Which level badge a link is, by its token (`/badgemaxxer/<token>.svg`).
fn level_badge(path: &str) -> Option<usize> {
    let token = path
        .strip_prefix("/badgemaxxer/")?
        .split(['?', '#'])
        .next()?;
    levels::level_by_token(token)
}

/// How many random Maxxing badges the check suggests.
pub const MAXXING_PICKS: usize = 3;

/// The badgemaxxing logo (`/badgemaxxing.svg`).
pub const LOGO_POINTS: usize = 10;
/// An achievement trophy.
pub const TROPHY_POINTS: usize = 7;
/// A unique badge from the gallery.
pub const UNIQUE_POINTS: usize = 8;

/// What one badge is worth, and why in a few words; `None` points is infinite.
///
/// Anyone else's badge: 1. A badgemaxxing badge: 3, or 5 from the Maxxing family,
/// plus 2 for a first animation and 1 for a second. The logo: 10. A trophy: 7.
/// A level badge: what its level says (5, 7, 9… and infinite for the top).
pub fn score(url: &str, service: &str, catalog: &Catalog) -> (Option<usize>, String) {
    if service != "badgemaxxing" {
        return (Some(1), service.to_string());
    }
    let path = path_of(url);
    if let Some(level) = level_badge(path) {
        return (
            levels::badge_points(level),
            format!("level badge: {}", levels::LEVELS[level].name),
        );
    }
    let secret = path
        .strip_prefix("/badgemaxxer/")
        .and_then(|t| t.split(['?', '#']).next())
        .is_some_and(trophies::is_secret);
    if secret {
        return (Some(TROPHY_POINTS), "a trophy".into());
    }
    let unique = path
        .strip_prefix("/unique/")
        .and_then(|t| t.split(['?', '#']).next())
        .and_then(|t| unique::find(t.strip_suffix(".svg").unwrap_or(t)));
    if unique.is_some() {
        return (Some(UNIQUE_POINTS), "a unique badge".into());
    }
    if path.starts_with("/badgemaxxing") {
        return (Some(LOGO_POINTS), "the badgemaxxing logo".into());
    }
    let (route, query) = path
        .split_once('?')
        .map_or((path, None), |(p, q)| (p, Some(q)));
    let Parsed::Badge(o) = parse_request(route, query) else {
        return (Some(3), "a badgemaxxing link".into());
    };
    let family = catalog
        .find(
            o.label.as_deref().unwrap_or(""),
            o.message.as_deref().unwrap_or(""),
        )
        .map(|b| b.category.as_str());
    let (base, kind) = if family == Some("maxxing") {
        (5, "Maxxing badge")
    } else {
        (3, "badgemaxxing badge")
    };
    let n = o.animations.len();
    let bonus = match n {
        0 => 0,
        1 => 2,
        _ => 3,
    };
    let why = match n {
        0 => kind.to_string(),
        1 => format!("{kind}, 1 animation"),
        n => format!("{kind}, {n} animations"),
    };
    (Some(base + bonus), why)
}

/// What one badge is worth; `None` is infinite (the top level's badge).
pub fn badge_points(url: &str, service: &str, catalog: &Catalog) -> Option<usize> {
    score(url, service, catalog).0
}

/// README text rather than a repo: it has Markdown images or `<img>` tags.
/// (Only dev builds take pasted README text: the `dev-readme` feature.)
pub fn looks_like_readme(input: &str) -> bool {
    input.contains("![") || input.contains("<img")
}

/// Image addresses in Markdown: `![alt](url)` and `![alt](url "title")`.
pub fn markdown_image_urls(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("![") {
        let after = &rest[start + 2..];
        let Some(mid) = after.find("](") else {
            break;
        };
        let inner = &after[mid + 2..];
        let Some(end) = inner.find(')') else {
            break;
        };
        let url = inner[..end].trim();
        let url = url.split_once(char::is_whitespace).map_or(url, |(u, _)| u);
        let url = url.trim_matches(['<', '>']);
        if !url.is_empty() {
            out.push(url.to_string());
        }
        rest = &inner[end..];
    }
    out
}

/// What the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Badge URLs, in README order.
    pub badges: Vec<(String, &'static str)>,
    /// Every image, badge or not.
    pub images: usize,
}

impl Report {
    /// A README GitHub rendered to HTML (every image is an `<img>`).
    pub fn from_html(html: &str) -> Report {
        Report::from_images(image_urls(html))
    }

    /// README text pasted in by hand: Markdown images and `<img>` tags.
    pub fn from_text(text: &str) -> Report {
        let mut images = markdown_image_urls(text);
        images.extend(image_urls(text));
        Report::from_images(images)
    }

    fn from_images(images: Vec<String>) -> Report {
        let badges = images
            .iter()
            .filter_map(|u| badge_service(u).map(|s| (u.clone(), s)))
            .collect();
        Report {
            badges,
            images: images.len(),
        }
    }

    /// Each badge with its points and why.
    pub fn scored(&self, catalog: &Catalog) -> Vec<(&str, Option<usize>, String)> {
        self.badges
            .iter()
            .map(|(u, s)| {
                let (p, why) = score(u, s, catalog);
                (u.as_str(), p, why)
            })
            .collect()
    }

    /// The README's points; `None` is infinite.
    pub fn points(&self, catalog: &Catalog) -> Option<usize> {
        self.badges
            .iter()
            .map(|(u, s)| badge_points(u, s, catalog))
            .sum()
    }

    /// The level reached (see [`levels::LEVELS`]).
    pub fn level(&self, catalog: &Catalog) -> usize {
        levels::level_of(self.points(catalog))
    }

    /// `(service, count)`, most used first.
    pub fn by_service(&self) -> Vec<(&'static str, usize)> {
        let mut counts: Vec<(&'static str, usize)> = Vec::new();
        for (_, s) in &self.badges {
            match counts.iter_mut().find(|(name, _)| name == s) {
                Some((_, n)) => *n += 1,
                None => counts.push((s, 1)),
            }
        }
        counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        counts
    }

    /// Gallery badges for the kinds this README doesn't have yet, then a few Maxxing
    /// badges picked at random from `seed`. (No coverage or release badges: those
    /// should show live numbers, which a gallery badge can't.)
    pub fn suggestions<'a>(&self, catalog: &'a Catalog, seed: u64) -> Vec<&'a Badge> {
        // (words that show a README already has this kind, the gallery badge to suggest)
        const KINDS: [(&[&str], (&str, &str)); 4] = [
            (&["license", "/l/"], ("license", "MIT")),
            (
                &[
                    "build",
                    "workflow",
                    "/actions/",
                    "ci.",
                    "travis",
                    "circleci",
                    "pipeline",
                ],
                ("build", "passing"),
            ),
            (&["pr", "pull", "contribut"], ("PRs", "welcome")),
            (
                &["maintain", "commit-activity", "last-commit"],
                ("maintained", "yes"),
            ),
        ];
        let urls: Vec<String> = self
            .badges
            .iter()
            .map(|(u, _)| u.to_ascii_lowercase())
            .collect();
        let mut out: Vec<&Badge> = KINDS
            .iter()
            .filter(|(words, _)| !urls.iter().any(|u| words.iter().any(|w| u.contains(w))))
            .filter_map(|(_, (label, message))| catalog.find(label, message))
            .collect();
        // and some fun: Maxxing badges, a different handful each time
        let mut pool: Vec<&Badge> = catalog
            .badges
            .iter()
            .filter(|b| b.category == "maxxing")
            .collect();
        let mut s = seed | 1;
        for _ in 0..MAXXING_PICKS.min(pool.len()) {
            // xorshift: plenty for picking badges
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            out.push(pool.swap_remove((s % pool.len() as u64) as usize));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repos_from_what_people_paste() {
        let r = |s: &str| parse_repo(s).map(|(o, r)| format!("{o}/{r}"));
        assert_eq!(r("rust-lang/rust").as_deref(), Some("rust-lang/rust"));
        assert_eq!(
            r("https://github.com/rust-lang/rust").as_deref(),
            Some("rust-lang/rust")
        );
        assert_eq!(r("github.com/a/b/tree/main/docs").as_deref(), Some("a/b"));
        assert_eq!(r("https://github.com/a/b.git").as_deref(), Some("a/b"));
        assert_eq!(r("git@github.com:a/b.git").as_deref(), Some("a/b"));
        assert_eq!(r(" a/b?tab=readme "), Some("a/b".into()));
        assert_eq!(r("just-one"), None);
        assert_eq!(r(""), None);
        assert_eq!(r("evil/<script>"), None);
        assert_eq!(r("example.com/a/b"), None);
    }

    #[test]
    fn images_from_rendered_html() {
        let html = r#"<p><a href="x"><img src="https://camo.githubusercontent.com/abc" alt="CI" data-canonical-src="https://img.shields.io/badge/a-b-red?style=flat&amp;logo=rust" style="max-width: 100%;"></a>
<img src="https://github.com/o/r/actions/workflows/ci.yml/badge.svg"><img alt="no src"> <img src="/o/r/raw/main/shot.png"></p>"#;
        assert_eq!(
            image_urls(html),
            vec![
                "https://img.shields.io/badge/a-b-red?style=flat&logo=rust",
                "https://github.com/o/r/actions/workflows/ci.yml/badge.svg",
                "/o/r/raw/main/shot.png",
            ]
        );
    }

    #[test]
    fn badge_services() {
        let s = badge_service;
        assert_eq!(
            s("https://img.shields.io/crates/v/serde"),
            Some("shields.io")
        );
        assert_eq!(
            s("https://github.com/o/r/actions/workflows/ci.yml/badge.svg"),
            Some("GitHub Actions")
        );
        assert_eq!(
            s("https://codecov.io/gh/o/r/branch/main/graph/badge.svg"),
            Some("Codecov")
        );
        assert_eq!(
            s("https://example.dev/badge/v1/build-passing-green.svg"),
            Some("badgemaxxing")
        );
        assert_eq!(
            s("https://example.dev/badgemaxxing.svg"),
            Some("badgemaxxing")
        );
        assert_eq!(s("https://some-badge-host.dev/x.svg"), Some("other badges"));
        // screenshots and logos are not badges
        assert_eq!(s("/o/r/raw/main/screenshot.png"), None);
        assert_eq!(
            s("https://user-images.githubusercontent.com/1/logo.png"),
            None
        );
        assert_eq!(s("https://github.com/o/r/raw/main/logo.svg"), None);
    }

    #[test]
    fn a_report_counts_groups_and_suggests() {
        let html = r#"<img data-canonical-src="https://img.shields.io/badge/license-MIT-blue" src="x">
<img data-canonical-src="https://img.shields.io/crates/v/x" src="x">
<img src="https://github.com/o/r/actions/workflows/ci.yml/badge.svg">
<img src="https://raw.githubusercontent.com/o/r/main/demo.gif">"#;
        let r = Report::from_html(html);
        assert_eq!(r.badges.len(), 3);
        assert_eq!(r.images, 4);
        assert_eq!(
            r.by_service(),
            vec![("shields.io", 2), ("GitHub Actions", 1)]
        );
        assert_eq!(r.points(Catalog::get()), Some(3));
        assert_eq!(r.level(Catalog::get()), 1);
        // it has a license, a build and a version badge: suggest the rest, then the fun
        let c = Catalog::get();
        let suggested = r.suggestions(c, 42);
        let plain: Vec<String> = suggested
            .iter()
            .take(2)
            .map(|b| format!("{} {}", b.label, b.message))
            .collect();
        assert_eq!(plain, vec!["PRs welcome", "maintained yes"]);
        assert_eq!(suggested.len(), 2 + MAXXING_PICKS);
        let fun = &suggested[2..];
        assert!(fun.iter().all(|b| b.category == "maxxing"));
        // three different ones, and another seed picks others
        assert!(fun
            .iter()
            .enumerate()
            .all(|(i, b)| fun[..i].iter().all(|x| !std::ptr::eq(*x, *b))));
        assert_ne!(
            r.suggestions(c, 42)
                .iter()
                .map(|b| &b.message)
                .collect::<Vec<_>>(),
            r.suggestions(c, 7)
                .iter()
                .map(|b| &b.message)
                .collect::<Vec<_>>()
        );
        // the same seed, the same picks
        assert_eq!(
            r.suggestions(c, 42)
                .iter()
                .map(|b| &b.message)
                .collect::<Vec<_>>(),
            suggested.iter().map(|b| &b.message).collect::<Vec<_>>()
        );
        // coverage and release badges are never suggested: they should be live
        for seed in 0..50 {
            assert!(Report::from_html("<p>hi</p>")
                .suggestions(c, seed)
                .iter()
                .all(|b| b.label != "coverage" && b.label != "release"));
        }
        // shields.io's short license path counts as a license badge (from sharkdp/bat)
        let bat = Report::from_html(
            r#"<img data-canonical-src="https://img.shields.io/crates/l/bat.svg" src="x">"#,
        );
        assert!(!bat.suggestions(c, 1).iter().any(|b| b.label == "license"));
        // an empty README gets all four kinds, and the fun
        let empty = Report::from_html("<p>hello</p>");
        assert_eq!((empty.points(c), empty.level(c)), (Some(0), 0));
        assert_eq!(empty.suggestions(c, 1).len(), 4 + MAXXING_PICKS);
    }

    #[test]
    fn points_per_family_animation_and_level() {
        let c = Catalog::get();
        let p = |url: &str| badge_points(url, badge_service(url).unwrap(), c);
        // anyone else's badge
        assert_eq!(p("https://img.shields.io/badge/a-b-red"), Some(1));
        // ours: 3, or 5 from the Maxxing family
        assert_eq!(
            p("https://bm.dev/badge/v1/build-passing-brightgreen.svg"),
            Some(3)
        );
        let vibe = c
            .badges
            .iter()
            .find(|b| b.category == "maxxing" && b.unique.is_empty())
            .unwrap();
        let vibe_url = format!(
            "https://bm.dev{}",
            badgemaxxing_core::uri::build_badge_url(
                "/",
                &badgemaxxing_core::BadgeOpts {
                    version: Some(1),
                    ..vibe.opts("flat")
                }
            )
        );
        assert_eq!(p(&vibe_url), Some(5));
        // animations: +2 for the first, +1 for the second, then nothing
        assert_eq!(p("https://bm.dev/badge/v1/a-b-red.svg?anim=shine"), Some(5));
        assert_eq!(
            p("https://bm.dev/badge/v1/a-b-red.svg?anim=shine,blink"),
            Some(6)
        );
        assert_eq!(
            p("https://bm.dev/badge/v1/a-b-red.svg?anim=shine,blink,fire,glow"),
            Some(6)
        );
        // the logo, a trophy, and the level badges: 5, 7, 9… then infinite
        assert_eq!(p("https://bm.dev/badgemaxxing.svg"), Some(LOGO_POINTS));
        let trophy = format!("https://bm.dev/{}", trophies::badge_path("taste").unwrap());
        assert_eq!(p(&trophy), Some(TROPHY_POINTS));
        assert_eq!(p("https://bm.dev/unique/farming.svg"), Some(UNIQUE_POINTS));
        assert_eq!(
            p("https://bm.dev/unique/aura.svg?size=2"),
            Some(UNIQUE_POINTS)
        );
        let level = |n: usize| format!("https://bm.dev/{}", levels::badge_path(n).unwrap());
        assert_eq!(p(&level(1)), Some(5));
        assert_eq!(p(&level(2)), Some(7));
        assert_eq!(p(&level(6)), None);
        // a guessed number is just one of our links, not a level badge
        assert_eq!(p("https://bm.dev/badgemaxxer/6.svg"), Some(3));
    }

    #[test]
    fn levels_from_a_readme() {
        let c = Catalog::get();
        let img = |u: &str| format!(r#"<img src="{u}">"#);
        let shields = img("https://img.shields.io/badge/a-b-red");
        assert_eq!(Report::from_html(&shields.repeat(4)).level(c), 1);
        assert_eq!(Report::from_html(&shields.repeat(5)).level(c), 2);
        // one top-level badge is infinite: straight to the top
        let top = Report::from_html(&format!(
            "{shields}{}",
            img(&format!(
                "https://bm.dev/{}",
                levels::badge_path(6).unwrap()
            ))
        ));
        assert_eq!(top.points(c), None);
        assert_eq!(top.level(c), levels::TOP);
    }

    #[test]
    fn every_badge_says_what_it_gave() {
        let c = Catalog::get();
        let why = |url: &str| score(url, badge_service(url).unwrap(), c).1;
        assert_eq!(why("https://img.shields.io/badge/a-b-red"), "shields.io");
        assert_eq!(
            why("https://bm.dev/badge/v1/a-b-red.svg?anim=shine,blink"),
            "badgemaxxing badge, 2 animations"
        );
        assert_eq!(
            why("https://bm.dev/badge/v1/works-on_my_machine-e36209.svg?anim=fire"),
            "Maxxing badge, 1 animation"
        );
        assert_eq!(
            why("https://bm.dev/badgemaxxing.svg"),
            "the badgemaxxing logo"
        );
        let six = format!("https://bm.dev/{}", levels::badge_path(6).unwrap());
        assert_eq!(why(&six), "level badge: Ascended");
    }

    #[test]
    fn pasted_readme_text_is_scored_too() {
        assert!(looks_like_readme(
            "![a](https://img.shields.io/badge/a-b-red)"
        ));
        assert!(looks_like_readme(r#"<img src="https://x.dev/b.svg">"#));
        assert!(!looks_like_readme("vitejs/vite"));
        let text = r#"# hi [![CI](https://img.shields.io/badge/a-b-red "title")](https://x) ![logo](https://bm.dev/badgemaxxing.svg) <img src="https://bm.dev/badge/v1/a-b-red.svg?anim=shine"> ![shot](docs/screenshot.png)"#;
        let r = Report::from_text(text);
        assert_eq!(r.images, 4);
        assert_eq!(r.badges.len(), 3);
        // 1 + 10 + (3 + 2)
        assert_eq!(r.points(Catalog::get()), Some(16));
    }
}
