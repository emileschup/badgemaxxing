//! The README check's levels, and the secret badge each one unlocks.
//!
//! Each level badge stacks regular animations (more of them as you climb) and is
//! wrapped in an effect no badge link can ask for, from a small breathing underline
//! to an orbiting fireball under a crown. The server hands them out at
//! `/badgemaxxer/<token>.svg`, behind a random token per level so they can't be
//! guessed. Like the logo, they aren't versioned.

use crate::render::{num, render, Anim, BadgeOpts, SIZE_RANGE, VERSION};

/// One step of the climb: reached at `min` points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub name: &'static str,
    pub tagline: &'static str,
    pub min: usize,
}

/// From nothing to transcendence. Level 0 has no badge; every other level unlocks one.
pub const LEVELS: [Level; 7] = [
    Level {
        name: "NPC README",
        tagline: "Zero badges. Nobody can tell what this repo is about. We need to talk.",
        min: 0,
    },
    Level {
        name: "Barely trying",
        tagline: "A badge or two. It's a start, king.",
        min: 1,
    },
    Level {
        name: "Mid",
        tagline: "Respectable, not memorable. Keep going.",
        min: 5,
    },
    Level {
        name: "Maxxing",
        tagline: "Now we're talking. This README has presence.",
        min: 12,
    },
    Level {
        name: "Turbo Maxxing",
        tagline: "This README is ruling above.",
        min: 25,
    },
    Level {
        name: "Maxxed out",
        tagline: "Peak form. One last push.",
        min: 45,
    },
    Level {
        name: "Ascended",
        tagline: "Badge transcendence achieved. Nothing left to maxx.",
        min: 75,
    },
];

/// The highest level: its badge is worth infinite points.
pub const TOP: usize = LEVELS.len() - 1;

/// Each level's badge address token (index = level; level 0 has no badge). Random, so
/// typing `/badgemaxxer/6` gets you nothing. Changing one breaks the links already out there.
const TOKENS: [&str; LEVELS.len()] = [
    "",
    "560141aaf3e956f9",
    "be17aeb87f3d7193",
    "f11e32902ccf27db",
    "246a847d46e68667",
    "e2340c9e63043df9",
    "f093a9986898db6d",
];

/// A level's badge address, relative to the site: `badgemaxxer/<token>.svg`.
pub fn badge_path(level: usize) -> Option<String> {
    (1..=TOP)
        .contains(&level)
        .then(|| format!("badgemaxxer/{}.svg", TOKENS[level]))
}

/// The level whose badge has this token (with or without `.svg`).
pub fn level_by_token(token: &str) -> Option<usize> {
    let token = token.strip_suffix(".svg").unwrap_or(token);
    (1..=TOP).find(|&l| TOKENS[l] == token)
}

/// The level reached with `points` (`None` = infinite).
pub fn level_of(points: Option<usize>) -> usize {
    match points {
        None => TOP,
        Some(p) => LEVELS.iter().rposition(|l| p >= l.min).unwrap_or(0),
    }
}

/// What a level's badge is worth when it's in a README: 5, 7, 9… and infinite for the top.
pub fn badge_points(level: usize) -> Option<usize> {
    (level < TOP).then(|| 5 + 2 * (level.saturating_sub(1)))
}

/// The regular badge inside each level's effect.
fn inner(level: usize) -> BadgeOpts {
    let b = |message: &str, color: &str, style: &str, animations: Vec<Anim>| BadgeOpts {
        label: Some("badgemaxxer".into()),
        message: Some(message.into()),
        color: Some(color.into()),
        label_color: Some("#111111".into()),
        style: Some(style.into()),
        animations,
        version: Some(VERSION),
        ..Default::default()
    };
    match level {
        1 => b("barely trying", "#6e7781", "flat", vec![Anim::Pulse]),
        2 => b("mid", "#0969da", "flat", vec![Anim::Shine]),
        3 => b("maxxing", "#8250df", "pill", vec![Anim::Shine, Anim::Glow]),
        4 => b(
            "turbo maxxing",
            "#0ea5e9",
            "for-the-badge",
            vec![Anim::Shine, Anim::Gradient, Anim::Sparkle],
        ),
        5 => b(
            "maxxed out",
            "#e5534b",
            "for-the-badge",
            vec![
                Anim::Shine,
                Anim::Engulf,
                Anim::Glow,
                Anim::Shake,
                Anim::Lava,
            ],
        ),
        _ => BadgeOpts {
            label: Some("ascended".into()),
            message: Some("badgemaxxer".into()),
            color: Some("#8b5cf6".into()),
            emoji: Some("👑".into()),
            animations: vec![
                Anim::Shine,
                Anim::Bounce,
                Anim::Rainbow,
                Anim::Sparkle,
                Anim::Glow,
            ],
            ..b("", "", "for-the-badge", vec![])
        },
    }
}

