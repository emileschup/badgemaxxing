//! Unique badges: hand-drawn Maxxing badges with effects no badge link can stack.
//!
//! A star counter that rolls up to infinity, letters falling into a black hole, a badge
//! that shatters and puts itself back together, one that pops like a balloon...
//! Like the trophies, each is drawn by hand, so they can't take a style, a color or
//! more animations: they're in the gallery as they are, served at
//! `/unique/<slug>.svg`, and aren't versioned.

use crate::{
    render::{char_width, escape_xml, num},
    trophies::{backdrop, letters, split, svg, text, width, H, REDUCED},
};

/// One unique badge. `label` and `message` are what it says (for search and alt text).
pub struct Unique {
    pub slug: &'static str,
    pub label: &'static str,
    pub message: &'static str,
    /// The color it's listed with in the gallery.
    pub color: &'static str,
    draw: fn(Option<u16>) -> String,
}

pub const BADGES: [Unique; 18] = [
    Unique {
        slug: "farming",
        label: "stars",
        message: "farming",
        color: "#d4a017",
        draw: stars_farming,
    },
    Unique {
        slug: "blackhole",
        label: "README",
        message: "black hole",
        color: "#07020f",
        draw: black_hole,
    },
    Unique {
        slug: "melt",
        label: "brain",
        message: "melting",
        color: "#ff4f9a",
        draw: melting,
    },
    Unique {
        slug: "shatter",
        label: "prod",
        message: "shattered",
        color: "#cf222e",
        draw: shattered,
    },
    Unique {
        slug: "screensaver",
        label: "idle",
        message: "screensaver",
        color: "#000000",
        draw: screensaver,
    },
    Unique {
        slug: "grass",
        label: "touch",
        message: "grass",
        color: "#2da44e",
        draw: touch_grass,
    },
    Unique {
        slug: "gravity",
        label: "gravity",
        message: "off",
        color: "#1f6feb",
        draw: gravity_off,
    },
    Unique {
        slug: "balloon",
        label: "ego",
        message: "inflating",
        color: "#ff4d6d",
        draw: ego_inflating,
    },
    Unique {
        slug: "keyboard",
        label: "cat",
        message: "on keyboard",
        color: "#24292f",
        draw: cat_on_keyboard,
    },
    Unique {
        slug: "launch",
        label: "deploy",
        message: "launching",
        color: "#e36209",
        draw: launching,
    },
    Unique {
        slug: "coffee",
        label: "coffee",
        message: "loading",
        color: "#6f4e37",
        draw: coffee_loading,
    },
    Unique {
        slug: "darkmode",
        label: "README",
        message: "dark mode",
        color: "#0d1b3a",
        draw: dark_mode,
    },
    Unique {
        slug: "bug",
        label: "code",
        message: "bug-free",
        color: "#2da44e",
        draw: bug_free,
    },
    Unique {
        slug: "conflict",
        label: "merge",
        message: "conflict",
        color: "#cf222e",
        draw: merge_conflict,
    },
    Unique {
        slug: "stars",
        label: "star",
        message: "this repo",
        color: "#f0b429",
        draw: star_this_repo,
    },
    Unique {
        slug: "fork",
        label: "fork",
        message: "me",
        color: "#0969da",
        draw: fork_me,
    },
    Unique {
        slug: "stargazers",
        label: "stargazers",
        message: "constellation",
        color: "#0b1437",
        draw: stargazers,
    },
    Unique {
        slug: "prompt",
        label: "prompt",
        message: "handwritten",
        color: "#fdf6e3",
        draw: handwritten_prompt,
    },
];

pub fn find(slug: &str) -> Option<&'static Unique> {
    // "aura" was the first name of stars | farming; its links still work
    let slug = if slug == "aura" { "farming" } else { slug };
    BADGES.iter().find(|e| e.slug == slug)
}

/// Where a unique badge is served, relative to the site root.
pub fn path(slug: &str) -> String {
    format!("unique/{slug}.svg")
}

/// The SVG for `slug` (with or without `.svg`), if there's a unique badge by that name.
pub fn render(slug: &str, size: Option<u16>) -> Option<String> {
    find(slug.strip_suffix(".svg").unwrap_or(slug)).map(|e| (e.draw)(size))
}

/// The same scatter every time, so a badge never changes between requests.
fn scatter(seed: u32) -> impl FnMut(f64, f64) -> f64 {
    let mut s = seed;
    move |lo, hi| {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        lo + (hi - lo) * f64::from(s >> 8) / f64::from(1u32 << 24)
    }
}

const BLUR: &str = "<filter id=\"bl\" x=\"-50%\" y=\"-50%\" width=\"200%\" height=\"200%\"><feGaussianBlur stdDeviation=\"1.2\"/></filter>";

// ---------------------------------------------------------------- the badges

/// "stars | farming": the counter rolls +10, +100, +1K… up to +∞, the badge levitates
/// in a golden glow and little stars rise off it.
fn stars_farming(size: Option<u16>) -> String {
    const STEPS: [&str; 6] = ["+10", "+100", "+1K", "+10K", "+1M", "+∞"];
    let label = "stars";
    let lw = (width(label) + 12.0).round();
    let widest = STEPS.iter().map(|s| width(s)).fold(0.0, f64::max);
    let mw = (widest + 26.0).round();
    let w = lw + mw;
    // the number on the left of the message, the arrow on the right
    let cx = lw + (mw - 10.0) / 2.0;
    let n = STEPS.len();
    let mut roll = String::new();
    for i in 0..n {
        let from = 100.0 * i as f64 / n as f64;
        let to = 100.0 * (i + 1) as f64 / n as f64 - 3.5;
        roll.push_str(&format!(
            "{}%,{}%{{transform:translateY(-{}px)}}",
            num(from),
            num(to),
            i * 20
        ));
    }
    // the last one rolls on to a copy of the first, which is where it starts again
    roll.push_str(&format!("100%{{transform:translateY(-{}px)}}", n * 20));
    let mut css = format!(
        "@keyframes rl{{{roll}}}.rl{{animation:rl 7.2s cubic-bezier(.5,-.4,.4,1.4) infinite}}"
    );
    css.push_str(
        "@keyframes lv{0%,100%{transform:translateY(1px)}50%{transform:translateY(-1.5px)}}.lv{animation:lv 3s ease-in-out infinite}\
@keyframes ws{0%{transform:translateY(0) scale(1);opacity:0}20%{opacity:1}100%{transform:translateY(-22px) scale(.4);opacity:0}}\
.ws{transform-box:fill-box;transform-origin:center;animation:ws 2s ease-out infinite}\
@keyframes gp{0%,100%{opacity:.45}50%{opacity:.9}}.gp{animation:gp 2.4s ease-in-out infinite}\
@keyframes up{0%,100%{transform:translateY(1px)}50%{transform:translateY(-1.5px)}}.up{animation:up .6s ease-in-out infinite}",
    );
    css.push_str(REDUCED);
    let mut r = scatter(7);
    let mut wisps = String::new();
    for i in 0..((w / 6.0) as usize).clamp(8, 24) {
        let fill = ["#ffd33d", "#fff3b0", "#f0b429", "#ffe066"][i % 4];
        wisps.push_str(&format!(
            "<path class=\"ws\" d=\"{}\" fill=\"{fill}\" style=\"animation-delay:-{}s;animation-duration:{}s\"/>",
            star_path(r(2.0, w - 2.0), 8.0, r(1.6, 2.8)),
            num(r(0.0, 2.0)),
            num(r(1.5, 2.3))
        ));
    }
    let reel: String = (0..=n)
        .map(|i| {
            format!(
                "<g transform=\"translate(0 {})\">{}</g>",
                i * 20,
                text(cx, STEPS[i % n], "#ffffff")
            )
        })
        .collect();
    let body = format!(
        "<defs>{BLUR}<clipPath id=\"rc\"><rect x=\"{lw}\" width=\"{mw}\" height=\"{H}\"/></clipPath>\
<linearGradient id=\"am\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#f0b429\"/><stop offset=\"1\" stop-color=\"#b7791f\"/></linearGradient></defs>\
<g class=\"lv\"><rect class=\"gp\" x=\"-2\" y=\"-2\" width=\"{}\" height=\"24\" rx=\"5\" fill=\"#ffd33d\" filter=\"url(#bl)\"/>{wisps}\
{}{}<g clip-path=\"url(#rc)\"><g class=\"rl\">{reel}</g></g>\
<path class=\"up\" d=\"M{},12 l3,-5 l3,5 h-2 v2.5 h-2 v-2.5z\" fill=\"#fff3b0\"/></g>",
        w + 4.0,
        backdrop(lw, mw, "#2b2410", "url(#am)", ""),
        text(lw / 2.0, label, "#ffffff"),
        num(w - 12.0),
    );
    svg(
        "stars: farming",
        (-6.0, -16.0, w + 12.0, H + 19.0),
        size,
        &css,
        &body,
    )
}

