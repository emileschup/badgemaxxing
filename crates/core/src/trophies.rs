//! Achievement trophies: six hand-built badges, one per achievement.
//!
//! Unlike regular badges they aren't made of stackable animations: each is drawn
//! by hand, letter by letter where it needs to be, so it can do what no badge link
//! can (a badge that pastes copies of itself, a tower of falling badges, a lens
//! that really magnifies, letters that swap places, text that hacks itself).
//! They're served behind random tokens at `/badgemaxxer/<token>.svg`, like the
//! level badges, and aren't versioned.

use crate::{
    levels, logos,
    render::{char_width, escape_xml, num, SIZE_RANGE},
};

/// The trophies: (achievement id, address token).
const TOKENS: [(&str, &str); 8] = [
    ("copy", "18169bbadb76706f"),
    ("stack", "89ce84a8eb35f8d4"),
    ("logo", "1edade2e57073973"),
    ("checks", "c71fd4226cd4c35e"),
    ("trick", "3fe5a094638d06bc"),
    ("hacker", "4833fc20f61b1f55"),
    ("taste", "af5f1e8b0f387d3e"),
    ("meta", "545d4e6c54d921da"),
];

pub(crate) const H: f64 = 20.0;
const FONT: &str = "font-family=\"Verdana,Geneva,DejaVu Sans,sans-serif\" font-size=\"11\" text-rendering=\"geometricPrecision\"";

/// A trophy's address, relative to the site: `badgemaxxer/<token>.svg`.
pub fn badge_path(id: &str) -> Option<String> {
    TOKENS
        .iter()
        .find(|(i, _)| *i == id)
        .map(|(_, t)| format!("badgemaxxer/{t}.svg"))
}

/// Any secret badge by its token: a level badge or a trophy.
pub fn render_secret(token: &str, size: Option<u16>) -> Option<String> {
    let token = token.strip_suffix(".svg").unwrap_or(token);
    if let Some(level) = levels::level_by_token(token) {
        return levels::render_level(level, size);
    }
    let (id, _) = TOKENS.iter().find(|(_, t)| *t == token)?;
    render_trophy(id, size)
}

/// Is this token a secret badge (level or trophy)?
pub fn is_secret(token: &str) -> bool {
    let token = token.strip_suffix(".svg").unwrap_or(token);
    levels::level_by_token(token).is_some() || TOKENS.iter().any(|(_, t)| *t == token)
}

// ---------------------------------------------------------------- drawing helpers

pub(crate) fn width(s: &str) -> f64 {
    s.chars().map(char_width).sum()
}

/// Widths of a two-part badge: (label width, message width).
pub(crate) fn split(label: &str, message: &str, extra: f64) -> (f64, f64) {
    (
        (width(label) + 12.0).round() + extra,
        (width(message) + 12.0).round(),
    )
}

/// The badge's background: both segments, clipped round, with the usual gloss.
pub(crate) fn backdrop(
    lw: f64,
    mw: f64,
    label_bg: &str,
    msg_bg: &str,
    label_class: &str,
) -> String {
    let w = lw + mw;
    let class = if label_class.is_empty() {
        String::new()
    } else {
        format!(" class=\"{label_class}\"")
    };
    format!(
        "<clipPath id=\"tc\"><rect width=\"{w}\" height=\"{H}\" rx=\"3\"/></clipPath>\
<g clip-path=\"url(#tc)\"><rect{class} width=\"{lw}\" height=\"{H}\" fill=\"{label_bg}\"/>\
<rect x=\"{lw}\" width=\"{mw}\" height=\"{H}\" fill=\"{msg_bg}\"/>\
<rect width=\"{w}\" height=\"{H}\" fill=\"url(#tg)\"/></g>"
    )
}

/// Centred text with the usual soft shadow.
pub(crate) fn text(x: f64, s: &str, fill: &str) -> String {
    let s = escape_xml(s);
    format!(
        "<text x=\"{0}\" y=\"15\" fill=\"#010101\" fill-opacity=\".3\" text-anchor=\"middle\">{s}</text>\
<text x=\"{0}\" y=\"14\" fill=\"{fill}\" text-anchor=\"middle\">{s}</text>",
        num(x)
    )
}

/// Each character of `s` with where it starts, when `s` is centred on `cx`.
pub(crate) fn letters(s: &str, cx: f64) -> Vec<(char, f64)> {
    let mut x = cx - width(s) / 2.0;
    s.chars()
        .map(|c| {
            let at = x;
            x += char_width(c);
            (c, at)
        })
        .collect()
}

