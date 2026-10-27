//! Combinations of animations, in every style, must give a valid,
//! self-consistent SVG. There are far too many combinations to try them all,
//! so the suite checks every animation alone, every pair, all at once, and all
//! but one (x4 styles x a few texts).

use std::collections::HashSet;

use badgemaxxing_core::{
    render,
    render::{parse_anims, Anim},
    BadgeOpts, STYLES,
};

fn combos() -> Vec<Vec<Anim>> {
    let all = Anim::ALL.to_vec();
    let mut out = vec![vec![], all.clone()];
    for (i, a) in all.iter().enumerate() {
        out.push(vec![*a]);
        out.push(all.iter().filter(|b| *b != a).copied().collect());
        for b in &all[i + 1..] {
            out.push(vec![*a, *b]);
        }
    }
    out
}

fn opts(label: &str, message: &str, style: &str, animations: Vec<Anim>) -> BadgeOpts {
    BadgeOpts {
        label: Some(label.into()),
        message: Some(message.into()),
        color: Some("#ec4899".into()),
        style: Some(style.into()),
        emoji: Some("✨".into()),
        animations,
        ..Default::default()
    }
}

const TEXTS: [(&str, &str); 4] = [
    ("build", "passing"),
    ("", "no label"),
    ("<script>", "\"quoted\" & 'odd' >"),
    ("ünï", "日本語 ✓"),
];

/// Check one SVG thoroughly; returns the CSS for further checks.
fn check(svg: &str, anims: &[Anim], ctx: &str) -> String {
    let doc =
        roxmltree::Document::parse(svg).unwrap_or_else(|e| panic!("{ctx}: not XML: {e}\n{svg}"));
    let root = doc.root_element();
    assert_eq!(root.tag_name().name(), "svg", "{ctx}");

    // ids are unique, and every url(#id) points at one
    let mut ids = HashSet::new();
    for n in doc.descendants().filter(|n| n.is_element()) {
        if let Some(id) = n.attribute("id") {
            assert!(ids.insert(id.to_string()), "{ctx}: duplicate id {id}");
        }
    }
    for n in doc.descendants().filter(|n| n.is_element()) {
        for a in n.attributes() {
            if let Some(rest) = a.value().strip_prefix("url(#") {
                let id = rest.trim_end_matches(')');
                assert!(ids.contains(id), "{ctx}: url(#{id}) has no target");
            }
        }
    }

    // exactly one <script>-free <style> when animated, none when still
    assert_eq!(
        doc.descendants()
            .filter(|n| n.has_tag_name("script"))
            .count(),
        0,
        "{ctx}"
    );
    let styles: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("style"))
        .collect();
    if anims.is_empty() {
        assert!(styles.is_empty(), "{ctx}: still badge has a <style>");
        return String::new();
    }
    assert_eq!(styles.len(), 1, "{ctx}");
    let css = styles[0].text().unwrap_or_default().to_string();

    // every class on an element has a CSS rule and is frozen for reduced motion,
    // and every animation brings at least one class of its own
    let classes: HashSet<&str> = doc
        .descendants()
        .filter_map(|n| n.attribute("class"))
        .collect();
    assert!(
        classes.len() >= anims.len(),
        "{ctx}: fewer animated classes than animations, got {classes:?}"
    );
    assert!(
        css.matches("@keyframes").count() >= anims.len(),
        "{ctx}: fewer keyframes than animations"
    );
    let (_, reduced) = css
        .split_once("prefers-reduced-motion")
        .unwrap_or_else(|| panic!("{ctx}: no reduced-motion rule"));
    for c in &classes {
        assert!(css.contains(&format!(".{c}{{")), "{ctx}: no rule for {c}");
        assert!(
            reduced.contains(&format!(".{c}")),
            "{ctx}: {c} keeps moving with reduced motion"
        );
    }
    // CSS can't break out of the <style> element
    assert!(!css.contains('<') && !css.contains('&'), "{ctx}");
    css
}