/// "README | black hole": the letters of README are pulled into a black hole one by
/// one, it gulps, then spits them back out.
fn black_hole(size: Option<u16>) -> String {
    let label = "README";
    let lw = (width(label) + 12.0).round();
    let mw = 46.0;
    let w = lw + mw;
    let (hx, hy) = (lw + mw / 2.0, 10.0);
    let placed = letters(label, lw / 2.0);
    let n = placed.len();
    let mut css = String::new();
    let mut word = String::new();
    for (i, (c, x)) in placed.iter().enumerate() {
        // the letter nearest the hole goes first
        let start = 22.0 + (n - 1 - i) as f64 * 4.0;
        let gone = start + 16.0;
        let dx = hx - (x + char_width(*c) / 2.0);
        css.push_str(&format!(
            "@keyframes l{i}{{0%,{a}%{{transform:none;opacity:1}}{b}%{{transform:translate({dx}px,0) rotate(420deg) scale(0);opacity:0}}82%{{transform:none;opacity:0}}92%,100%{{transform:none;opacity:1}}}}\
.l{i}{{transform-box:fill-box;transform-origin:center;animation:l{i} 6s cubic-bezier(.6,0,.9,.6) infinite}}",
            a = num(start),
            b = num(gone),
            dx = num(dx),
        ));
        let s = escape_xml(&c.to_string());
        word.push_str(&format!(
            "<g class=\"l{i}\"><text x=\"{0}\" y=\"15\" fill=\"#010101\" fill-opacity=\".3\">{s}</text><text x=\"{0}\" y=\"14\" fill=\"#ffffff\">{s}</text></g>",
            num(*x)
        ));
    }
    css.push_str(
        "@keyframes dk{to{stroke-dashoffset:-18}}.dk{animation:dk 1s linear infinite}\
@keyframes gu{0%,40%,100%{transform:scale(1)}58%{transform:scale(1.3)}66%{transform:scale(.95)}74%{transform:scale(1)}}\
.gu{transform-box:fill-box;transform-origin:center;animation:gu 6s ease-in-out infinite}\
@keyframes sp{0%,80%{transform:scale(1);opacity:0}81%{opacity:.9}92%,100%{transform:scale(3.5);opacity:0}}\
.sp{transform-box:fill-box;transform-origin:center;animation:sp 6s ease-out infinite}\
@keyframes tw{0%,100%{opacity:.2}50%{opacity:1}}.tw{animation:tw 1.6s ease-in-out infinite}",
    );
    css.push_str(REDUCED);
    let mut r = scatter(11);
    let stars: String = (0..9)
        .map(|_| {
            format!(
                "<circle class=\"tw\" cx=\"{}\" cy=\"{}\" r=\".5\" fill=\"#fff\" style=\"animation-delay:-{}s\"/>",
                num(r(lw + 2.0, w - 2.0)),
                num(r(2.0, 18.0)),
                num(r(0.0, 1.6))
            )
        })
        .collect();
    let disk = |d: &str| {
        format!("<path class=\"dk\" d=\"{d}\" stroke=\"url(#ad)\" stroke-width=\"2.2\" fill=\"none\" stroke-dasharray=\"6 3\" stroke-linecap=\"round\"/>")
    };
    let (x0, x1) = (num(hx - 13.0), num(hx + 13.0));
    let body = format!(
        "<defs>{BLUR}<linearGradient id=\"ad\"><stop offset=\"0\" stop-color=\"#ff6a00\"/><stop offset=\".5\" stop-color=\"#ffe08a\"/><stop offset=\"1\" stop-color=\"#ff6a00\"/></linearGradient></defs>\
{}<g clip-path=\"url(#tc)\">{stars}</g>{word}\
<circle class=\"sp\" cx=\"{hx}\" cy=\"{hy}\" r=\"5\" fill=\"none\" stroke=\"#ffe08a\" stroke-width=\".8\"/>\
<g class=\"gu\">{}<circle cx=\"{hx}\" cy=\"{hy}\" r=\"6.4\" fill=\"#ffcf70\" opacity=\".55\" filter=\"url(#bl)\"/>\
<circle cx=\"{hx}\" cy=\"{hy}\" r=\"5.2\" fill=\"#000\"/>{}</g>",
        backdrop(lw, mw, "#2d2d3a", "#07020f", ""),
        disk(&format!("M{x0},{hy} A13,3.6 0 0 1 {x1},{hy}")),
        disk(&format!("M{x1},{hy} A13,3.6 0 0 1 {x0},{hy}")),
    );
    svg("README: black hole", (0.0, 0.0, w, H), size, &css, &body)
}

/// "brain | melting": the letters sag and stretch, drips run off the bottom and fall.
fn melting(size: Option<u16>) -> String {
    let (label, message, color) = ("brain", "melting", "#ff4f9a");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let mut r = scatter(5);
    let mut css = String::new();
    let mut word = String::new();
    for (i, (c, x)) in letters(message, lw + mw / 2.0).iter().enumerate() {
        let sag = num(r(1.5, 3.5));
        css.push_str(&format!(
            "@keyframes s{i}{{0%,{a}%{{transform:none;opacity:1}}70%,85%{{transform:translateY({sag}px) scaleY(1.35);opacity:1}}92%{{transform:translateY({sag}px) scaleY(1.35);opacity:0}}93%{{transform:none;opacity:0}}100%{{transform:none;opacity:1}}}}\
.s{i}{{transform-box:fill-box;transform-origin:50% 0;animation:s{i} 6s ease-in infinite}}",
            a = num(15.0 + i as f64 * 3.0),
        ));
        let s = escape_xml(&c.to_string());
        word.push_str(&format!(
            "<g class=\"s{i}\"><text x=\"{0}\" y=\"15\" fill=\"#010101\" fill-opacity=\".3\">{s}</text><text x=\"{0}\" y=\"14\" fill=\"#ffffff\">{s}</text></g>",
            num(*x)
        ));
    }
    css.push_str(
        "@keyframes dr{0%,25%{transform:scaleY(0)}75%,88%{transform:scaleY(1)}96%,100%{transform:scaleY(0)}}\
.dr{transform-box:fill-box;transform-origin:50% 0;animation:dr 6s ease-in infinite}\
@keyframes dp{0%,72%{transform:translateY(0);opacity:0}74%{opacity:1}92%{transform:translateY(13px);opacity:0}100%{opacity:0}}\
.dp{animation:dp 6s ease-in infinite}",
    );
    css.push_str(REDUCED);
    let mut drips = String::new();
    let count = ((mw / 7.0) as usize).max(4);
    for i in 0..count {
        let x = lw + 3.0 + (mw - 9.0) * i as f64 / (count - 1) as f64 + r(-1.0, 1.0);
        let dw = r(2.6, 4.0);
        let len = r(4.0, 10.0);
        let lag = num(r(0.0, 0.5));
        drips.push_str(&format!(
            "<path class=\"dr\" d=\"M{},{} h{} v{} a{h},{h} 0 0 1 -{},0 z\" fill=\"{color}\" style=\"animation-delay:-{lag}s\"/>\
<circle class=\"dp\" cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{color}\" style=\"animation-delay:-{lag}s\"/>",
            num(x),
            H - 1.0,
            num(dw),
            num(len),
            num(dw),
            num(x + dw / 2.0),
            num(H - 1.0 + len + dw / 2.0),
            num(dw / 2.2),
            h = num(dw / 2.0),
        ));
    }
    let body = format!(
        "{drips}{}{}{word}",
        backdrop(lw, mw, "#555555", color, ""),
        text(lw / 2.0, label, "#ffffff"),
    );
    svg("brain: melting", (0.0, 0.0, w, H + 14.0), size, &css, &body)
}