/// The outer SVG: `view` is the viewBox (x, y, w, h) in badge coordinates.
pub(crate) fn svg(
    alt: &str,
    view: (f64, f64, f64, f64),
    size: Option<u16>,
    css: &str,
    body: &str,
) -> String {
    let k = size.map_or(1.0, |s| {
        f64::from(s.clamp(SIZE_RANGE.0, SIZE_RANGE.1)) / 100.0
    });
    let (x, y, w, h) = view;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"{} {} {} {}\" role=\"img\" aria-label=\"{alt}\">\
<title>{alt}</title><style>{css}</style>\
<linearGradient id=\"tg\" x2=\"0\" y2=\"100%\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\".18\"/><stop offset=\"1\" stop-opacity=\".12\"/></linearGradient>\
<g {FONT}>{body}</g></svg>",
        num(w * k),
        num(h * k),
        num(x),
        num(y),
        num(w),
        num(h)
    )
}

pub(crate) const REDUCED: &str =
    "@media (prefers-reduced-motion:reduce){*{animation:none!important}}";

// ---------------------------------------------------------------- the trophies

/// A trophy by achievement id. `size` is in hundredths like a badge's `?size=`.
pub fn render_trophy(id: &str, size: Option<u16>) -> Option<String> {
    Some(match id {
        "copy" => first_copy(size),
        "stack" => stacker(size),
        "logo" => logo_enjoyer(size),
        "checks" => inspector(size),
        "trick" => member_card(size),
        "hacker" => hacker(size),
        "taste" => person_of_taste(size),
        "meta" => inception(size),
        _ => return None,
    })
}

/// The badge keeps pasting itself: ghost copies slide out and pile up behind it.
fn first_copy(size: Option<u16>) -> String {
    let (lw, mw) = split("ctrl+c", "first copy", 0.0);
    let badge = format!(
        "<g id=\"b\">{}{}{}</g>",
        backdrop(lw, mw, "#111111", "#0ea5e9", ""),
        text(lw / 2.0, "ctrl+c", "#ffffff"),
        text(lw + mw / 2.0, "first copy", "#ffffff")
    );
    let css = format!(
        "@keyframes cp{{0%,15%{{transform:translate(0,0);opacity:0}}30%{{opacity:.6}}55%,85%{{transform:translate(var(--d),var(--d));opacity:.4}}100%{{transform:translate(var(--d),var(--d));opacity:0}}}}\
.g{{animation:cp 3s ease-out infinite}}.g1{{--d:4px;animation-delay:-1.8s}}.g2{{--d:8px;animation-delay:-1.6s}}.g3{{--d:12px;animation-delay:-1.4s}}\
@keyframes ps{{0%,12%,22%,100%{{transform:scale(1)}}17%{{transform:scale(.94)}}}}.p{{transform-box:fill-box;transform-origin:center;animation:ps 3s ease-in-out -1.8s infinite}}{REDUCED}"
    );
    let body = format!(
        "<defs>{badge}</defs><use href=\"#b\" class=\"g g3\"/><use href=\"#b\" class=\"g g2\"/><use href=\"#b\" class=\"g g1\"/><g class=\"p\"><use href=\"#b\"/></g>"
    );
    svg(
        "ctrl+c: first copy",
        (-2.0, -2.0, lw + mw + 16.0, H + 16.0),
        size,
        &css,
        &body,
    )
}