fn attr(svg: &str, name: &str) -> f64 {
    svg.split(&format!(" {name}=\""))
        .nth(1)
        .and_then(|v| v.split('"').next())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// Sunburst rays from the badge's centre, slowly turning (levels 5 and 6).
fn rays(cx: f64, cy: f64, reach: f64, color: &str, count: usize) -> String {
    (0..count)
        .map(|i| {
            let a = i as f64 * 360.0 / count as f64;
            format!(
                "<path d=\"M{},{} l-3,-{} h6 Z\" fill=\"{color}\" transform=\"rotate({} {} {})\"/>",
                num(cx),
                num(cy),
                num(reach),
                num(a),
                num(cx),
                num(cy)
            )
        })
        .collect()
}

/// A level's secret badge (`level` 1 to 6). `size` is in hundredths like a badge's `?size=`.
pub fn render_level(level: usize, size: Option<u16>) -> Option<String> {
    if !(1..=TOP).contains(&level) {
        return None;
    }
    let badge = render(&inner(level));
    let (bw, bh) = (attr(&badge, "width"), attr(&badge, "height"));
    let room = [0.0, 6.0, 9.0, 12.0, 13.0, 18.0, 22.0][level];
    let (vw, vh) = (bw + room * 2.0, bh + room * 2.0);
    let (cx, cy) = (vw / 2.0, vh / 2.0);
    let k = size.map_or(1.0, |s| {
        f64::from(s.clamp(SIZE_RANGE.0, SIZE_RANGE.1)) / 100.0
    });

    // (css, behind the badge, in front of it): each level's own effect
    let (css, behind, front) = match level {
        // a gradient underline that breathes
        1 => (
            "@keyframes l1{0%,100%{transform:scaleX(.55);opacity:.5}50%{transform:scaleX(1);opacity:1}}\
.l1{transform-box:fill-box;transform-origin:center;animation:l1 2.4s ease-in-out infinite}"
                .to_string(),
            String::new(),
            format!(
                "<rect class=\"l1\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"2\" rx=\"1\" fill=\"url(#lg)\"/>",
                num(room + 4.0),
                num(room + bh + 2.0),
                num(bw - 8.0)
            ),
        ),
        // four stars twinkling at the corners
        2 => {
            let star = |x: f64, y: f64, d: f64| {
                format!(
                    "<g transform=\"translate({} {})\"><path class=\"l2\" style=\"animation-delay:-{}s\" d=\"M0,-4L1,-1L4,0L1,1L0,4L-1,1L-4,0L-1,-1Z\" fill=\"#ffd23f\"/></g>",
                    num(x),
                    num(y),
                    num(d)
                )
            };
            (
                "@keyframes l2{0%,100%{transform:scale(.2) rotate(0);opacity:.2}50%{transform:scale(1) rotate(90deg);opacity:1}}\
.l2{transform-box:fill-box;transform-origin:center;animation:l2 1.8s ease-in-out infinite}"
                    .to_string(),
                String::new(),
                star(room - 2.0, room - 2.0, 0.0)
                    + &star(vw - room + 2.0, room - 2.0, 0.45)
                    + &star(vw - room + 2.0, vh - room + 2.0, 0.9)
                    + &star(room - 2.0, vh - room + 2.0, 1.35),
            )
        }
        // a tilted planet ring: its far half goes behind the badge, its near half crosses
        // in front, and the moon passes in front along the bottom, behind along the top
        3 => {
            let (rx, ry) = (vw / 2.0 - 3.0, bh * 0.42);
            let arc = |sweep: u8| {
                format!(
                    "M{},{} a{},{} 0 0,{sweep} {},0",
                    num(cx - rx),
                    num(cy),
                    num(rx),
                    num(ry),
                    num(rx * 2.0)
                )
            };
            // the whole orbit, starting at the left and going along the bottom first
            let orbit = format!("{} a{},{} 0 0,0 -{},0", arc(0), num(rx), num(ry), num(rx * 2.0));
            let tilt = format!("rotate(-8 {} {})", num(cx), num(cy));
            let ring = |sweep: u8| {
                format!(
                    "<g transform=\"{tilt}\"><path class=\"l3\" d=\"{}\" fill=\"none\" stroke=\"url(#lg)\" stroke-width=\"1.6\" stroke-dasharray=\"14 6\" opacity=\".95\"/></g>",
                    arc(sweep)
                )
            };
            let moon = |side: &str| {
                format!(
                    "<g transform=\"{tilt}\"><circle class=\"l3m {side}\" r=\"2.8\" fill=\"#ffd23f\"/></g>"
                )
            };
            (
                format!(
                    "@keyframes l3{{to{{stroke-dashoffset:-40}}}}.l3{{animation:l3 2s linear infinite}}\
@keyframes l3m{{from{{offset-distance:0%}}to{{offset-distance:100%}}}}\
@keyframes l3n{{0%,49.9%{{opacity:1}}50%,100%{{opacity:0}}}}@keyframes l3f{{0%,49.9%{{opacity:0}}50%,100%{{opacity:1}}}}\
.l3m{{offset-path:path('{orbit}');offset-rotate:0deg}}\
.l3m.near{{animation:l3m 3.2s linear infinite,l3n 3.2s linear infinite}}\
.l3m.far{{animation:l3m 3.2s linear infinite,l3f 3.2s linear infinite}}"
                ),
                // behind the badge: the top arc and the moon on its way back
                ring(1) + &moon("far"),
                // in front: the bottom arc and the moon coming round
                ring(0) + &moon("near"),
            )
        }
        // turbo: speed lines streaking past, above and below the badge
        4 => {
            let lines: String = [
                (2.5, 0.0, 26.0),
                (6.0, 0.3, 38.0),
                (9.5, 0.55, 20.0),
                (vh - 9.5, 0.15, 30.0),
                (vh - 6.0, 0.45, 42.0),
                (vh - 2.5, 0.65, 24.0),
            ]
            .iter()
            .map(|(y, d, len)| {
                format!(
                    "<rect class=\"l4\" x=\"{}\" y=\"{}\" width=\"{len}\" height=\"1.8\" rx=\".9\" fill=\"url(#lg)\" style=\"animation-delay:-{d}s\"/>",
                    num(vw),
                    num(*y)
                )
            })
            .collect();
            (
                format!(
                    "@keyframes l4{{from{{transform:translateX(0);opacity:0}}15%{{opacity:1}}85%{{opacity:1}}to{{transform:translateX(-{}px);opacity:0}}}}\
.l4{{animation:l4 .8s linear infinite}}",
                    num(vw + 50.0)
                ),
                lines,
                String::new(),
            )
        }
        // maxed out: a slowly turning burst of rays
        5 => (
            format!(
                "@keyframes l5{{to{{transform:rotate(360deg)}}}}.l5{{transform-origin:{}px {}px;animation:l5 9s linear infinite}}",
                num(cx),
                num(cy)
            ),
            format!(
                "<g class=\"l5\" opacity=\".55\">{}</g>",
                rays(cx, cy, vw / 2.0, "url(#lr)", 16)
            ),
            String::new(),
        ),
        // ascended: golden sunburst, an orbiting fireball with a trail, and a floating crown
        _ => {
            let (x0, y0, x1, y1) = (room + 3.0, room + 3.0, room + bw - 3.0, room + bh - 3.0);
            let orbit = format!("M{},{} H{} V{} H{} Z", num(x0), num(y0), num(x1), num(y1), num(x0));
            let trail: String = ["#fffbe0", "#ffe14d", "#ffb000", "#ff7a00", "#ff4fa3", "#b48cff", "#2ef2ff", "#2ef2ff"]
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    format!(
                        "<circle class=\"l6\" r=\"{}\" fill=\"{c}\" opacity=\"{}\" style=\"animation-delay:-{}s\"/>",
                        num(3.0 - i as f64 * 0.3),
                        num(1.0 - i as f64 * 0.1),
                        num(2.6 - i as f64 * 0.045)
                    )
                })
                .collect();
            (
                format!(
                    "@keyframes l6{{from{{offset-distance:0%}}to{{offset-distance:100%}}}}\
.l6{{offset-path:path('{orbit}');offset-rotate:0deg;animation:l6 2.6s linear infinite}}\
@keyframes l5{{to{{transform:rotate(360deg)}}}}.l5{{transform-origin:{}px {}px;animation:l5 12s linear infinite}}\
@keyframes l6c{{0%,100%{{transform:translateY(0) rotate(-6deg)}}50%{{transform:translateY(-3px) rotate(6deg)}}}}\
.l6c{{transform-box:fill-box;transform-origin:center;animation:l6c 2.2s ease-in-out infinite}}",
                    num(cx),
                    num(cy)
                ),
                format!(
                    "<g class=\"l5\" opacity=\".6\">{}</g>",
                    rays(cx, cy, vw / 2.0 + 4.0, "url(#lr)", 24)
                ),
                format!(
                    "<text class=\"l6c\" x=\"{}\" y=\"{}\" font-size=\"13\" text-anchor=\"middle\">👑</text>\
<circle class=\"l6\" r=\"5\" fill=\"#ff9a00\" filter=\"url(#lb)\" style=\"animation-delay:-2.6s\"/>{trail}",
                    num(cx),
                    num(room - 2.0)
                ),
            )
        }
    };

    let label = inner(level);
    let alt = format!(
        "{}: {}",
        label.label.as_deref().unwrap_or(""),
        label.message.as_deref().unwrap_or("")
    );
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" role=\"img\" aria-label=\"{alt}\">\
<title>{alt}</title><style>{css}@media (prefers-reduced-motion:reduce){{.l1,.l2,.l3,.l3m,.l4,.l5,.l6,.l6c{{animation:none}}}}</style>\
<linearGradient id=\"lg\"><stop offset=\"0\" stop-color=\"#ff4fa3\"/><stop offset=\".5\" stop-color=\"#8b7bff\"/><stop offset=\"1\" stop-color=\"#2ef2ff\"/></linearGradient>\
<radialGradient id=\"lr\"><stop offset=\"0\" stop-color=\"#ffe14d\"/><stop offset=\"1\" stop-color=\"#ff7a00\" stop-opacity=\"0\"/></radialGradient>\
<filter id=\"lb\" x=\"-200%\" y=\"-200%\" width=\"500%\" height=\"500%\"><feGaussianBlur stdDeviation=\"1.8\"/></filter>\
{behind}<svg x=\"{room}\" y=\"{room}\" width=\"{bw}\" height=\"{bh}\">{badge}</svg>{front}</svg>",
        num(vw * k),
        num(vh * k),
        num(vw),
        num(vh),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_climb() {
        assert_eq!(level_of(Some(0)), 0);
        assert_eq!(level_of(Some(1)), 1);
        assert_eq!(level_of(Some(11)), 2);
        assert_eq!(level_of(Some(12)), 3);
        assert_eq!(level_of(Some(74)), 5);
        assert_eq!(level_of(Some(75)), TOP);
        assert_eq!(level_of(None), TOP);
        assert!(LEVELS.windows(2).all(|w| w[0].min < w[1].min));
    }

    #[test]
    fn level_badges_are_worth_more_and_more() {
        let worth: Vec<_> = (1..=TOP).map(badge_points).collect();
        assert_eq!(
            worth,
            vec![Some(5), Some(7), Some(9), Some(11), Some(13), None]
        );
    }

    #[test]
    fn every_level_has_its_own_badge_and_effect() {
        let mut effects = Vec::new();
        for level in 1..=TOP {
            let svg = render_level(level, None).unwrap();
            assert!(
                svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
                "{level}"
            );
            assert!(svg.contains("prefers-reduced-motion"), "{level}");
            assert!(!svg.contains("<script"), "{level}");
            // its own effect class, which no badge link produces
            let own = format!("class=\"l{level}");
            assert!(svg.contains(&own), "level {level} has no effect of its own");
            effects.push(svg.matches("@keyframes").count());
        }
        // more extravagant as you climb
        assert!(effects.first() < effects.last(), "{effects:?}");
        assert!(render_level(0, None).is_none());
        assert!(render_level(7, None).is_none());
    }

    #[test]
    fn level_badges_hide_behind_tokens() {
        for level in 1..=TOP {
            let path = badge_path(level).unwrap();
            let token = path.strip_prefix("badgemaxxer/").unwrap();
            assert_eq!(level_by_token(token), Some(level));
            assert_eq!(token.len(), 16 + 4, "{path}");
        }
        // the plain numbers lead nowhere
        for guess in ["1", "6.svg", "0", "", "level6"] {
            assert_eq!(level_by_token(guess), None, "{guess}");
        }
        assert!(badge_path(0).is_none() && badge_path(TOP + 1).is_none());
    }

    #[test]
    fn level_badges_scale() {
        let w = |s: &str| attr(s, "width");
        let one = render_level(3, None).unwrap();
        assert_eq!(w(&render_level(3, Some(200)).unwrap()), w(&one) * 2.0);
    }
}