/// "prod | shattered": cracks run through the badge, it breaks into shards that fall
/// away, then they fly back and it's whole again.
fn shattered(size: Option<u16>) -> String {
    let (label, message) = ("prod", "shattered");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let mut r = scatter(3);
    let n = 6;
    // where each cut meets the top, the middle and the bottom edge
    let cuts: Vec<(f64, f64, f64)> = (0..=n)
        .map(|k| {
            let x = w * k as f64 / n as f64;
            if k == 0 || k == n {
                (x, x, x)
            } else {
                (x + r(-4.0, 4.0), x + r(-5.0, 5.0), x + r(-6.0, 6.0))
            }
        })
        .collect();
    let mut css = String::new();
    let mut clips = String::new();
    let mut shards = String::new();
    let mut cracks = String::new();
    for k in 0..n {
        let (a, b) = (cuts[k], cuts[k + 1]);
        clips.push_str(&format!(
            "<clipPath id=\"s{k}\"><polygon points=\"{},0 {},0 {},10 {},{H} {},{H} {},10\"/></clipPath>",
            num(a.0),
            num(b.0),
            num(b.1),
            num(b.2),
            num(a.2),
            num(a.1)
        ));
        let cx = (a.1 + b.1) / 2.0;
        let dx = (cx - w / 2.0) * 0.25 + r(-4.0, 4.0);
        let turn = r(-50.0, 50.0);
        css.push_str(&format!(
            "@keyframes f{k}{{0%,38%{{transform:none;opacity:1}}42%{{transform:translate({}px,0);opacity:1}}74%{{transform:translate({}px,26px) rotate({}deg);opacity:0}}82%{{transform:translateY(-8px);opacity:0}}94%,100%{{transform:none;opacity:1}}}}\
.f{k}{{transform-origin:{}px 10px;animation:f{k} 5s cubic-bezier(.5,0,.8,.6) infinite}}",
            num(dx * 0.08),
            num(dx),
            num(turn),
            num(cx),
        ));
        shards.push_str(&format!(
            "<g class=\"f{k}\"><g clip-path=\"url(#s{k})\"><use href=\"#sb\"/></g></g>"
        ));
        if k > 0 {
            cracks.push_str(&format!(
                "M{},0 L{},10 L{},{H} ",
                num(a.0),
                num(a.1),
                num(a.2)
            ));
        }
    }
    css.push_str(
        "@keyframes ck{0%,33%,42%,100%{opacity:0}36%,40%{opacity:1}}.ck{animation:ck 5s linear infinite}",
    );
    css.push_str(REDUCED);
    let body = format!(
        "<defs><g id=\"sb\">{}{}{}</g>{clips}</defs>{shards}\
<path class=\"ck\" d=\"{cracks}\" stroke=\"#fff\" stroke-width=\".7\" fill=\"none\" stroke-linejoin=\"bevel\"/>",
        backdrop(lw, mw, "#555555", "#cf222e", ""),
        text(lw / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#ffffff"),
    );
    svg(
        "prod: shattered",
        (0.0, 0.0, w, H + 18.0),
        size,
        &css,
        &body,
    )
}

/// "idle | screensaver": a little logo bounces around the message like an old DVD
/// player, changing color whenever it hits a side, while the label snores.
fn screensaver(size: Option<u16>) -> String {
    let label = "idle";
    let lw = (width(label) + 22.0).round();
    let mw = 66.0;
    let w = lw + mw;
    let (lx, ly) = (26.0, 9.0);
    let (sx, sy) = (mw - lx - 4.0, H - ly - 3.0);
    const COLORS: [&str; 6] = [
        "#ff4d6d", "#ffd23f", "#3bceac", "#4d96ff", "#b15cff", "#ff8c42",
    ];
    let mut colors = String::new();
    for (i, c) in COLORS.iter().enumerate() {
        colors.push_str(&format!(
            "{}%{{fill:{c}}}",
            num(100.0 * i as f64 / COLORS.len() as f64)
        ));
    }
    // a side is hit every 2.3s, which is when the color steps on
    let mut css = format!(
        "@keyframes bx{{to{{transform:translateX({}px)}}}}.bx{{animation:bx 2.3s linear infinite alternate}}\
@keyframes by{{to{{transform:translateY({}px)}}}}.by{{animation:by .9s linear infinite alternate}}\
@keyframes bc{{{colors}}}.bc{{animation:bc {}s step-end infinite}}",
        num(sx),
        num(sy),
        num(2.3 * COLORS.len() as f64),
    );
    css.push_str(
        "@keyframes zz{0%{transform:translate(0,0) scale(.6);opacity:0}20%{opacity:1}100%{transform:translate(5px,-9px) scale(1.1);opacity:0}}\
.zz{transform-box:fill-box;transform-origin:center;animation:zz 2.4s ease-out infinite}",
    );
    css.push_str(REDUCED);
    let zs: String = (0..3)
        .map(|i| {
            format!(
                "<text class=\"zz\" x=\"{}\" y=\"6\" font-size=\"6\" fill=\"#9aa4b2\" style=\"animation-delay:-{}s\">z</text>",
                num(lw - 9.0),
                num(0.8 * i as f64)
            )
        })
        .collect();
    let body = format!(
        "{}{}{zs}<g transform=\"translate({} 1.5)\"><g class=\"bx\"><g class=\"by\"><g class=\"bc\">\
<ellipse cx=\"13\" cy=\"4.6\" rx=\"12.6\" ry=\"4.4\"/>\
<text x=\"13\" y=\"6.6\" font-size=\"5\" font-weight=\"bold\" textLength=\"19\" lengthAdjust=\"spacingAndGlyphs\" fill=\"#000\" text-anchor=\"middle\">README</text></g></g></g></g>",
        backdrop(lw, mw, "#2b2f36", "#000000", ""),
        text((lw - 8.0) / 2.0, label, "#ffffff"),
        num(lw + 2.0),
    );
    svg(
        "idle: screensaver",
        (0.0, -6.0, w, H + 6.0),
        size,
        &css,
        &body,
    )
}

/// "touch | grass": grass grows up over the badge, swaying, until a tractor drives
/// through and mows it; then it grows back.
fn touch_grass(size: Option<u16>) -> String {
    let (label, message) = ("touch", "grass");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let cycle = 8.0;
    let css = format!(
        "@keyframes gr{{0%{{transform:scaleY(.2)}}99.9%{{transform:scaleY(1)}}100%{{transform:scaleY(.2)}}}}\
.gr{{transform-box:fill-box;transform-origin:50% 100%;animation:gr {cycle}s linear infinite}}\
@keyframes sw{{0%,100%{{transform:rotate(-6deg)}}50%{{transform:rotate(6deg)}}}}\
.sw{{transform-box:fill-box;transform-origin:50% 100%;animation:sw 1.8s ease-in-out infinite}}\
@keyframes mw{{0%,29.9%{{transform:translateX({}px);opacity:0}}30%{{transform:translateX({}px);opacity:1}}45%{{transform:translateX(-12px);opacity:1}}45.1%,100%{{transform:translateX(-12px);opacity:0}}}}\
.mw{{animation:mw {cycle}s linear infinite}}{REDUCED}",
        num(w + 2.0),
        num(w + 2.0),
    );
    let mut r = scatter(13);
    let mut blades = String::new();
    let count = ((w / 2.2) as usize).max(10);
    for i in 0..count {
        let x = w * (i as f64 + 0.5) / count as f64 + r(-0.6, 0.6);
        // the tractor drives right to left, between 30% and 45% of the loop
        let cut = cycle * (0.30 + 0.15 * (1.0 - x / w));
        let lag = cycle - cut;
        let tall = r(5.0, 12.0);
        let lean = r(-2.0, 2.0);
        let green = ["#2da44e", "#3fb950", "#1a7f37", "#56d364"][i % 4];
        let flower = if i % 9 == 4 {
            format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"1.3\" fill=\"#ffd23f\" stroke=\"#fff\" stroke-width=\".7\"/>",
                num(x + lean),
                num(H + 1.0 - tall)
            )
        } else {
            String::new()
        };
        blades.push_str(&format!(
            "<g class=\"gr\" style=\"animation-delay:-{}s\"><g class=\"sw\" style=\"animation-delay:-{}s\">\
<path d=\"M{},{} Q{},{} {},{} Q{},{} {},{} Z\" fill=\"{green}\"/>{flower}</g></g>",
            num(lag),
            num(r(0.0, 1.8)),
            num(x - 0.9),
            H + 1.0,
            num(x - 0.9 + lean * 0.4),
            num(H + 1.0 - tall * 0.6),
            num(x + lean),
            num(H + 1.0 - tall),
            num(x + 0.9 + lean * 0.3),
            num(H + 1.0 - tall * 0.5),
            num(x + 0.9),
            H + 1.0,
        ));
    }
    let body = format!(
        "{}{}{}{blades}<g class=\"mw\"><text x=\"0\" y=\"{}\" font-size=\"9\">🚜</text></g>",
        backdrop(lw, mw, "#555555", "#2da44e", ""),
        text(lw / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#ffffff"),
        H + 1.0,
    );
    svg("touch: grass", (0.0, 0.0, w, H + 2.0), size, &css, &body)
}

/// "gravity | off": every letter floats out of the badge in zero-g, tumbling, then
/// falls back into place with a little bounce.
fn gravity_off(size: Option<u16>) -> String {
    let (label, message) = ("gravity", "off");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let mut r = scatter(17);
    let mut css = String::new();
    let mut word = String::new();
    let all = letters(label, lw / 2.0)
        .into_iter()
        .chain(letters(message, lw + mw / 2.0));
    for (i, (c, x)) in all.enumerate() {
        let (dx, dy, turn) = (r(-4.0, 4.0), r(7.0, 16.0), r(-120.0, 120.0));
        let lift = num(12.0 + r(0.0, 8.0));
        css.push_str(&format!(
            "@keyframes g{i}{{0%,{lift}%{{transform:none}}55%{{transform:translate({}px,-{}px) rotate({}deg)}}72%{{transform:translate({}px,-{}px) rotate({}deg)}}86%{{transform:translateY(0) rotate(0);animation-timing-function:ease-out}}90%{{transform:translateY(-1.5px)}}94%,100%{{transform:none}}}}\
.g{i}{{transform-box:fill-box;transform-origin:center;animation:g{i} 7s cubic-bezier(.3,.6,.4,1) infinite}}",
            num(dx),
            num(dy),
            num(turn),
            num(dx * 1.3),
            num(dy + 2.0),
            num(turn * 1.2),
        ));
        let s = escape_xml(&c.to_string());
        word.push_str(&format!(
            "<g class=\"g{i}\"><text x=\"{0}\" y=\"15\" fill=\"#010101\" fill-opacity=\".3\">{s}</text><text x=\"{0}\" y=\"14\" fill=\"#ffffff\">{s}</text></g>",
            num(x)
        ));
    }
    css.push_str(REDUCED);
    let body = format!("{}{word}", backdrop(lw, mw, "#3a3f4b", "#1f6feb", ""));
    svg("gravity: off", (0.0, -18.0, w, H + 18.0), size, &css, &body)
}

/// "ego | inflating": the badge blows up like a balloon on a string, wobbles, pops
/// into pieces, then comes back.
fn ego_inflating(size: Option<u16>) -> String {
    let (label, message) = ("ego", "inflating");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let (cx, cy) = (w / 2.0, H / 2.0);
    let mut css = String::from(
        "@keyframes bl{0%{transform:scale(1)}60%{transform:scale(1.32,1.45)}63%{transform:scale(1.28,1.5) rotate(-2deg)}66%{transform:scale(1.36,1.4) rotate(2deg)}69%{transform:scale(1.3,1.48) rotate(-1deg)}71%{transform:scale(1.34,1.46);opacity:1}72%,86%{transform:scale(1.6);opacity:0}87%{transform:scale(.2);opacity:0}95%{transform:scale(1.06);opacity:1}100%{transform:scale(1)}}\
.bl{transform-box:fill-box;transform-origin:center;animation:bl 6s ease-in infinite}\
@keyframes st{0%,100%{transform:rotate(-8deg)}50%{transform:rotate(8deg)}}\
.st{transform-box:fill-box;transform-origin:50% 0;animation:st 1.4s ease-in-out infinite}\
@keyframes sh{0%,71%{transform:none;opacity:0}72%{opacity:1}84%{transform:translate(var(--x),var(--y)) rotate(var(--r));opacity:0}100%{opacity:0}}\
.sh{transform-box:fill-box;transform-origin:center;animation:sh 6s ease-out infinite}\
@keyframes pw{0%,71%,82%,100%{opacity:0;transform:scale(.5)}73%{opacity:1;transform:scale(1.2)}78%{opacity:1;transform:scale(1)}}\
.pw{transform-box:fill-box;transform-origin:center;animation:pw 6s ease-out infinite}",
    );
    css.push_str(REDUCED);
    let mut r = scatter(23);
    let shards: String = (0..14)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / 14.0 + r(-0.2, 0.2);
            let reach = r(18.0, 30.0);
            let fill = if i % 2 == 0 { "#ff4d6d" } else { "#555555" };
            format!(
                "<rect class=\"sh\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{fill}\" style=\"--x:{}px;--y:{}px;--r:{}deg\"/>",
                num(cx + r(-w / 4.0, w / 4.0)),
                num(cy + r(-4.0, 4.0)),
                num(r(2.0, 4.0)),
                num(r(1.5, 3.0)),
                num(a.cos() * reach * 1.6),
                num(a.sin() * reach * 0.6),
                num(r(-200.0, 200.0))
            )
        })
        .collect();
    let body = format!(
        "<g class=\"st\"><path d=\"M{cx},{} q-2,4 0,7 q2,4 -1,8\" stroke=\"#8b949e\" stroke-width=\".8\" fill=\"none\"/></g>\
<g class=\"bl\">{}{}{}<path d=\"M{},{} l1.6,2.4 h-3.2z\" fill=\"#ff4d6d\"/></g>{shards}\
<text class=\"pw\" x=\"{cx}\" y=\"{}\" font-size=\"12\" font-weight=\"bold\" fill=\"#ffd23f\" stroke=\"#a40e26\" stroke-width=\".6\" text-anchor=\"middle\">POP!</text>",
        H + 1.0,
        backdrop(lw, mw, "#555555", "#ff4d6d", ""),
        text(lw / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#ffffff"),
        num(cx),
        H - 0.5,
        num(cy + 4.5),
    );
    let pad = (w * 0.22).ceil();
    svg(
        "ego: inflating",
        (-pad, -10.0, w + 2.0 * pad, H + 28.0),
        size,
        &css,
        &body,
    )
}