#[test]
fn every_combination_in_every_style_is_valid() {
    let mut n = 0;
    for anims in combos() {
        for style in STYLES {
            for (label, message) in TEXTS {
                let svg = render(&opts(label, message, style, anims.clone()));
                check(
                    &svg,
                    &anims,
                    &format!("{style} {anims:?} {label:?}/{message:?}"),
                );
                n += 1;
            }
        }
    }
    let k = Anim::ALL.len();
    // empty + all + each alone + each left out + every pair
    assert_eq!(n, (2 + 2 * k + k * (k - 1) / 2) * 4 * 4);
}

#[test]
fn all_at_once() {
    let svg = render(&opts("all", "of them", "flat", Anim::ALL.to_vec()));
    let css = check(&svg, &Anim::ALL, "all");
    assert!(css.matches("@keyframes").count() >= Anim::ALL.len());
}

#[test]
fn order_and_duplicates_do_not_matter() {
    let a = render(&opts(
        "a",
        "b",
        "flat",
        vec![Anim::Blink, Anim::Shine, Anim::Blink],
    ));
    let b = render(&opts("a", "b", "flat", vec![Anim::Shine, Anim::Blink]));
    assert_eq!(a, b);
}

#[test]
fn still_badges_are_untouched_by_the_animation_code() {
    // empty list -> the original renderer (golden.json covers the exact bytes)
    let svg = render(&opts("a", "b", "flat", vec![]));
    assert!(!svg.contains("<style>") && !svg.contains("class="));
}