/// Five mini animation badges drop onto it one by one, and it absorbs each of them:
/// they shrink into it, it gulps, and it glows a little brighter every time.
fn stacker(size: Option<u16>) -> String {
    let (lw, mw) = split("animation", "stacker", 0.0);
    let w = lw + mw;
    let (cx, cy) = (w / 2.0, H / 2.0);
    let minis = [
        ("shine", "#ffb000", -6.0),
        ("glow", "#2ef2ff", 5.0),
        ("fire", "#ff4d00", -3.0),
        ("wave", "#3ddc97", 6.0),
        ("spin", "#ff4fa3", 0.0),
    ];
    // each one's beat: drop in, sit for a moment on top, get absorbed
    let beat = |k: usize| 4.0 + 15.0 * k as f64;
    let mut css = String::new();
    let mut drops = String::new();
    for (k, (name, color, dx)) in minis.iter().enumerate() {
        let mw2 = (width(name) * 7.0 / 11.0 + 10.0).round();
        let (x, y) = (cx - mw2 / 2.0 + dx, -12.0);
        let (to_x, to_y) = (cx - (x + mw2 / 2.0), cy - (y + 5.0));
        let s = beat(k);
        css.push_str(&format!(
            "@keyframes d{k}{{0%,{a}%{{transform:translate(0,-60px) scale(1);opacity:0}}{b}%{{opacity:1}}{c}%{{transform:translate(0,0) scale(1)}}{e}%{{transform:translate(0,-2px) scale(1.05,.92)}}{f}%{{transform:translate(0,0) scale(1);opacity:1}}{g}%,100%{{transform:translate({to_x}px,{to_y}px) scale(.08);opacity:0}}}}\
.d{k}{{transform-box:fill-box;transform-origin:center;animation:d{k} 6s cubic-bezier(.5,0,.6,1) infinite}}",
            a = num(s),
            b = num(s + 1.5),
            c = num(s + 5.0),
            e = num(s + 6.5),
            f = num(s + 8.5),
            g = num(s + 12.0),
            to_x = num(to_x),
            to_y = num(to_y),
        ));
        drops.push_str(&format!(
            "<g class=\"d{k}\" opacity=\"0\"><rect x=\"{}\" y=\"{y}\" width=\"{mw2}\" height=\"10\" rx=\"5\" fill=\"{color}\"/>\
<text x=\"{}\" y=\"{}\" font-size=\"7\" fill=\"#111\" text-anchor=\"middle\">{name}</text></g>",
            num(x),
            num(x + mw2 / 2.0),
            num(y + 7.5)
        ));
    }
    // the gulp: a swell each time one is absorbed; the aura: brighter after each, then a flash and reset.
    // It all starts 4.3s in (a badge landing, the aura half charged), so the first frame shows it.
    let gulps: String = (0..minis.len())
        .map(|k| {
            let at = beat(k) + 12.0;
            format!(
                "{}%{{transform:scale(1)}}{}%{{transform:scale(1.09,1.14)}}{}%{{transform:scale(1)}}",
                num(at - 0.5),
                num(at + 1.5),
                num(at + 4.0)
            )
        })
        .collect();
    let aura: String = (0..minis.len())
        .map(|k| {
            format!(
                "{}%{{opacity:{}}}",
                num(beat(k) + 13.0),
                num(0.15 + 0.15 * k as f64)
            )
        })
        .collect();
    css.push_str(&format!(
        "@keyframes gp{{0%{{transform:scale(1)}}{gulps}100%{{transform:scale(1)}}}}\
.gp{{transform-box:fill-box;transform-origin:center;animation:gp 6s ease-out infinite}}\
@keyframes au{{0%{{opacity:0}}{aura}88%{{opacity:.9}}92%{{opacity:1;transform:scale(1.25)}}100%{{opacity:0;transform:scale(1)}}}}\
.au{{transform-box:fill-box;transform-origin:center;animation:au 6s step-end infinite}}\
@keyframes fx{{0%,88%{{opacity:0}}91%{{opacity:.85}}100%{{opacity:0}}}}.fx{{animation:fx 6s ease-out infinite}}\
.d0,.d1,.d2,.d3,.d4,.gp,.au,.fx{{animation-delay:-4.3s}}{REDUCED}"
    ));
    let body = format!(
        "<defs><filter id=\"sb\" x=\"-50%\" y=\"-150%\" width=\"200%\" height=\"400%\"><feGaussianBlur stdDeviation=\"4\"/></filter>\
<linearGradient id=\"sg\"><stop offset=\"0\" stop-color=\"#ffb000\"/><stop offset=\".25\" stop-color=\"#2ef2ff\"/><stop offset=\".5\" stop-color=\"#ff4d00\"/><stop offset=\".75\" stop-color=\"#3ddc97\"/><stop offset=\"1\" stop-color=\"#ff4fa3\"/></linearGradient></defs>\
<rect class=\"au\" x=\"-2\" y=\"-2\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"url(#sg)\" filter=\"url(#sb)\" opacity=\"0\"/>\
<g class=\"gp\">{}{}{}<rect class=\"fx\" width=\"{w}\" height=\"{H}\" rx=\"3\" fill=\"#fff\" opacity=\"0\"/></g>{drops}",
        w + 4.0,
        H + 4.0,
        backdrop(lw, mw, "#111111", "#8250df", ""),
        text(lw / 2.0, "animation", "#ffffff"),
        text(lw + mw / 2.0, "stacker", "#ffffff"),
    );
    svg(
        "animation: stacker",
        (-14.0, -30.0, w + 28.0, H + 44.0),
        size,
        &css,
        &body,
    )
}

/// The logo slot flips through brands, and the label takes each brand's color.
fn logo_enjoyer(size: Option<u16>) -> String {
    let brands = ["rust", "python", "docker", "github", "neovim", "svelte"];
    let found: Vec<&logos::Logo> = brands.iter().filter_map(|b| logos::find(b)).collect();
    let n = found.len().max(1) as f64;
    let (lw, mw) = split("logo", "enjoyer", 16.0);
    let slot = 100.0 / n;
    let mut css = String::new();
    let mut icons = String::new();
    let mut fills = String::new();
    for (k, l) in found.iter().enumerate() {
        let (a, b) = (slot * k as f64, slot * (k as f64 + 1.0));
        css.push_str(&format!(
            "@keyframes i{k}{{0%,{a}%{{opacity:0;transform:scaleX(0)}}{a2}%,{b2}%{{opacity:1;transform:scaleX(1)}}{b}%,100%{{opacity:0;transform:scaleX(0)}}}}\
.i{k}{{transform-box:fill-box;transform-origin:center;animation:i{k} 7.2s ease-in-out -.6s infinite}}",
            a = num(a),
            a2 = num(a + 2.5),
            b2 = num(b - 2.5),
            b = num(b),
        ));
        icons.push_str(&format!(
            "<g class=\"i{k}\"{}><svg x=\"5\" y=\"3\" width=\"14\" height=\"14\" viewBox=\"0 0 24 24\"><path fill=\"#fff\" d=\"{}\"/></svg></g>",
            if k == 0 { "" } else { " opacity=\"0\"" },
            l.path
        ));
        // the label wears the color of the brand on show
        let color = if l.color == "#000000" || l.color == "#181717" {
            "#24292f"
        } else {
            l.color
        };
        fills.push_str(&format!("{}%{{fill:{color}}}", num(a)));
    }
    css.push_str(&format!(
        "@keyframes lf{{{fills}100%{{fill:{}}}}}.lf{{animation:lf 7.2s step-end -.6s infinite}}{REDUCED}",
        found.first().map_or("#24292f", |l| l.color)
    ));
    let body = format!(
        "{}{icons}{}{}",
        backdrop(lw, mw, "#24292f", "#1f883d", "lf"),
        text(16.0 + (lw - 16.0) / 2.0, "logo", "#ffffff"),
        text(lw + mw / 2.0, "enjoyer", "#ffffff")
    );
    svg("logo: enjoyer", (0.0, 0.0, lw + mw, H), size, &css, &body)
}

/// A magnifying glass sweeps across, and the text under the lens really is magnified.
fn inspector(size: Option<u16>) -> String {
    let (lw, mw) = split("README", "inspector", 0.0);
    let w = lw + mw;
    let content = format!(
        "{}{}{}",
        backdrop(lw, mw, "#111111", "#bc4c00", ""),
        text(lw / 2.0, "README", "#ffffff"),
        text(lw + mw / 2.0, "inspector", "#ffffff")
    );
    let (x0, x1) = (10.0, w - 10.0);
    let css = format!(
        "@keyframes lp{{from{{transform:translate({a}px,10px)}}to{{transform:translate({b}px,10px)}}}}\
.lp{{animation:lp 4s ease-in-out infinite alternate}}\
@keyframes mg{{from{{transform-origin:{a}px 10px}}to{{transform-origin:{b}px 10px}}}}\
.mg{{transform:scale(1.9);animation:mg 4s ease-in-out infinite alternate}}\
@media (prefers-reduced-motion:reduce){{.lens,.mw{{display:none}}}}",
        a = num(x0),
        b = num(x1)
    );
    let body = format!(
        "{content}<clipPath id=\"lc\"><circle class=\"lp\" r=\"8\"/></clipPath>\
<g class=\"mw\" clip-path=\"url(#lc)\"><g class=\"mg\">{content}</g></g>\
<g class=\"lens lp\"><circle r=\"8.6\" fill=\"none\" stroke=\"#e8e8ee\" stroke-width=\"2\"/>\
<circle r=\"8.6\" fill=\"none\" stroke=\"#111\" stroke-opacity=\".35\" stroke-width=\".6\"/>\
<path d=\"M6.2,6.2 L11.5,11.5\" stroke=\"#e8e8ee\" stroke-width=\"3\" stroke-linecap=\"round\"/></g>"
    );
    svg(
        "README: inspector",
        (-4.0, -8.0, w + 18.0, H + 22.0),
        size,
        &css,
        &body,
    )
}

/// "proud | badgemaxxing member": a badge dressed like a membership card. A gold chip
/// in the label, the card's deep holographic face on the message, a sheen sweeping
/// across it, the chip glinting, a couple of stars twinkling.
fn member_card(size: Option<u16>) -> String {
    let (label, message) = ("proud", "badgemaxxing member");
    let (lw, mw) = split(label, message, 14.0);
    let w = lw + mw;
    let css = format!(
        "@keyframes ho{{from{{transform:translateX(-{sw}px)}}to{{transform:translateX({w}px)}}}}\
.ho{{animation:ho 3.6s ease-in-out -1.3s infinite}}\
@keyframes gl{{0%,70%,100%{{opacity:0}}78%{{opacity:.9}}86%{{opacity:0}}}}.gl{{animation:gl 3s ease-in-out -2.2s infinite}}\
@keyframes tw{{0%,100%{{transform:scale(.2);opacity:.2}}50%{{transform:scale(1);opacity:1}}}}\
.tw{{transform-box:fill-box;transform-origin:center;animation:tw 2.2s ease-in-out infinite}}{REDUCED}",
        sw = num(w * 0.6),
    );
    let star = |x: f64, y: f64, d: f64| {
        format!(
            "<g transform=\"translate({} {y})\"><path class=\"tw\" style=\"animation-delay:-{d}s\" d=\"M0,-2.6L.6,-.6L2.6,0L.6,.6L0,2.6L-.6,.6L-2.6,0L-.6,-.6Z\" fill=\"#fff\"/></g>",
            num(x)
        )
    };
    let body = format!(
        "<defs>\
<linearGradient id=\"cb\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop offset=\"0\" stop-color=\"#3a1a6b\"/><stop offset=\".6\" stop-color=\"#2a1450\"/><stop offset=\"1\" stop-color=\"#0c3a4d\"/></linearGradient>\
<linearGradient id=\"hg\"><stop offset=\"0\" stop-color=\"#ff4fa3\" stop-opacity=\"0\"/><stop offset=\".3\" stop-color=\"#ff4fa3\" stop-opacity=\".45\"/><stop offset=\".5\" stop-color=\"#8b7bff\" stop-opacity=\".55\"/><stop offset=\".7\" stop-color=\"#2ef2ff\" stop-opacity=\".45\"/><stop offset=\"1\" stop-color=\"#2ef2ff\" stop-opacity=\"0\"/></linearGradient>\
<linearGradient id=\"au\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop offset=\"0\" stop-color=\"#fff1b8\"/><stop offset=\".5\" stop-color=\"#e3b542\"/><stop offset=\"1\" stop-color=\"#a8761a\"/></linearGradient></defs>\
{}\
<g clip-path=\"url(#tc)\"><rect x=\"{lw}\" width=\"{mw}\" height=\"{H}\" fill=\"url(#cb)\"/>\
<rect class=\"ho\" x=\"0\" width=\"{}\" height=\"{H}\" fill=\"url(#hg)\" style=\"mix-blend-mode:screen\"/>\
<rect width=\"{w}\" height=\"{H}\" fill=\"url(#tg)\"/></g>\
<rect x=\"5\" y=\"5\" width=\"12\" height=\"10\" rx=\"2\" fill=\"url(#au)\"/>\
<path d=\"M5,8.3 h4 M13,8.3 h4 M5,11.7 h4 M13,11.7 h4 M9,5 v10 M13,5 v10\" stroke=\"#8a5f12\" stroke-width=\".5\" fill=\"none\"/>\
<rect class=\"gl\" x=\"5\" y=\"5\" width=\"12\" height=\"10\" rx=\"2\" fill=\"#fff\" opacity=\"0\"/>\
{}{}{}{}",
        backdrop(lw, mw, "#111111", "#2a1450", ""),
        num(w * 0.6),
        text(14.0 + (lw - 14.0) / 2.0, label, "#ffffff"),
        text(lw + mw / 2.0, message, "#ffffff"),
        star(lw + 4.5, 4.0, 0.0),
        star(w - 4.5, 4.0, 1.1),
    );
    svg(
        "proud: badgemaxxing member",
        (0.0, 0.0, w, H),
        size,
        &css,
        &body,
    )
}

/// "person of | taste": the message in gold-foil italic serif on deep wine, a calligraphy
/// swash drawing itself underneath, a gold shimmer, and a chef's kiss with a little heart.
fn person_of_taste(size: Option<u16>) -> String {
    let label = "person of";
    let lw = (width(label) + 12.0).round();
    // the message: "taste" in italic serif (a little wider than Verdana), then room for the kiss
    let word = (width("taste") * 1.05 + 12.0).round();
    let mw = word + 16.0;
    let w = lw + mw;
    let (x0, x1) = (lw + 6.0, lw + word - 6.0);
    let cx = lw + word / 2.0;
    let swash = (x1 - x0) + 10.0;
    let css = format!(
        "@keyframes sw{{0%,8%{{stroke-dashoffset:{l}}}40%,85%{{stroke-dashoffset:0;opacity:1}}100%{{stroke-dashoffset:0;opacity:0}}}}\
.sw{{stroke-dasharray:{l};animation:sw 4s ease-in-out -2s infinite}}\
@keyframes sh{{0%,55%{{transform:translateX(-30px)}}85%,100%{{transform:translateX({w}px)}}}}.sh{{animation:sh 4s ease-in-out -2s infinite}}\
@keyframes ck{{0%,58%,100%{{transform:scale(1) rotate(0)}}64%{{transform:scale(1.35) rotate(-14deg)}}70%{{transform:scale(.95) rotate(6deg)}}76%{{transform:scale(1) rotate(0)}}}}\
.ck{{transform-box:fill-box;transform-origin:50% 80%;animation:ck 4s ease-out -2s infinite}}\
@keyframes hr{{0%,62%{{transform:translate(0,0) scale(.3);opacity:0}}68%{{opacity:1}}95%,100%{{transform:translate(2px,-12px) scale(1);opacity:0}}}}\
.hr{{transform-box:fill-box;transform-origin:center;animation:hr 4s ease-out -2s infinite}}{REDUCED}",
        l = num(swash),
        w = num(w),
    );
    let body = format!(
        "<defs><linearGradient id=\"gd\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#fff3c4\"/><stop offset=\".55\" stop-color=\"#e8b64a\"/><stop offset=\"1\" stop-color=\"#a8761a\"/></linearGradient>\
<linearGradient id=\"sg\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\"0\"/><stop offset=\".5\" stop-color=\"#fff3c4\" stop-opacity=\".55\"/><stop offset=\"1\" stop-color=\"#fff\" stop-opacity=\"0\"/></linearGradient></defs>\
{}\
<g clip-path=\"url(#tc)\"><rect class=\"sh\" width=\"24\" height=\"{H}\" fill=\"url(#sg)\" transform=\"skewX(-20)\"/></g>\
{}\
<text x=\"{}\" y=\"14.6\" font-family=\"Georgia,'Times New Roman',serif\" font-style=\"italic\" font-size=\"12.5\" letter-spacing=\".6\" fill=\"#2a0610\" fill-opacity=\".5\" text-anchor=\"middle\">taste</text>\
<text x=\"{}\" y=\"14\" font-family=\"Georgia,'Times New Roman',serif\" font-style=\"italic\" font-size=\"12.5\" letter-spacing=\".6\" fill=\"url(#gd)\" text-anchor=\"middle\">taste</text>\
<path class=\"sw\" d=\"M{},16.8 C{},19.2 {},14 {},16.4 S{},18.2 {},15.6\" stroke=\"url(#gd)\" stroke-width=\".9\" fill=\"none\" stroke-linecap=\"round\"/>\
<text class=\"ck\" x=\"{}\" y=\"14.5\" font-size=\"10\" text-anchor=\"middle\">🤌</text>\
<text class=\"hr\" x=\"{}\" y=\"8\" font-size=\"6\" fill=\"#ff6b8a\" text-anchor=\"middle\" opacity=\"0\">♥</text>",
        backdrop(lw, mw, "#111111", "#4a0d1f", ""),
        text(lw / 2.0, label, "#ffffff"),
        num(cx),
        num(cx),
        num(x0),
        num(x0 + (x1 - x0) * 0.3),
        num(x0 + (x1 - x0) * 0.6),
        num(x0 + (x1 - x0) * 0.75),
        num(x1),
        num(x1 + 4.0),
        num(w - 9.0),
        num(w - 7.0),
    );
    svg(
        "person of: taste",
        (0.0, -6.0, w, H + 6.0),
        size,
        &css,
        &body,
    )
}

/// "README | inception": the message holds a smaller copy of the whole badge, which
/// holds a smaller one, and so on, and the picture zooms in on them forever.
fn inception(size: Option<u16>) -> String {
    let label = "README";
    // each copy is k times the one around it, and sits in its message side
    let k = 0.45;
    let lw = (width(label) + 12.0).round();
    let w = ((lw + 8.0) / (1.0 - k)).round();
    let mw = w - lw;
    let (mx, my) = (lw + 4.0, (H - H * k) / 2.0);
    // the point every copy shrinks toward: zooming in on it by 1/k turns each copy
    // into the one around it, so the loop has no seam
    let (fx, fy) = (mx / (1.0 - k), my / (1.0 - k));
    let one = format!(
        "<g clip-path=\"url(#ic)\"><rect width=\"{w}\" height=\"{H}\" fill=\"#24292f\"/><rect width=\"{lw}\" height=\"{H}\" fill=\"#555555\"/>\
<rect x=\"{lw}\" width=\"{mw}\" height=\"{H}\" fill=\"#8250df\"/><rect width=\"{w}\" height=\"{H}\" fill=\"url(#tg)\"/></g>{}",
        text(lw / 2.0, label, "#ffffff")
    );
    let levels: String = (0..7)
        .map(|i| {
            let s = k.powi(i);
            format!(
                "<g transform=\"translate({} {}) scale({}) translate(-{} -{})\">{one}</g>",
                num(fx),
                num(fy),
                num(s),
                num(fx),
                num(fy)
            )
        })
        .collect();
    let css = format!(
        "@keyframes zm{{from{{transform:scale(1)}}to{{transform:scale({})}}}}.zm{{transform-origin:{}px {}px;animation:zm 3.2s linear infinite}}{REDUCED}",
        num(1.0 / k),
        num(fx),
        num(fy)
    );
    let body = format!(
        "<defs><clipPath id=\"ic\"><rect width=\"{w}\" height=\"{H}\" rx=\"3\"/></clipPath><clipPath id=\"oc\"><rect width=\"{w}\" height=\"{H}\" rx=\"3\"/></clipPath></defs>\
<g clip-path=\"url(#oc)\"><g class=\"zm\">{levels}</g></g>"
    );
    svg("README: inception", (0.0, 0.0, w, H), size, &css, &body)
}

/// "hacker" types itself, glitches, scrambles into symbols, then flashes DENIED.
fn hacker(size: Option<u16>) -> String {
    let (label, word) = ("nice try", "hacker");
    let lw = (width(label) + 12.0).round();
    let mw = (width("DENIED").max(width(word)) + 16.0).round();
    let w = lw + mw;
    let cx = lw + mw / 2.0;
    let placed = letters(word, cx);
    let n = placed.len() as f64;
    let mut css = String::new();
    let mut typed = String::new();
    let mut scrambled = String::new();
    const NOISE: [&str; 6] = ["#", "%", "$", "&amp;", "@", "!"];
    for (i, (c, x)) in placed.iter().enumerate() {
        // typed in one by one over the first 30%, gone when the scramble starts
        let t = 30.0 * i as f64 / n;
        css.push_str(&format!(
            "@keyframes h{i}{{0%,{a}%{{opacity:0}}{b}%,55%{{opacity:1}}55.01%,100%{{opacity:0}}}}.h{i}{{animation:h{i} 6s step-end infinite}}",
            a = num(t),
            b = num(t + 0.01)
        ));
        typed.push_str(&format!(
            "<text class=\"h{i}\" x=\"{}\" y=\"14\" fill=\"#39ff6a\">{}</text>",
            num(*x),
            escape_xml(&c.to_string())
        ));
        scrambled.push_str(&format!(
            "<text class=\"sa\" x=\"{0}\" y=\"14\" fill=\"#39ff6a\">{1}</text><text class=\"sb\" x=\"{0}\" y=\"14\" fill=\"#ff4fd8\">{2}</text>",
            num(*x),
            NOISE[i % NOISE.len()],
            NOISE[(i + 3) % NOISE.len()]
        ));
    }
    css.push_str(
        "@keyframes gl{0%,34%{opacity:0;transform:none}35%,55%{opacity:.8}38%{transform:translate(-1.5px,0)}42%{transform:translate(1.5px,-1px)}46%{transform:translate(-1px,1px)}50%{transform:translate(1.5px,0)}55.01%,100%{opacity:0}}\
.gc{animation:gl 6s steps(1) infinite}.gm{animation:gl 6s steps(1) -.2s infinite}\
@keyframes ph{0%,55%{opacity:0}55.01%,75%{opacity:1}75.01%,100%{opacity:0}}.scr{animation:ph 6s step-end infinite}\
@keyframes fl{0%,49%{opacity:1}50%,100%{opacity:0}}.sa{animation:fl .24s step-end infinite}.sb{animation:fl .24s step-end -.12s infinite}\
@keyframes dn{0%,75%{opacity:0}75.01%,100%{opacity:1}}.dn{animation:dn 6s step-end infinite}\
@keyframes bk{0%,59%{opacity:1}60%,100%{opacity:.2}}.dni{animation:bk .5s step-end infinite}\
@keyframes cu{0%,49%{opacity:1}50%,100%{opacity:0}}.cu{animation:cu .8s step-end infinite}",
    );
    // start fully typed, as the glitch kicks in, so the first frame says something
    let typed_classes: Vec<String> = (0..placed.len()).map(|i| format!(".h{i}")).collect();
    css.push_str(&format!(
        "{},.gc,.scr,.dn{{animation-delay:-2.4s}}.gm{{animation-delay:-2.6s}}",
        typed_classes.join(",")
    ));
    css.push_str(REDUCED);
    let msg = escape_xml(word);
    let body = format!(
        "{}{}\
<g text-anchor=\"start\" font-family=\"ui-monospace,Menlo,Consolas,monospace\">{typed}</g>\
<g text-anchor=\"middle\"><text class=\"gc\" x=\"{cx}\" y=\"14\" fill=\"#00f0ff\" opacity=\"0\" style=\"mix-blend-mode:screen\">{msg}</text>\
<text class=\"gm\" x=\"{cx}\" y=\"14\" fill=\"#ff00c8\" opacity=\"0\" style=\"mix-blend-mode:screen\">{msg}</text></g>\
<g class=\"scr\" opacity=\"0\" text-anchor=\"start\">{scrambled}</g>\
<g class=\"dn\" opacity=\"0\"><text class=\"dni\" x=\"{cx}\" y=\"14\" fill=\"#ff3b3b\" font-weight=\"bold\" text-anchor=\"middle\">DENIED</text></g>\
<rect class=\"cu\" x=\"{}\" y=\"4.5\" width=\"1.4\" height=\"11\" fill=\"#39ff6a\"/>",
        backdrop(lw, mw, "#111111", "#07140a", ""),
        text(lw / 2.0, label, "#ffffff"),
        num(lw - 4.0),
    );
    svg("nice try: hacker", (0.0, 0.0, w, H), size, &css, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trophy_draws_and_has_its_address() {
        for (id, token) in TOKENS {
            let svg = render_trophy(id, None).unwrap();
            assert!(
                svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
                "{id}"
            );
            assert!(svg.contains("prefers-reduced-motion"), "{id}");
            assert!(!svg.contains("<script"), "{id}");
            assert_eq!(badge_path(id).unwrap(), format!("badgemaxxer/{token}.svg"));
            assert_eq!(render_secret(token, None), Some(svg), "{id}");
            assert!(is_secret(&format!("{token}.svg")));
        }
        assert!(render_trophy("nope", None).is_none());
        // the level badges come through the same door
        let level = levels::badge_path(3).unwrap();
        let token = level.strip_prefix("badgemaxxer/").unwrap();
        assert!(render_secret(token, None).unwrap().contains("maxxing"));
        assert!(render_secret("guess", None).is_none());
    }

    #[test]
    fn trophies_are_valid_xml_and_scale() {
        for (id, _) in TOKENS {
            let svg = render_trophy(id, None).unwrap();
            // well-formed XML, with every url(#…) pointing at something
            let doc = roxmltree::Document::parse(&svg).unwrap_or_else(|e| panic!("{id}: {e}"));
            let ids: Vec<&str> = doc
                .descendants()
                .filter_map(|n| n.attribute("id"))
                .collect();
            for n in doc.descendants() {
                for a in n.attributes() {
                    if let Some(rest) = a.value().strip_prefix("url(#") {
                        assert!(
                            ids.contains(&rest.trim_end_matches(')')),
                            "{id}: {}",
                            a.value()
                        );
                    }
                }
            }
            let w = |s: &str| -> f64 {
                s.split("width=\"")
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap()
            };
            assert_eq!(
                w(&render_trophy(id, Some(200)).unwrap()),
                w(&svg) * 2.0,
                "{id}"
            );
        }
    }

    #[test]
    fn the_member_card_is_a_badge() {
        let svg = render_trophy("trick", None).unwrap();
        assert!(svg.contains("aria-label=\"proud: badgemaxxing member\""));
        assert!(svg.contains(">proud<") && svg.contains(">badgemaxxing member<"));
        // badge-shaped: badge height, much wider than tall
        let dim = |name: &str| -> f64 {
            svg.split(&format!(" {name}=\""))
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap()
                .parse()
                .unwrap()
        };
        assert_eq!(dim("height"), H);
        assert!(dim("width") / dim("height") > 5.0);
    }
}