/// "cat | on keyboard": a paw walks across the message typing gibberish, then it's
/// all selected and deleted, and the cat starts again.
fn cat_on_keyboard(size: Option<u16>) -> String {
    let label = "cat";
    let junk = "asdfjkl;;;;hhhhh";
    let lw = (width(label) + 24.0).round();
    let mw = (width(junk) + 14.0).round();
    let w = lw + mw;
    let placed = letters(junk, lw + mw / 2.0);
    let n = placed.len() as f64;
    let at = |i: f64| 8.0 + 60.0 * i / n;
    let mut css = String::new();
    let mut typed = String::new();
    let mut walk = String::from("0%{transform:translateX(0);opacity:0}");
    for (i, (c, x)) in placed.iter().enumerate() {
        let t = at(i as f64);
        css.push_str(&format!(
            "@keyframes k{i}{{0%,{a}%{{opacity:0}}{b}%,82%{{opacity:1}}82.01%,100%{{opacity:0}}}}.k{i}{{animation:k{i} 7s step-end infinite}}",
            a = num(t),
            b = num(t + 0.01),
        ));
        typed.push_str(&format!(
            "<text class=\"k{i}\" x=\"{}\" y=\"14\" fill=\"#ffffff\">{}</text>",
            num(*x),
            escape_xml(&c.to_string())
        ));
        // the paw steps onto each key as it's typed, a little above it
        walk.push_str(&format!(
            "{}%{{transform:translate({}px,{}px);opacity:1}}",
            num(t),
            num(x - lw),
            if i % 2 == 0 { -1.0 } else { 1.0 }
        ));
    }
    walk.push_str(&format!(
        "{}%,100%{{transform:translateX({}px);opacity:0}}",
        num(at(n) + 2.0),
        num(mw)
    ));
    css.push_str(&format!(
        "@keyframes pw{{{walk}}}.pw{{animation:pw 7s step-end infinite}}\
@keyframes sel{{0%,74%{{opacity:0}}74.01%,82%{{opacity:.55}}82.01%,100%{{opacity:0}}}}.sel{{animation:sel 7s step-end infinite}}\
@keyframes cu{{0%,49%{{opacity:1}}50%,100%{{opacity:0}}}}.cu{{animation:cu .8s step-end infinite}}{REDUCED}"
    ));
    let body = format!(
        "{}{}<text x=\"{}\" y=\"14.5\" font-size=\"10\">🐈</text>\
<rect class=\"sel\" x=\"{}\" y=\"4\" width=\"{}\" height=\"12\" fill=\"#2f81f7\"/>{typed}\
<rect class=\"cu\" x=\"{}\" y=\"5\" width=\"1\" height=\"10\" fill=\"#ffffff\"/>\
<g class=\"pw\"><text x=\"{lw}\" y=\"9\" font-size=\"7\">🐾</text></g>",
        backdrop(lw, mw, "#555555", "#24292f", ""),
        text((lw - 12.0) / 2.0, label, "#ffffff"),
        num(lw - 14.0),
        num(lw + 6.0),
        num(mw - 12.0),
        num(lw + 5.0),
    );
    svg(
        "cat: on keyboard",
        (0.0, -4.0, w, H + 4.0),
        size,
        &css,
        &body,
    )
}

