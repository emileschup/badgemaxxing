//! Epic badges: hand-drawn Maxxing badges with effects no badge link can stack.
//!
//! A counter that rolls up to infinity, letters falling into a black hole, a badge
//! that shatters and puts itself back together, one that walks through portals...
//! Like the trophies, each is drawn by hand, so they can't take a style, a color or
//! more animations: they're in the gallery as they are, served at
//! `/epic/<slug>.svg`, and aren't versioned.

use crate::{
    render::{char_width, escape_xml, num},
    trophies::{backdrop, letters, split, svg, text, width, H, REDUCED},
};

/// One epic badge. `label` and `message` are what it says (for search and alt text).
pub struct Epic {
    pub slug: &'static str,
    pub label: &'static str,
    pub message: &'static str,
    /// The color it's listed with in the gallery.
    pub color: &'static str,
    draw: fn(Option<u16>) -> String,
}

pub const EPICS: [Epic; 8] = [
    Epic {
        slug: "aura",
        label: "aura",
        message: "farming",
        color: "#7c3aed",
        draw: aura_farming,
    },
    Epic {
        slug: "blackhole",
        label: "README",
        message: "black hole",
        color: "#07020f",
        draw: black_hole,
    },
    Epic {
        slug: "melt",
        label: "brain",
        message: "melting",
        color: "#ff4f9a",
        draw: melting,
    },
    Epic {
        slug: "shatter",
        label: "prod",
        message: "shattered",
        color: "#cf222e",
        draw: shattered,
    },
    Epic {
        slug: "portal",
        label: "skill issue",
        message: "teleporting",
        color: "#8250df",
        draw: portal,
    },
    Epic {
        slug: "screensaver",
        label: "idle",
        message: "screensaver",
        color: "#000000",
        draw: screensaver,
    },
    Epic {
        slug: "spotlight",
        label: "main character",
        message: "energy",
        color: "#f0b429",
        draw: spotlight,
    },
    Epic {
        slug: "grass",
        label: "touch",
        message: "grass",
        color: "#2da44e",
        draw: touch_grass,
    },
];

pub fn find(slug: &str) -> Option<&'static Epic> {
    EPICS.iter().find(|e| e.slug == slug)
}

/// Where an epic badge is served, relative to the site root.
pub fn path(slug: &str) -> String {
    format!("epic/{slug}.svg")
}

/// The SVG for `slug` (with or without `.svg`), if there's an epic badge by that name.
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