#[test]
fn animated_badges_get_their_own_ids() {
    // two badges inlined on one page must not share ids/keyframes
    let id = |s: &str| {
        s.split("clipPath id=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .to_string()
    };
    let still = render(&opts("a", "b", "flat", vec![]));
    let shine = render(&opts("a", "b", "flat", vec![Anim::Shine]));
    let blink = render(&opts("a", "b", "flat", vec![Anim::Blink]));
    let ids: HashSet<_> = [id(&still), id(&shine), id(&blink)].into_iter().collect();
    assert_eq!(ids.len(), 3);
}

fn dims(svg: &str) -> (f64, f64) {
    let doc = roxmltree::Document::parse(svg).unwrap();
    let get = |name| {
        doc.root_element()
            .attribute(name)
            .unwrap()
            .parse::<f64>()
            .unwrap()
    };
    (get("width"), get("height"))
}

#[test]
fn only_animations_that_need_room_change_the_size() {
    let (w, h) = dims(&render(&opts("a", "b", "flat", vec![])));
    for a in Anim::ALL {
        let expected = match a {
            // the dot goes before the message
            Anim::Blink => (w + 10.0, h),
            // a margin all round for the glow and the movement
            Anim::Glow | Anim::Float | Anim::Shake => (w + 12.0, h + 12.0),
            // flames above the badge
            Anim::Fire | Anim::PixelFire => (w, h + 16.0),
            Anim::Burning => (w, h + 8.0),
            Anim::SoulFire => (w + 12.0, h + 28.0),
            Anim::Engulf => (w + 20.0, h + 29.0),
            Anim::Haze => (w + 10.0, h + 12.0),
            Anim::FireLine => (w + 10.0, h + 10.0),
            // a slot at the start, and the flame tip pokes out a little
            Anim::Torch => (w + 14.0, h + 2.0),
            // slots before or after the message text
            Anim::Hello | Anim::Equalizer | Anim::Spinner => (w + 14.0, h),
            Anim::Radar => (w + 12.0, h),
            Anim::Caret => (w + 6.0, h),
            Anim::Dots => (w + 14.0, h + 2.0),
            // room to move or to draw past the edges
            Anim::Swing => (w + 20.0, h + 19.0),
            Anim::Jelly => (w + 16.0, h + 6.0),
            Anim::Rubber => (w + 24.0, h + 6.0),
            Anim::Tada => (w + 16.0, h + 14.0),
            Anim::Pop => (w + 20.0, h + 6.0),
            Anim::Lift => (w, h + 11.0),
            Anim::Ghost => (w, h + 5.0),
            Anim::Echo => (w + 14.0, h),
            Anim::Heartbeat => (w + 12.0, h + 4.0),
            Anim::Wave => (w, h + 4.0),
            Anim::Ripple => (w + 24.0, h + 20.0),
            Anim::Trace => (w + 8.0, h + 8.0),
            Anim::Ants | Anim::Rgb => (w + 6.0, h + 6.0),
            Anim::Electric => (w + 14.0, h + 14.0),
            Anim::Snow => (w, h + 14.0),
            Anim::Hearts => (w, h + 20.0),
            Anim::EmojiRain => (w, h + 18.0),
            Anim::Cat | Anim::Invader => (w, h + 11.0),
            Anim::Confetti => (w, h + 16.0),
            Anim::Disco => (w, h + 12.0),
            Anim::Shades => (w, h + 4.0),
            Anim::Orbit => (w + 12.0, h + 12.0),
            Anim::Aura => (w + 12.0, h + 17.0),
            // animated emoji take a slot at the start, and some move out of it
            Anim::Rocket => (w + 14.0, h + 3.0),
            Anim::Party => (w + 14.0, h + 6.0),
            Anim::Money => (w + 14.0, h + 4.0),
            Anim::Heart | Anim::Eyes | Anim::Skull | Anim::Twinkle | Anim::Zap => (w + 14.0, h),
            _ => (w, h),
        };
        assert_eq!(
            dims(&render(&opts("a", "b", "flat", vec![a]))),
            expected,
            "{a:?}"
        );
    }
}

#[test]
fn size_scales_the_badge_and_nothing_else() {
    for anims in [vec![], vec![Anim::Fire, Anim::Shine]] {
        let normal = render(&opts("a", "b", "pill", anims.clone()));
        let big = render(&BadgeOpts {
            size: Some(200),
            ..opts("a", "b", "pill", anims.clone())
        });
        let (w, h) = dims(&normal);
        assert_eq!(dims(&big), (w * 2.0, h * 2.0), "{anims:?}");
        // the drawing itself is the same, scaled through a viewBox
        assert!(big.contains(&format!("viewBox=\"0 0 {w} {h}\"")), "{big}");
        let body = |s: &str| s.split_once('>').unwrap().1.to_string();
        assert_eq!(body(&normal), body(&big));
    }
    // size=1 is the normal badge, byte for byte
    let one = BadgeOpts {
        size: Some(100),
        ..opts("a", "b", "flat", vec![])
    };
    assert_eq!(render(&one), render(&opts("a", "b", "flat", vec![])));
    // out-of-range sizes are clamped even when the opts are built by hand
    let huge = BadgeOpts {
        size: Some(60_000),
        ..opts("a", "b", "flat", vec![])
    };
    assert_eq!(dims(&render(&huge)).1, 20.0 * 4.0);
}

#[test]
fn speed_scales_every_duration() {
    let durations = |svg: &str| -> Vec<f64> {
        svg.split("animation:")
            .skip(1)
            .filter(|rule| !rule.starts_with("none"))
            .map(|rule| {
                let secs = rule.split_whitespace().nth(1).unwrap();
                secs.trim_end_matches('s').parse().unwrap()
            })
            .collect()
    };
    let normal = render(&opts("a", "b", "flat", Anim::ALL.to_vec()));
    let fast = render(&BadgeOpts {
        speed: Some(200),
        ..opts("a", "b", "flat", Anim::ALL.to_vec())
    });
    let (n, f) = (durations(&normal), durations(&fast));
    assert_eq!(n.len(), f.len());
    for (n, f) in n.iter().zip(&f) {
        assert!((n / 2.0 - f).abs() < 0.01, "{n} -> {f}");
    }
    // a different speed is a different badge, so it gets its own ids
    assert_ne!(normal.split("id=").nth(1), fast.split("id=").nth(1));
}

#[test]
fn rainbow_text_is_white() {
    let svg = render(&BadgeOpts {
        label_color: Some("#ffffff".into()),
        color: Some("#ffff00".into()),
        ..opts("a", "b", "flat", vec![Anim::Rainbow])
    });
    assert!(!svg.contains("fill=\"#1b1f24\""), "{svg}");
}

#[test]
fn fire_scales_with_the_badge() {
    let flames = |message: &str| {
        render(&opts("", message, "flat", vec![Anim::Fire]))
            .matches("<path class=\"f")
            .count()
    };
    assert!(flames("hi") >= 2);
    assert!(flames(&"wide ".repeat(15)) > 3 * flames("hi"));
}

#[test]
fn marquee_scrolls_the_whole_message_through() {
    let svg = render(&opts("", "hello world", "flat", vec![Anim::Marquee]));
    let kf = svg.split("@keyframes").nth(1).unwrap();
    let px = |key: &str| -> f64 {
        kf.split(key)
            .nth(1)
            .unwrap()
            .split("translateX(")
            .nth(1)
            .unwrap()
            .split("px")
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    // starts off to the right, ends off to the left
    assert!(px("from") > 0.0 && px("to") < 0.0, "{kf}");
}

#[test]
fn text_is_still_escaped_in_animated_badges() {
    let svg = render(&opts(
        "<script>alert(1)</script>",
        "</style><b>",
        "flat",
        Anim::ALL.to_vec(),
    ));
    assert!(!svg.contains("<script>") && !svg.contains("</style><b>"));
    roxmltree::Document::parse(&svg).unwrap();
}

#[test]
fn gradient_keeps_the_text_readable() {
    // the second color must keep the same text color (white stays on dark, dark on light)
    for color in [
        "#ec4899", "#dfb317", "#555555", "#ffffff", "#111111", "#44cc11", "#007ec6", "#9f9f9f",
    ] {
        let o = BadgeOpts {
            message: Some("x".into()),
            color: Some(color.into()),
            animations: vec![Anim::Gradient],
            ..Default::default()
        };
        let svg = render(&o);
        let kf = svg.split("@keyframes").nth(1).unwrap();
        let to = kf
            .split("to{fill:")
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        assert!(to.starts_with('#') && to.len() == 7, "{color} -> {to}");
        let text_fill = |c: &str| {
            let s = render(&BadgeOpts {
                message: Some("x".into()),
                color: Some(c.into()),
                ..Default::default()
            });
            s.split("fill=\"")
                .last()
                .unwrap()
                .split('"')
                .next()
                .unwrap()
                .to_string()
        };
        assert_eq!(
            text_fill(color),
            text_fill(to),
            "{color} -> {to} changes text color"
        );
        if !["#ffffff", "#111111"].contains(&color) {
            assert_ne!(to, color, "{color} has no visible gradient");
        }
    }
}

#[test]
fn typing_goes_one_whole_character_at_a_time() {
    let svg = render(&opts("", "hello", "flat", vec![Anim::Typing]));
    let kf = svg.split("@keyframes").nth(1).unwrap();
    let kf = kf.split(".t").next().unwrap();
    // one step per character (emoji + space + "hello" = 7), then fully shown
    let widths: Vec<f64> = kf
        .split("scaleX(")
        .skip(1)
        .map(|v| v.split(')').next().unwrap().parse().unwrap())
        .collect();
    assert_eq!(widths.len(), 7 + 1, "{kf}");
    // each step grows by one character's real width: narrow letters make small steps
    let steps: Vec<f64> = widths.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(steps.iter().all(|s| *s > 0.0), "{steps:?}");
    // "l" (4.2px) is narrower than "h" (6.5px)
    assert!(steps[4] < steps[2], "{steps:?}");
    assert_eq!(*widths.last().unwrap(), 1.0);
    // it holds each step (no sliding through a letter) and starts fully typed
    assert!(svg.contains("step-end -2.6s infinite"), "{svg}");
}

#[test]
fn parse_and_names() {
    for a in Anim::ALL {
        assert_eq!(Anim::from_name(a.name()), Some(a));
        assert_eq!(Anim::from_name(&a.name().to_uppercase()), Some(a));
        assert!(!a.describe().is_empty());
    }
    assert_eq!(
        parse_anims(" pulse , nope ,shine "),
        vec![Anim::Shine, Anim::Pulse]
    );
    assert_eq!(parse_anims(&"shine,".repeat(10_000)), vec![Anim::Shine]);
}

#[test]
fn several_animations_take_the_most_room_any_one_needs() {
    let (w, h) = dims(&render(&opts("a", "b", "flat", vec![])));
    let both = render(&opts(
        "a",
        "b",
        "flat",
        vec![Anim::Engulf, Anim::SoulFire, Anim::Torch],
    ));
    // sides from engulf (10), top from soulfire (26), bottom from engulf (5), slot from the torch
    assert_eq!(dims(&both), (w + 14.0 + 20.0, h + 26.0 + 5.0));
}

#[test]
fn torch_makes_a_slot_with_or_without_a_label() {
    for label in ["build", ""] {
        let still = render(&opts(label, "x", "flat", vec![]));
        let torch = render(&opts(label, "x", "flat", vec![Anim::Torch]));
        assert_eq!(dims(&torch).0, dims(&still).0 + 14.0, "{label:?}");
        assert_eq!(torch.matches("<path class=").count(), 3, "{label:?}");
    }
}

#[test]
fn burning_text_shows_the_message_through_fire() {
    let svg = render(&opts("a", "<hot> & ready", "flat", vec![Anim::Burning]));
    let doc = roxmltree::Document::parse(&svg).unwrap();
    // the letters are a clip path, filled by the moving fire gradient
    let clip_text = doc
        .descendants()
        .find(|n| {
            n.has_tag_name("clipPath") && n.attribute("id").is_some_and(|i| i.starts_with("bc"))
        })
        .and_then(|n| n.descendants().find(|t| t.has_tag_name("text")))
        .expect("text clip");
    assert_eq!(clip_text.text(), Some("<hot> & ready"));
    // charred background instead of the message color
    assert!(svg.contains("fill=\"#2a0c05\""));
    assert!(!svg.contains("fill=\"#ec4899\""));
}

#[test]
fn burnout_masks_the_whole_badge_and_freezes_visible() {
    let svg = render(&opts("a", "b", "pill", vec![Anim::Burnout, Anim::Fire]));
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let masked = doc
        .descendants()
        .find(|n| n.attribute("mask").is_some())
        .expect("masked group");
    // the badge and its flames are inside the mask, the glowing edge is not
    assert!(masked
        .descendants()
        .any(|n| n.attribute("clip-path").is_some()));
    assert!(masked.descendants().any(|n| n.has_tag_name("path")));
    assert!(!masked
        .descendants()
        .any(|n| n.attribute("class").is_some_and(|c| c.starts_with("bl"))));
    // reduced motion: the mask stops at its start, where it shows everything
    let reduced = svg.split("prefers-reduced-motion").nth(1).unwrap();
    assert!(reduced.contains(".bk"));
}

#[test]
fn haze_turns_its_filter_off_for_reduced_motion() {
    let svg = render(&opts("a", "b", "flat", vec![Anim::Haze]));
    // the wobble needs SMIL, which CSS can't pause, so the filter itself goes
    assert!(svg.contains("<animate attributeName=\"baseFrequency\""));
    assert!(svg.contains("{filter:none}"), "{svg}");
}

#[test]
fn scattered_fire_is_the_same_every_time() {
    for a in [Anim::Fire, Anim::Engulf, Anim::SoulFire, Anim::PixelFire] {
        let one = render(&opts("a", "b", "flat", vec![a]));
        assert_eq!(one, render(&opts("a", "b", "flat", vec![a])), "{a:?}");
    }
}

#[test]
fn slots_line_up_in_order() {
    // start slots, then the label; message slots, the text, then tail slots
    let svg = render(&opts(
        "a",
        "b",
        "flat",
        vec![
            Anim::Torch,
            Anim::Hello,
            Anim::Spinner,
            Anim::Radar,
            Anim::Caret,
            Anim::Dots,
        ],
    ));
    let still = render(&opts("a", "b", "flat", vec![]));
    assert_eq!(
        dims(&svg).0,
        dims(&still).0 + 14.0 + 14.0 + 14.0 + 12.0 + 6.0 + 14.0
    );
    roxmltree::Document::parse(&svg).unwrap();
}

#[test]
fn echo_draws_the_badge_four_times() {
    let svg = render(&opts("a", "b", "flat", vec![Anim::Echo, Anim::Fire]));
    assert_eq!(svg.matches("<use href=").count(), 4);
    // the badge itself is drawn once, in defs
    assert_eq!(svg.matches("<g id=\"eo").count(), 1);
    roxmltree::Document::parse(&svg).unwrap();
}

#[test]
fn looks_with_their_own_background_keep_text_readable() {
    for (a, bg) in [
        (Anim::Neon, "#1a0b22"),
        (Anim::Matrix, "#020d04"),
        (Anim::Night, "#101a4a"),
        (Anim::Aurora, "#061626"),
    ] {
        let svg = render(&BadgeOpts {
            color: Some("#ffffff".into()),
            ..opts("a", "b", "flat", vec![a])
        });
        assert!(svg.contains(&format!("fill=\"{bg}\"")), "{a:?}");
        // light text on the dark background, even though the badge color is white
        assert!(!svg.contains("fill=\"#1b1f24\">b<"), "{a:?}");
    }
}

#[test]
fn every_animation_has_a_name_a_description_and_a_group() {
    for a in Anim::ALL {
        assert!(Anim::GROUPS.contains(&a.group()), "{a:?}");
        assert!(!a.describe().is_empty());
        assert!(
            a.name().chars().all(|c| c.is_ascii_lowercase()),
            "{}",
            a.name()
        );
    }
    let names: HashSet<_> = Anim::ALL.iter().map(|a| a.name()).collect();
    assert_eq!(names.len(), Anim::ALL.len());
}

#[test]
fn compact_keeps_the_normal_size() {
    let (w, h) = dims(&render(&opts("a", "b", "flat", vec![])));
    for a in Anim::ALL {
        let svg = render(&BadgeOpts {
            compact: true,
            ..opts("a", "b", "flat", vec![a])
        });
        let (cw, ch) = dims(&svg);
        // only slots (a spinner, the torch, the blinking dot...) are part of the badge itself
        assert_eq!(ch, h, "{a:?}");
        let slot = match a {
            Anim::Blink => 10.0,
            Anim::Torch | Anim::Hello | Anim::Equalizer | Anim::Spinner | Anim::Dots => 14.0,
            Anim::Rocket
            | Anim::Heart
            | Anim::Party
            | Anim::Eyes
            | Anim::Skull
            | Anim::Twinkle
            | Anim::Zap
            | Anim::Money => 14.0,
            Anim::Radar => 12.0,
            Anim::Caret => 6.0,
            _ => 0.0,
        };
        assert_eq!(cw, w + slot, "{a:?}");
        // nothing shifts the badge: it starts at the image's corner
        let doc = roxmltree::Document::parse(&svg).unwrap();
        assert!(
            doc.root_element()
                .children()
                .all(|n| n.attribute("transform").is_none()),
            "{a:?}"
        );
    }
    // with a size, it's the normal badge's size scaled
    let big = render(&BadgeOpts {
        compact: true,
        size: Some(200),
        ..opts("a", "b", "flat", Anim::ALL.to_vec())
    });
    assert_eq!(dims(&big).1, h * 2.0);
}