/// "deploy | launching": a countdown, the badge shakes and ignites, blasts off out of
/// the picture, then floats back down under a parachute.
fn launching(size: Option<u16>) -> String {
    let (label, message) = ("deploy", "launching");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let cx = w / 2.0;
    let mut css = String::from(
        "@keyframes rk{0%,38%{transform:translateY(0);animation-timing-function:cubic-bezier(.5,0,.9,.4)}\
55%,70%{transform:translateY(-80px);animation-timing-function:step-end}70.01%{transform:translateY(-46px);animation-timing-function:ease-out}\
90%,100%{transform:translateY(0)}}.rk{animation:rk 8s infinite}\
@keyframes sk{0%,28%,40%,100%{transform:none}29%,33%,37%{transform:translate(-.8px,.4px)}31%,35%,39%{transform:translate(.8px,-.4px)}}.sk{animation:sk 8s linear infinite}\
@keyframes fl{0%,29%{transform:scaleY(0);opacity:0}34%{transform:scaleY(.6);opacity:1}40%,55%{transform:scaleY(1.2);opacity:1}57%,100%{transform:scaleY(0);opacity:0}}\
.fl{transform-box:fill-box;transform-origin:50% 0;animation:fl 8s ease-out infinite}\
@keyframes fk{0%,100%{transform:scaleX(1)}50%{transform:scaleX(.7)}}.fk{transform-box:fill-box;transform-origin:50% 0;animation:fk .15s linear infinite}\
@keyframes pc{0%,70%{opacity:0;transform:scale(.3)}73%,88%{opacity:1;transform:scale(1)}92%,100%{opacity:0;transform:scale(.6)}}\
.pc{transform-box:fill-box;transform-origin:50% 100%;animation:pc 8s ease-out infinite}\
@keyframes sw{0%,72%,90%,100%{transform:rotate(0)}76%{transform:rotate(4deg)}81%{transform:rotate(-4deg)}86%{transform:rotate(2deg)}}\
.sw{transform-box:fill-box;transform-origin:50% 0;animation:sw 8s ease-in-out infinite}\
@keyframes sm{0%,34%{transform:scale(.2);opacity:0}40%{opacity:.9}60%,100%{transform:scale(1.6) translateX(var(--dx));opacity:0}}\
.sm{transform-box:fill-box;transform-origin:center;animation:sm 8s ease-out infinite}",
    );
    for (i, t) in [2.0, 11.0, 20.0].iter().enumerate() {
        css.push_str(&format!(
            "@keyframes c{i}{{0%,{a}%{{opacity:0;transform:scale(1.8)}}{b}%{{opacity:1;transform:scale(1)}}{c}%,100%{{opacity:0;transform:scale(.8)}}}}\
.c{i}{{transform-box:fill-box;transform-origin:center;animation:c{i} 8s ease-out infinite}}",
            a = num(*t),
            b = num(t + 2.0),
            c = num(t + 8.0),
        ));
    }
    css.push_str(REDUCED);
    let digits: String = ["3", "2", "1"]
        .iter()
        .enumerate()
        .map(|(i, d)| {
            format!(
                "<text class=\"c{i}\" x=\"{}\" y=\"-6\" font-size=\"12\" font-weight=\"bold\" fill=\"#ffd23f\" stroke=\"#9a3412\" stroke-width=\".5\" text-anchor=\"middle\" opacity=\"0\">{d}</text>",
                num(cx)
            )
        })
        .collect();
    let flames: String = [0.2, 0.5, 0.8]
        .iter()
        .map(|f| {
            let x = w * f;
            format!(
                "<g class=\"fl\"><path class=\"fk\" d=\"M{},{H} q2.5,6 0,10 q-2.5,-4 0,-10z M{},{H} q1.2,3 0,5 q-1.2,-2 0,-5z\" fill=\"#ff6a00\" stroke=\"#ffd23f\" stroke-width=\".6\"/></g>",
                num(x),
                num(x)
            )
        })
        .collect();
    let smoke: String = [-1.0, 1.0, -0.5, 0.5]
        .iter()
        .map(|side| {
            format!(
                "<circle class=\"sm\" cx=\"{}\" cy=\"{}\" r=\"3.5\" fill=\"#c9d1d9\" style=\"--dx:{}px\"/>",
                num(cx + side * w * 0.25),
                H + 6.0,
                num(side * 8.0)
            )
        })
        .collect();
    let body = format!(
        "{digits}{smoke}<g class=\"rk\"><g class=\"sw\"><g class=\"sk\">{flames}{}{}{}</g>\
<g class=\"pc\"><path d=\"M{},-4 L{},-20 M{},-4 L{},-20\" stroke=\"#8b949e\" stroke-width=\".5\"/>\
<path d=\"M{},-19 Q{},-34 {},-19 Q{},-22 {},-19 Q{},-22 {},-19z\" fill=\"#ff4d6d\" stroke=\"#fff\" stroke-width=\".6\"/></g></g></g>",
        backdrop(lw, mw, "#555555", "#e36209", ""),
        text(lw / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#ffffff"),
        num(cx - 8.0),
        num(cx - 12.0),
        num(cx + 8.0),
        num(cx + 12.0),
        num(cx - 13.0),
        num(cx),
        num(cx + 13.0),
        num(cx + 4.0),
        num(cx),
        num(cx - 4.0),
        num(cx - 13.0),
    );
    svg(
        "deploy: launching",
        (-4.0, -36.0, w + 8.0, H + 48.0),
        size,
        &css,
        &body,
    )
}

/// "coffee | loading": the message fills up with coffee, wavy surface and all, says
/// "ready" with steam rising off it, then gets sipped empty.
fn coffee_loading(size: Option<u16>) -> String {
    let label = "coffee";
    let lw = (width(label) + 12.0).round();
    let mw = (width("loading").max(width("ready ☕")) + 14.0).round();
    let w = lw + mw;
    let mc = lw + mw / 2.0;
    // a wave twice as wide as the message, slid along by one wavelength
    let wl = 8.0;
    let mut wave = format!("M{},3", num(lw - wl * 2.0));
    let mut x = lw - wl * 2.0;
    while x < w + wl {
        wave.push_str(&format!(
            " q{},-2 {},0 q{},2 {},0",
            wl / 4.0,
            wl / 2.0,
            wl / 4.0,
            wl / 2.0
        ));
        x += wl;
    }
    wave.push_str(&format!(" V30 H{} Z", num(lw - wl * 2.0)));
    let css = format!(
        "@keyframes lq{{0%{{transform:translateY(19px)}}70%,90%{{transform:translateY(-2px)}}97%,100%{{transform:translateY(19px)}}}}.lq{{animation:lq 8s ease-in-out infinite}}\
@keyframes wv{{to{{transform:translateX({wl}px)}}}}.wv{{animation:wv .9s linear infinite}}\
@keyframes ld{{0%,68%{{opacity:1}}70%,92%{{opacity:0}}94%,100%{{opacity:1}}}}.ld{{animation:ld 8s step-end infinite}}\
@keyframes rd{{0%,68%{{opacity:0}}70%,92%{{opacity:1}}94%,100%{{opacity:0}}}}.rd{{animation:rd 8s step-end infinite}}\
@keyframes st{{0%,70%{{opacity:0}}74%,90%{{opacity:1}}93%,100%{{opacity:0}}}}.st{{animation:st 8s ease-in-out infinite}}\
@keyframes up{{0%{{transform:translateY(2px) scaleX(1);opacity:0}}30%{{opacity:.8}}100%{{transform:translateY(-8px) scaleX(1.6);opacity:0}}}}\
.up{{transform-box:fill-box;transform-origin:50% 100%;animation:up 1.6s ease-out infinite}}{REDUCED}"
    );
    let steam: String = [-8.0, 0.0, 8.0]
        .iter()
        .enumerate()
        .map(|(i, dx)| {
            format!(
                "<path class=\"up\" d=\"M{},-1 q-2,-3 0,-5 q2,-2 0,-5\" stroke=\"#c9d1d9\" stroke-width=\"1.1\" fill=\"none\" stroke-linecap=\"round\" style=\"animation-delay:-{}s\"/>",
                num(mc + dx),
                num(0.5 * i as f64)
            )
        })
        .collect();
    let body = format!(
        "<defs><clipPath id=\"cm\"><rect x=\"{lw}\" width=\"{mw}\" height=\"{H}\"/></clipPath></defs>\
<g class=\"st\">{steam}</g>{}\
<g clip-path=\"url(#tc)\"><g clip-path=\"url(#cm)\"><g class=\"lq\"><g class=\"wv\"><path d=\"{wave}\" fill=\"#6f4e37\"/>\
<path d=\"{wave}\" fill=\"#d9a066\" transform=\"translate(0 -1.2)\" opacity=\".85\"/><path d=\"{wave}\" fill=\"#6f4e37\" transform=\"translate(0 .6)\"/></g></g></g></g>\
{}<g class=\"ld\">{}</g><g class=\"rd\">{}</g>",
        backdrop(lw, mw, "#555555", "#2b1d16", ""),
        text(lw / 2.0, label, "#ffffff"),
        text(mc, "loading", "#ffffff"),
        text(mc, "ready ☕", "#ffffff"),
    );
    svg(
        "coffee: loading",
        (0.0, -12.0, w, H + 12.0),
        size,
        &css,
        &body,
    )
}

/// "README | dark mode": the sun sets, the sky goes orange then night, the moon rises
/// and the stars come out; then day breaks again.
fn dark_mode(size: Option<u16>) -> String {
    let label = "README";
    let lw = (width(label) + 12.0).round();
    let mw = (width("light mode").max(width("dark mode")) + 26.0).round();
    let w = lw + mw;
    let mc = lw + (mw - 12.0) / 2.0;
    let orb = w - 9.0;
    let css = format!(
        "@keyframes sl{{0%,35%,95%,100%{{fill:#d0d7de}}45%,85%{{fill:#2d333b}}}}.sl{{animation:sl 10s ease-in-out infinite}}\
@keyframes sm{{0%,35%,95%,100%{{fill:#54aeff}}40%{{fill:#f0883e}}46%,85%{{fill:#0d1b3a}}90%{{fill:#f0883e}}}}.sm{{animation:sm 10s ease-in-out infinite}}\
@keyframes tl{{0%,35%,95%,100%{{fill:#1f2328}}45%,85%{{fill:#ffffff}}}}.tl{{animation:tl 10s ease-in-out infinite}}\
@keyframes su{{0%,35%,95%,100%{{transform:translateY(0)}}45%,90%{{transform:translateY(16px)}}}}.su{{animation:su 10s ease-in-out infinite}}\
@keyframes mo{{0%,45%,92%,100%{{transform:translateY(16px)}}55%,82%{{transform:translateY(0)}}}}.mo{{animation:mo 10s ease-in-out infinite}}\
@keyframes ry{{to{{transform:rotate(360deg)}}}}.ry{{transform-box:fill-box;transform-origin:center;animation:ry 6s linear infinite}}\
@keyframes sn{{0%,45%,90%,100%{{opacity:0}}52%,84%{{opacity:1}}}}.sn{{animation:sn 10s ease-in-out infinite}}\
@keyframes tw{{0%,100%{{opacity:.3}}50%{{opacity:1}}}}.tw{{animation:tw 1.4s ease-in-out infinite}}\
@keyframes lm{{0%,40%{{opacity:1}}40.01%,90%{{opacity:0}}90.01%,100%{{opacity:1}}}}.lm{{animation:lm 10s step-end infinite}}\
@keyframes dm{{0%,40%{{opacity:0}}40.01%,90%{{opacity:1}}90.01%,100%{{opacity:0}}}}.dm{{animation:dm 10s step-end infinite}}{REDUCED}"
    );
    let mut r = scatter(29);
    let stars: String = (0..10)
        .map(|_| {
            format!(
                "<circle class=\"tw\" cx=\"{}\" cy=\"{}\" r=\".55\" fill=\"#fff\" style=\"animation-delay:-{}s\"/>",
                num(r(lw + 2.0, w - 16.0)),
                num(r(2.0, 18.0)),
                num(r(0.0, 1.4))
            )
        })
        .collect();
    let rays: String = (0..8)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / 8.0;
            format!(
                "M{},{} L{},{} ",
                num(orb + a.cos() * 4.6),
                num(10.0 + a.sin() * 4.6),
                num(orb + a.cos() * 6.4),
                num(10.0 + a.sin() * 6.4)
            )
        })
        .collect();
    let line = |x: f64, s: &str, class: &str| {
        let s = escape_xml(s);
        format!(
            "<g class=\"{class}\"><text class=\"tl\" x=\"{0}\" y=\"14\" text-anchor=\"middle\">{s}</text></g>",
            num(x)
        )
    };
    let name = format!(
        "<text class=\"tl\" x=\"{}\" y=\"14\" text-anchor=\"middle\">{label}</text>",
        num(lw / 2.0)
    );
    let body = format!(
        "<clipPath id=\"tc\"><rect width=\"{w}\" height=\"{H}\" rx=\"3\"/></clipPath>\
<g clip-path=\"url(#tc)\"><rect class=\"sl\" width=\"{lw}\" height=\"{H}\"/><rect class=\"sm\" x=\"{lw}\" width=\"{mw}\" height=\"{H}\"/>\
<g class=\"sn\">{stars}</g>\
<g class=\"su\"><g class=\"ry\"><path d=\"{rays}\" stroke=\"#ffd33d\" stroke-width=\"1.1\" stroke-linecap=\"round\"/></g><circle cx=\"{o}\" cy=\"10\" r=\"3.6\" fill=\"#ffd33d\"/></g>\
<g class=\"mo\"><circle cx=\"{o}\" cy=\"10\" r=\"4\" fill=\"#f5f0d0\"/><circle cx=\"{}\" cy=\"8.6\" r=\"3.4\" class=\"sm\"/></g>\
<rect width=\"{w}\" height=\"{H}\" fill=\"url(#tg)\"/></g>{}{}{}",
        num(orb + 1.8),
        name,
        line(mc, "light mode", "lm"),
        line(mc, "dark mode", "dm"),
        o = num(orb),
    );
    svg("README: dark mode", (0.0, 0.0, w, H), size, &css, &body)
}