/// "aura | farming": the counter rolls +10, +100, +1K… up to +∞, the badge levitates
/// and a violet aura rises off it.
fn aura_farming(size: Option<u16>) -> String {
    const STEPS: [&str; 6] = ["+10", "+100", "+1K", "+10K", "+1M", "+∞"];
    let label = "aura";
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
    for i in 0..((w / 5.0) as usize).clamp(8, 30) {
        let fill = ["#c084fc", "#a855f7", "#e9d5ff", "#7c3aed"][i % 4];
        wisps.push_str(&format!(
            "<ellipse class=\"ws\" cx=\"{}\" cy=\"8\" rx=\"{}\" ry=\"{}\" fill=\"{fill}\" filter=\"url(#bl)\" style=\"animation-delay:-{}s;animation-duration:{}s\"/>",
            num(r(1.0, w - 1.0)),
            num(r(2.4, 3.8)),
            num(r(4.0, 6.5)),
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
<linearGradient id=\"am\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#8b3dff\"/><stop offset=\"1\" stop-color=\"#5b21b6\"/></linearGradient></defs>\
<g class=\"lv\"><rect class=\"gp\" x=\"-2\" y=\"-2\" width=\"{}\" height=\"24\" rx=\"5\" fill=\"#a855f7\" filter=\"url(#bl)\"/>{wisps}\
{}{}<g clip-path=\"url(#rc)\"><g class=\"rl\">{reel}</g></g>\
<path class=\"up\" d=\"M{},12 l3,-5 l3,5 h-2 v2.5 h-2 v-2.5z\" fill=\"#e9d5ff\"/></g>",
        w + 4.0,
        backdrop(lw, mw, "#1e1030", "url(#am)", ""),
        text(lw / 2.0, label, "#ffffff"),
        num(w - 12.0),
    );
    svg(
        "aura: farming",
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

/// "skill issue | teleporting": the badge walks into the blue portal on its right and
/// comes back out of the orange one on its left.
fn portal(size: Option<u16>) -> String {
    let (label, message) = ("skill issue", "teleporting");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let d = num(w + 10.0);
    let mut css = format!(
        "@keyframes pa{{0%,50%{{transform:translateX(0)}}88%,100%{{transform:translateX({d}px)}}}}.pa{{animation:pa 5s ease-in-out infinite}}\
@keyframes pz{{0%,50%{{transform:translateX(-{d}px)}}88%,100%{{transform:translateX(0)}}}}.pz{{animation:pz 5s ease-in-out infinite}}"
    );
    css.push_str(
        "@keyframes po{0%,100%{transform:scaleY(.92)}50%{transform:scaleY(1.06)}}.po{transform-box:fill-box;transform-origin:center;animation:po 1.2s ease-in-out infinite}",
    );
    css.push_str(REDUCED);
    let gate = |x: f64, rim: &str, id: &str| {
        format!(
            "<g class=\"po\"><ellipse cx=\"{x}\" cy=\"10\" rx=\"3.6\" ry=\"12.5\" fill=\"{rim}\" opacity=\".6\" filter=\"url(#bl)\"/>\
<ellipse cx=\"{x}\" cy=\"10\" rx=\"2.6\" ry=\"11.5\" fill=\"url(#{id})\" stroke=\"{rim}\" stroke-width=\"1.2\"/></g>",
            x = num(x)
        )
    };
    let hole = |id: &str, rim: &str| {
        format!("<radialGradient id=\"{id}\"><stop offset=\"0\" stop-color=\"#0b0f1a\"/><stop offset=\".7\" stop-color=\"#1a2238\"/><stop offset=\"1\" stop-color=\"{rim}\"/></radialGradient>")
    };
    let body = format!(
        "<defs>{BLUR}{}{}<g id=\"pb\">{}{}{}</g>\
<clipPath id=\"pc\"><rect x=\"-4\" y=\"-6\" width=\"{}\" height=\"{}\"/></clipPath></defs>\
<g clip-path=\"url(#pc)\"><g class=\"pa\"><use href=\"#pb\"/></g><g class=\"pz\"><use href=\"#pb\"/></g></g>{}{}",
        hole("ho", "#ff9a1f"),
        hole("hb", "#2fa8ff"),
        backdrop(lw, mw, "#555555", "#8250df", ""),
        text(lw / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#ffffff"),
        w + 8.0,
        H + 12.0,
        gate(-5.0, "#ff9a1f", "ho"),
        gate(w + 5.0, "#2fa8ff", "hb"),
    );
    svg(
        "skill issue: teleporting",
        (-10.0, -4.0, w + 20.0, H + 8.0),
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
<text x=\"13\" y=\"6.6\" font-size=\"5.6\" font-weight=\"bold\" letter-spacing=\".3\" fill=\"#000\" text-anchor=\"middle\">README</text></g></g></g></g>",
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

/// "main character | energy": the stage is dark until a spotlight searches the badge,
/// finds the message and lights it up in gold.
fn spotlight(size: Option<u16>) -> String {
    let (label, message) = ("main character", "energy");
    let (lw, mw) = split(label, message, 0.0);
    let w = lw + mw;
    let spot = |x: f64, k: f64| format!("transform:translateX({}px) scale({k})", num(x));
    let css = format!(
        "@keyframes sp{{0%,100%{{{}}}18%{{{}}}34%{{{}}}50%{{{}}}62%,88%{{{}}}}}\
.sp{{transform-origin:0 10px;animation:sp 7s ease-in-out infinite}}\
@keyframes sk{{0%,62%,90%,100%{{opacity:0}}68%,84%{{opacity:1}}}}.sk{{animation:sk 7s ease-in-out infinite}}\
@keyframes sz{{0%,100%{{transform:scale(.5)}}50%{{transform:scale(1.1)}}}}.sz{{transform-box:fill-box;transform-origin:center;animation:sz .8s ease-in-out infinite}}{REDUCED}",
        spot(lw * 0.25, 0.8),
        spot(lw * 0.8, 0.9),
        spot(w * 0.12, 0.8),
        spot(w * 0.97, 0.9),
        spot(lw + mw / 2.0, 1.6),
    );
    let sparkles: String = [(-0.42, 4.0, 0.0), (0.4, 5.0, 0.3), (0.1, 16.5, 0.55)]
        .iter()
        .map(|(f, y, lag)| {
            format!(
                "<g class=\"sk\"><path class=\"sz\" d=\"M{},{} l.6,1.6 1.6,.6 -1.6,.6 -.6,1.6 -.6,-1.6 -1.6,-.6 1.6,-.6z\" fill=\"#fff6c8\" style=\"animation-delay:-{lag}s\"/></g>",
                num(lw + mw / 2.0 + f * mw),
                num(y - 2.2)
            )
        })
        .collect();
    let lit = format!(
        "<g clip-path=\"url(#tc)\"><rect width=\"{lw}\" height=\"{H}\" fill=\"#4a4a4a\"/><rect x=\"{lw}\" width=\"{mw}\" height=\"{H}\" fill=\"#f0b429\"/></g>{}{}",
        text(lw / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#3b2400"),
    );
    let body = format!(
        "<defs><radialGradient id=\"sr\"><stop offset=\".45\" stop-color=\"#fff\"/><stop offset=\"1\" stop-color=\"#000\"/></radialGradient>\
<mask id=\"sm\"><rect x=\"-4\" y=\"-12\" width=\"{}\" height=\"34\" fill=\"#000\"/><g class=\"sp\"><circle cy=\"10\" r=\"14\" fill=\"url(#sr)\"/></g></mask></defs>\
{}{}{}<g mask=\"url(#sm)\">{lit}</g>\
<g class=\"sp\"><path d=\"M-2.5,-10 L2.5,-10 L13,10 L-13,10 Z\" fill=\"#fff6c8\" opacity=\".1\"/></g>{sparkles}",
        w + 8.0,
        backdrop(lw, mw, "#161616", "#2b2112", ""),
        text(lw / 2.0, label, "#5c5c5c"),
        text(lw + mw / 2.0, message, "#6b5a33"),
    );
    svg(
        "main character: energy",
        (0.0, -10.0, w, H + 10.0),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_epic_badge_is_valid_and_reachable() {
        let mut slugs = std::collections::HashSet::new();
        for e in &EPICS {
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
        assert_eq!(path("aura"), "epic/aura.svg");
    }

    #[test]
    fn epic_badges_are_the_same_every_time() {
        for e in &EPICS {
            assert_eq!(render(e.slug, None), render(e.slug, None));
        }
    }
}