/// "code | bug-free": a caterpillar crawls through the message eating it letter by
/// letter, until a sneaker stomps it and the letters pop back.
fn bug_free(size: Option<u16>) -> String {
    let (label, message) = ("code", "bug-free");
    let lw = (width(label) + 12.0).round();
    let mw = (width(message) + 30.0).round();
    let w = lw + mw;
    let placed = letters(message, lw + 4.0 + width(message) / 2.0);
    let (start, end) = (w - 6.0, lw + 2.0);
    // the bug crawls from the right end to the left between 10% and 58%
    let when = |x: f64| 10.0 + 48.0 * (start - x) / (start - end);
    let mut css = String::new();
    let mut word = String::new();
    for (i, (c, x)) in placed.iter().enumerate() {
        let t = when(x + char_width(*c) / 2.0 + 4.0);
        css.push_str(&format!(
            "@keyframes e{i}{{0%,{a}%{{transform:scale(1);opacity:1}}{b}%,80%{{transform:scale(0);opacity:0}}84%{{transform:scale(1.3);opacity:1}}88%,100%{{transform:scale(1);opacity:1}}}}\
.e{i}{{transform-box:fill-box;transform-origin:center;animation:e{i} 8s ease-in-out infinite}}",
            a = num(t),
            b = num(t + 2.0),
        ));
        let s = escape_xml(&c.to_string());
        word.push_str(&format!(
            "<g class=\"e{i}\"><text x=\"{0}\" y=\"15\" fill=\"#010101\" fill-opacity=\".3\">{s}</text><text x=\"{0}\" y=\"14\" fill=\"#ffffff\">{s}</text></g>",
            num(*x)
        ));
    }
    css.push_str(&format!(
        "@keyframes cr{{0%,10%{{transform:translateX(0)}}58%,100%{{transform:translateX(-{}px)}}}}.cr{{animation:cr 8s linear infinite}}\
@keyframes bb{{0%,100%{{transform:translateY(0)}}50%{{transform:translateY(-1px)}}}}.bb{{animation:bb .3s ease-in-out infinite}}\
@keyframes by{{0%,4%{{opacity:0}}6%,66%{{opacity:1}}66.01%,100%{{opacity:0}}}}.by{{animation:by 8s step-end infinite}}\
@keyframes sh{{0%,58%{{transform:translateY(-30px);opacity:0}}60%{{opacity:1}}66%{{transform:translateY(0)}}68%{{transform:translateY(0) scaleY(.85)}}72%{{transform:translateY(0)}}80%,100%{{transform:translateY(-30px);opacity:0}}}}\
.sh{{transform-box:fill-box;transform-origin:50% 100%;animation:sh 8s ease-in infinite}}\
@keyframes bm{{0%,66%{{transform:scale(0);opacity:0}}68%{{transform:scale(1.2);opacity:1}}76%,100%{{transform:scale(1.4);opacity:0}}}}\
.bm{{transform-box:fill-box;transform-origin:center;animation:bm 8s ease-out infinite}}{REDUCED}",
        num(start - end),
    ));
    let body = format!(
        "{}{}{word}<g class=\"by\"><g class=\"cr\"><g class=\"bb\"><text x=\"{}\" y=\"15\" font-size=\"9\">🐛</text></g></g></g>\
<text class=\"bm\" x=\"{}\" y=\"14\" font-size=\"10\" text-anchor=\"middle\">💥</text>\
<text class=\"sh\" x=\"{}\" y=\"16\" font-size=\"11\" text-anchor=\"middle\">👟</text>",
        backdrop(lw, mw, "#555555", "#2da44e", ""),
        text(lw / 2.0, label, "#ffffff"),
        num(start - 8.0),
        num(end + 2.0),
        num(end + 2.0),
    );
    svg(
        "code: bug-free",
        (0.0, -12.0, w, H + 12.0),
        size,
        &css,
        &body,
    )
}

/// "merge | conflict": the two halves pull apart, slam into each other with sparks,
/// shake, and a red CONFLICT stamp lands on top.
fn merge_conflict(size: Option<u16>) -> String {
    let (label, message) = ("merge", "conflict");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let half = |x: f64, width: f64, fill: &str, s: &str, class: &str| {
        format!(
            "<g class=\"{class}\"><rect x=\"{x}\" width=\"{width}\" height=\"{H}\" rx=\"3\" fill=\"{fill}\"/><rect x=\"{x}\" width=\"{width}\" height=\"{H}\" rx=\"3\" fill=\"url(#tg)\"/>{}</g>",
            text(x + width / 2.0, s, "#ffffff")
        )
    };
    let css = format!(
        "@keyframes ml{{0%,20%{{transform:none}}32%{{transform:translateX(-9px)}}38%{{transform:translateX(4px)}}40%{{transform:translate(2px,-1px)}}42%{{transform:translate(4px,1px)}}44%{{transform:translate(3px,0)}}80%{{transform:translateX(3px)}}90%,100%{{transform:none}}}}\
.ml{{animation:ml 6s cubic-bezier(.5,0,.5,1) infinite}}\
@keyframes mr{{0%,20%{{transform:none}}32%{{transform:translateX(9px)}}38%{{transform:translateX(-4px)}}40%{{transform:translate(-2px,1px)}}42%{{transform:translate(-4px,-1px)}}44%{{transform:translate(-3px,0)}}80%{{transform:translateX(-3px)}}90%,100%{{transform:none}}}}\
.mr{{animation:mr 6s cubic-bezier(.5,0,.5,1) infinite}}\
@keyframes sp{{0%,37%{{transform:scale(.2);opacity:0}}38%{{opacity:1}}46%,100%{{transform:scale(1.6);opacity:0}}}}\
.sp{{transform-box:fill-box;transform-origin:center;animation:sp 6s ease-out infinite}}\
@keyframes fs{{0%,37%,44%,100%{{opacity:0}}38%{{opacity:.35}}}}.fs{{animation:fs 6s linear infinite}}\
@keyframes stp{{0%,42%{{transform:rotate(-12deg) scale(2.4);opacity:0}}46%{{transform:rotate(-8deg) scale(.95);opacity:1}}48%,80%{{transform:rotate(-8deg) scale(1);opacity:1}}86%,100%{{transform:rotate(-8deg) scale(1);opacity:0}}}}\
.stp{{transform-box:fill-box;transform-origin:center;animation:stp 6s ease-out infinite}}{REDUCED}"
    );
    let sparks: String = (0..10)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / 10.0;
            format!(
                "M{},{} L{},{} ",
                num(lw + a.cos() * 3.0),
                num(10.0 + a.sin() * 3.0),
                num(lw + a.cos() * 9.0),
                num(10.0 + a.sin() * 7.0)
            )
        })
        .collect();
    let body = format!(
        "{}{}<rect class=\"fs\" x=\"{}\" y=\"-2\" width=\"16\" height=\"{}\" rx=\"8\" fill=\"#fff\"/>\
<g class=\"sp\"><path d=\"{sparks}\" stroke=\"#ffd23f\" stroke-width=\"1.2\" stroke-linecap=\"round\"/></g>\
<g class=\"stp\"><rect x=\"{}\" y=\"3\" width=\"52\" height=\"14\" rx=\"2\" fill=\"#fff\" fill-opacity=\".85\" stroke=\"#cf222e\" stroke-width=\"1.6\"/>\
<text x=\"{}\" y=\"13.6\" font-size=\"9\" font-weight=\"bold\" letter-spacing=\"1\" fill=\"#cf222e\" text-anchor=\"middle\">CONFLICT</text></g>",
        half(0.0, lw + 3.0, "#555555", label, "ml"),
        half(lw - 3.0, mw + 3.0, "#cf222e", message, "mr"),
        num(lw - 8.0),
        H + 4.0,
        num(w / 2.0 - 26.0),
        num(w / 2.0),
    );
    svg(
        "merge: conflict",
        (-10.0, -6.0, w + 20.0, H + 12.0),
        size,
        &css,
        &body,
    )
}

/// A five-pointed star around (x, y), `r` to the tips.
fn star_path(x: f64, y: f64, r: f64) -> String {
    let mut d = String::new();
    for k in 0..10 {
        let a = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * k as f64 / 5.0;
        let len = if k % 2 == 0 { r } else { r * 0.45 };
        d.push_str(&format!(
            "{}{},{} ",
            if k == 0 { "M" } else { "L" },
            num(x + a.cos() * len),
            num(y + a.sin() * len)
        ));
    }
    d.push('Z');
    d
}

/// "star | this repo": shooting stars streak in and land in the message one after
/// another; each landing flashes it gold and pops a +1.
fn star_this_repo(size: Option<u16>) -> String {
    let (label, message) = ("star", "this repo");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let lands = [16.0, 44.0, 72.0];
    let spots = [lw + mw * 0.22, lw + mw * 0.55, lw + mw * 0.85];
    let mut css = String::new();
    let mut shots = String::new();
    let mut glow = String::from("0%{opacity:0}");
    for (i, (t, x)) in lands.iter().zip(spots).enumerate() {
        css.push_str(&format!(
            "@keyframes s{i}{{0%,{a}%{{transform:translate(-34px,-26px);opacity:0}}{b}%{{opacity:1}}{t}%{{transform:none;opacity:1}}{c}%,100%{{transform:none;opacity:0}}}}\
.s{i}{{animation:s{i} 6s cubic-bezier(.4,0,.9,.7) infinite}}\
@keyframes p{i}{{0%,{t}%{{transform:none;opacity:0}}{d}%{{opacity:1}}{e}%,100%{{transform:translateY(-9px);opacity:0}}}}\
.p{i}{{animation:p{i} 6s ease-out infinite}}",
            a = num(t - 9.0),
            b = num(t - 8.0),
            t = num(*t),
            c = num(t + 1.5),
            d = num(t + 1.0),
            e = num(t + 12.0),
        ));
        glow.push_str(&format!(
            "{}%{{opacity:0}}{}%{{opacity:.75}}{}%{{opacity:0}}",
            num(t - 0.5),
            num(t + 0.5),
            num(t + 8.0)
        ));
        shots.push_str(&format!(
            "<g class=\"s{i}\"><path d=\"M{},{} L{},{}\" stroke=\"url(#tr)\" stroke-width=\"1.4\" stroke-linecap=\"round\"/>\
<path d=\"{}\" fill=\"#ffe066\" stroke=\"#fff\" stroke-width=\".4\"/></g>\
<text class=\"p{i}\" x=\"{}\" y=\"5\" font-size=\"7\" font-weight=\"bold\" fill=\"#ffe066\" text-anchor=\"middle\" opacity=\"0\">+1</text>",
            num(x - 12.0),
            num(10.0 - 9.0),
            num(x - 2.0),
            num(10.0 - 1.5),
            star_path(x, 10.0, 3.4),
            num(x),
        ));
    }
    glow.push_str("100%{opacity:0}");
    css.push_str(&format!(
        "@keyframes gl{{{glow}}}.gl{{animation:gl 6s ease-out infinite}}{REDUCED}"
    ));
    let body = format!(
        "<defs><linearGradient id=\"tr\"><stop offset=\"0\" stop-color=\"#ffe066\" stop-opacity=\"0\"/><stop offset=\"1\" stop-color=\"#fff6c8\"/></linearGradient></defs>\
{}<g clip-path=\"url(#tc)\"><rect class=\"gl\" x=\"{lw}\" width=\"{mw}\" height=\"{H}\" fill=\"#f0b429\" opacity=\"0\"/></g>{}{}{shots}",
        backdrop(lw, mw, "#555555", "#24292f", ""),
        text(lw / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#ffffff"),
    );
    svg(
        "star: this repo",
        (-6.0, -26.0, w + 6.0, H + 26.0),
        size,
        &css,
        &body,
    )
}

/// "fork | me": a branch line draws itself down from the badge, a copy saying
/// "fork | yours" slides out along it, then it merges back in.
fn fork_me(size: Option<u16>) -> String {
    let (label, message, theirs) = ("fork", "me", "yours");
    let lw = (width(label) + 22.0).round();
    let mw = (width(message) + 12.0).round();
    let cw = (width(theirs) + 12.0).round();
    let w = lw + mw;
    let (dx, dy) = (16.0, 27.0);
    // the copy: same label, its own message, drawn without clip ids
    let pill = |x: f64, y: f64| {
        format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{H}\" rx=\"3\" fill=\"#555555\"/>\
<path d=\"M{},{y} h{} a3,3 0 0 1 3,3 v14 a3,3 0 0 1 -3,3 h-{} z\" fill=\"#2da44e\"/>\
<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{H}\" rx=\"3\" fill=\"url(#tg)\"/>",
            lw + cw,
            lw + x,
            cw - 3.0,
            cw - 3.0,
            lw + cw
        )
    };
    let branch = format!(
        "M7,{H} C7,{} {},{} {},{}",
        H + 6.0,
        dx + 7.0,
        dy - 6.0,
        dx + 7.0,
        dy
    );
    let css = format!(
        "@keyframes br{{0%,18%{{stroke-dashoffset:1}}34%,82%{{stroke-dashoffset:0}}94%,100%{{stroke-dashoffset:1}}}}.br{{animation:br 7s ease-in-out infinite}}\
@keyframes cp{{0%,30%{{transform:translate(0,0);opacity:0}}34%{{opacity:1}}50%,80%{{transform:translate({dx}px,{dy}px);opacity:1}}93%,100%{{transform:translate(0,0);opacity:0}}}}\
.cp{{animation:cp 7s cubic-bezier(.4,0,.2,1) infinite}}\
@keyframes dt{{0%,18%,94%,100%{{transform:scale(0)}}22%,90%{{transform:scale(1)}}}}.dt{{transform-box:fill-box;transform-origin:center;animation:dt 7s ease-out infinite}}{REDUCED}"
    );
    let fork_icon = "<g transform=\"translate(5 4.5)\" stroke=\"#fff\" stroke-width=\"1.1\" fill=\"none\"><circle cx=\"2\" cy=\"1.5\" r=\"1.3\"/><circle cx=\"8\" cy=\"1.5\" r=\"1.3\"/><circle cx=\"5\" cy=\"9.5\" r=\"1.3\"/>\
<path d=\"M2,2.8 v1.4 q0,1.6 1.6,1.6 h2.8 q1.6,0 1.6,-1.6 v-1.4 M5,5.8 v2.4\"/></g>";
    let body = format!(
        "<path class=\"br\" d=\"{branch}\" pathLength=\"1\" stroke-dasharray=\"1\" stroke=\"#8b949e\" stroke-width=\"1.4\" fill=\"none\"/>\
<circle class=\"dt\" cx=\"7\" cy=\"{H}\" r=\"1.8\" fill=\"#8b949e\"/>\
<g class=\"cp\">{}{fork_icon}{}{}</g>{}{fork_icon}{}{}",
        pill(0.0, 0.0),
        text((lw + 8.0) / 2.0, label, "#ffffff"),
        text(lw + cw / 2.0, theirs, "#ffffff"),
        backdrop(lw, mw, "#555555", "#0969da", ""),
        text((lw + 8.0) / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#ffffff"),
    );
    let full = w.max(dx + lw + cw);
    svg(
        "fork: me",
        (-1.0, -1.0, full + 2.0, dy + H + 2.0),
        size,
        &css,
        &body,
    )
}

/// "stargazers | ★": in a night-sky message, stars appear one by one, lines draw
/// between them into a star, it twinkles, then fades and starts over.
fn stargazers(size: Option<u16>) -> String {
    let label = "stargazers";
    let lw = (width(label) + 12.0).round();
    let mw = 56.0;
    let w = lw + mw;
    let (cx, cy, r) = (lw + mw / 2.0, 10.6, 7.6);
    let point = |k: usize| {
        let a = -std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * k as f64 / 5.0;
        (cx + a.cos() * r, cy + a.sin() * r)
    };
    let mut css = String::new();
    let mut dots = String::new();
    for k in 0..5 {
        let t = 6.0 + k as f64 * 6.0;
        let (x, y) = point(k);
        css.push_str(&format!(
            "@keyframes d{k}{{0%,{a}%{{transform:scale(0);opacity:0}}{b}%{{transform:scale(1.6);opacity:1}}{c}%,86%{{transform:scale(1);opacity:1}}94%,100%{{transform:scale(0);opacity:0}}}}\
.d{k}{{transform-box:fill-box;transform-origin:center;animation:d{k} 8s ease-out infinite}}",
            a = num(t),
            b = num(t + 2.0),
            c = num(t + 4.0),
        ));
        dots.push_str(&format!(
            "<path class=\"d{k}\" d=\"{}\" fill=\"#fff6c8\"/>",
            star_path(x, y, 1.7)
        ));
    }
    // the lines: a pentagram, every second point
    let order = [0, 2, 4, 1, 3, 0];
    let lines: String = order
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let (x, y) = point(*k);
            format!("{}{},{} ", if i == 0 { "M" } else { "L" }, num(x), num(y))
        })
        .collect();
    css.push_str(&format!(
        "@keyframes ln{{0%,36%{{stroke-dashoffset:1;opacity:1}}62%,86%{{stroke-dashoffset:0;opacity:1}}94%,100%{{stroke-dashoffset:0;opacity:0}}}}.ln{{animation:ln 8s ease-in-out infinite}}\
@keyframes gw{{0%,62%,94%,100%{{opacity:0}}68%{{opacity:.9}}74%{{opacity:.35}}80%{{opacity:.8}}}}.gw{{animation:gw 8s ease-in-out infinite}}\
@keyframes tw{{0%,100%{{opacity:.2}}50%{{opacity:.9}}}}.tw{{animation:tw 1.5s ease-in-out infinite}}{REDUCED}"
    ));
    let mut rnd = scatter(31);
    let dust: String = (0..10)
        .map(|_| {
            format!(
                "<circle class=\"tw\" cx=\"{}\" cy=\"{}\" r=\".45\" fill=\"#fff\" style=\"animation-delay:-{}s\"/>",
                num(rnd(lw + 2.0, w - 2.0)),
                num(rnd(1.5, 18.5)),
                num(rnd(0.0, 1.5))
            )
        })
        .collect();
    let body = format!(
        "<defs>{BLUR}</defs>{}<g clip-path=\"url(#tc)\">{dust}</g>{}\
<path class=\"gw\" d=\"{lines}\" stroke=\"#ffe066\" stroke-width=\"2.2\" fill=\"none\" filter=\"url(#bl)\"/>\
<path class=\"ln\" d=\"{lines}\" pathLength=\"1\" stroke-dasharray=\"1\" stroke=\"#c9d8ff\" stroke-width=\".7\" fill=\"none\" stroke-linejoin=\"round\"/>{dots}",
        backdrop(lw, mw, "#555555", "#0b1437", ""),
        text(lw / 2.0, label, "#ffffff"),
    );
    svg(
        "stargazers: constellation",
        (0.0, 0.0, w, H),
        size,
        &css,
        &body,
    )
}

/// "prompt | handwritten": on a strip of notebook paper, a hand writes the message
/// out in cursive, left to right; the ink fades and it writes it again.
fn handwritten_prompt(size: Option<u16>) -> String {
    let (label, message) = ("prompt", "handwritten");
    let lw = (width(label) + 12.0).round();
    // cursive runs a little wider than Verdana; room for the hand at the end too
    let tw = (width(message) * 1.02).round();
    let mw = tw + 24.0;
    let w = lw + mw;
    let x0 = lw + 9.0;
    let css = format!(
        "@keyframes wr{{0%,6%{{transform:scaleX(0)}}62%,90%{{transform:scaleX(1)}}100%{{transform:scaleX(1)}}}}\
.wr{{transform-box:fill-box;transform-origin:0 0;animation:wr 6s linear infinite}}\
@keyframes hn{{0%,6%{{transform:translateX(0);opacity:1}}62%{{transform:translateX({tw}px);opacity:1}}70%,90%{{transform:translateX({tw}px);opacity:0}}96%,100%{{transform:translateX(0);opacity:0}}}}\
.hn{{animation:hn 6s linear infinite}}\
@keyframes bb{{0%,100%{{transform:translate(0,0) rotate(0)}}50%{{transform:translate(.4px,-1.2px) rotate(-6deg)}}}}\
.bb{{transform-box:fill-box;transform-origin:20% 90%;animation:bb .28s ease-in-out infinite}}\
@keyframes ik{{0%,88%{{opacity:1}}96%,100%{{opacity:0}}}}.ik{{animation:ik 6s ease-in infinite}}{REDUCED}",
        tw = num(tw),
    );
    let body = format!(
        "<defs><clipPath id=\"wc\"><rect class=\"wr\" x=\"{}\" y=\"0\" width=\"{}\" height=\"{H}\"/></clipPath></defs>\
{}{}\
<g clip-path=\"url(#tc)\"><path d=\"M{lw},15.5 h{mw}\" stroke=\"#9ec5f0\" stroke-width=\".6\"/><path d=\"M{},0 v{H}\" stroke=\"#f2a7a7\" stroke-width=\".7\"/></g>\
<g class=\"ik\" clip-path=\"url(#wc)\"><text x=\"{}\" y=\"14.6\" font-family=\"'Segoe Script','Bradley Hand','Snell Roundhand','Comic Sans MS',cursive\" font-style=\"italic\" font-size=\"11.5\" fill=\"#1f3a93\">{message}</text></g>\
<g class=\"hn\"><g class=\"bb\"><text x=\"{}\" y=\"16\" font-size=\"10\">✍️</text></g></g>",
        num(x0 - 1.0),
        num(tw + 3.0),
        backdrop(lw, mw, "#555555", "#fdf6e3", ""),
        text(lw / 2.0, label, "#ffffff"),
        num(lw + 5.0),
        num(x0),
        num(x0 - 2.0),
    );
    svg("prompt: handwritten", (0.0, 0.0, w, H), size, &css, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unique_badge_is_valid_and_reachable() {
        let mut slugs = std::collections::HashSet::new();
        for e in &BADGES {
            assert!(slugs.insert(e.slug), "{} twice", e.slug);
            assert!(crate::render::is_valid_color(e.color), "{}", e.slug);
            for size in [None, Some(250)] {
                let svg = render(&format!("{}.svg", e.slug), size).unwrap();
                let doc = roxmltree::Document::parse(&svg)
                    .unwrap_or_else(|err| panic!("{}: {err}", e.slug));
                assert_eq!(doc.root_element().tag_name().name(), "svg");
                // every id once, and every url(#…) and href points at one
                let mut ids = std::collections::HashSet::new();
                for n in doc.descendants().filter(|n| n.is_element()) {
                    if let Some(id) = n.attribute("id") {
                        assert!(ids.insert(id), "{}: duplicate id {id}", e.slug);
                    }
                }
                for n in doc.descendants().filter(|n| n.is_element()) {
                    for a in n.attributes() {
                        let target = a
                            .value()
                            .strip_prefix("url(#")
                            .map(|t| t.trim_end_matches(')'))
                            .or_else(|| {
                                (a.name() == "href").then(|| a.value().trim_start_matches('#'))
                            });
                        if let Some(t) = target {
                            assert!(ids.contains(t), "{}: #{t} has no target", e.slug);
                        }
                    }
                }
                // it says what it is, and holds still for people who asked for less motion
                assert!(
                    svg.contains(&format!("aria-label=\"{}: {}\"", e.label, e.message)),
                    "{}",
                    e.slug
                );
                assert!(svg.contains("prefers-reduced-motion"), "{}", e.slug);
                assert!(!svg.contains("<script"), "{}", e.slug);
            }
        }
        assert!(render("nope", None).is_none());
        assert_eq!(path("farming"), "unique/farming.svg");
        // the old name still draws it
        assert_eq!(render("aura.svg", None), render("farming", None));
    }

    #[test]
    fn unique_badges_are_the_same_every_time() {
        for e in &BADGES {
            assert_eq!(render(e.slug, None), render(e.slug, None));
        }
    }
}
