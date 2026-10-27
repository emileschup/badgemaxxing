//! The badgemaxxing logo: a "badge | maxxing" badge with an effect of its own.
//!
//! The power-up (a charge bar fills the message, the badge flashes, the "xx"
//! punches up and a ring and sparks burst out of it) isn't an [`Anim`](crate::render::Anim):
//! no badge link can ask for it. The server only hands it out at
//! `/badgemaxxing.svg`. It isn't versioned either; it's ours to change.

use crate::render::{char_width, num, SIZE_RANGE};

const H: f64 = 20.0;
const PAD: f64 = 6.0;
/// Room around the badge for the burst.
const ROOM: f64 = 8.0;
const LOOP: &str = "4s";
/// Start each loop with the bar nearly full, so the first frame (a still, a thumbnail) shows it.
const START: &str = "2.2s";

fn width(s: &str) -> f64 {
    s.chars().map(char_width).sum()
}

/// The logo SVG. `size` is in hundredths like a badge's `?size=` (`None` = normal).
pub fn render_logo(size: Option<u16>) -> String {
    let (label, before, xx, after) = ("badge", "ma", "xx", "ing");
    let lw = (width(label) + PAD * 2.0).round();
    let mw = (width("maxxing") + PAD * 2.0).round();
    let w = lw + mw;
    let (vw, vh) = (w + ROOM * 2.0, H + ROOM * 2.0);

    // the message is set in three pieces so the "xx" can move on its own
    let x0 = lw + (mw - width("maxxing")) / 2.0;
    let x_xx = x0 + width(before);
    let x_after = x_xx + width(xx);
    let (cx, cy) = (x_xx + width(xx) / 2.0, H / 2.0);

    let dims = match size.map(|s| s.clamp(SIZE_RANGE.0, SIZE_RANGE.1)) {
        Some(s) if s != 100 => {
            let k = f64::from(s) / 100.0;
            format!("width=\"{}\" height=\"{}\"", num(vw * k), num(vh * k))
        }
        _ => format!("width=\"{vw}\" height=\"{vh}\""),
    };

    let css = format!(
        "@keyframes lb{{0%{{transform:scaleX(0)}}60%{{transform:scaleX(1)}}86%{{transform:scaleX(1);opacity:1}}100%{{transform:scaleX(1);opacity:0}}}}\
.lb{{transform-box:fill-box;transform-origin:left;animation:lb {LOOP} cubic-bezier(.6,0,.4,1) -{START} infinite}}\
@keyframes lf{{0%,60%{{opacity:0}}62%{{opacity:.8}}72%,100%{{opacity:0}}}}.lf{{animation:lf {LOOP} -{START} infinite}}\
@keyframes lx{{0%,60%{{transform:scale(1)}}64%{{transform:scale(1.5) rotate(-10deg)}}70%{{transform:scale(.9)}}76%,100%{{transform:scale(1)}}}}\
.lx{{transform-box:fill-box;transform-origin:center;animation:lx {LOOP} -{START} infinite}}\
@keyframes lr{{0%,61%{{transform:scale(.2);opacity:0}}63%{{opacity:1}}88%,100%{{transform:scale(3.4);opacity:0}}}}\
.lr{{transform-box:fill-box;transform-origin:center;animation:lr {LOOP} ease-out -{START} infinite}}\
@keyframes ls{{0%,61%{{transform:translate(0,0);opacity:0}}63%{{opacity:1}}84%,100%{{transform:translate(var(--dx),var(--dy));opacity:0}}}}\
.ls{{animation:ls {LOOP} ease-out -{START} infinite}}\
@keyframes lh{{0%,10%{{transform:translateX(0)}}35%,100%{{transform:translateX({}px)}}}}.lh{{animation:lh {LOOP} ease-in-out -{START} infinite}}\
@media (prefers-reduced-motion:reduce){{.lb,.lf,.lx,.lr,.ls,.lh{{animation:none}}}}",
        num(w + 40.0)
    );

    // eight sparks fly out of the "xx" when the bar is full
    let sparks: String = (0..8)
        .map(|i| {
            let a = i as f64 * std::f64::consts::FRAC_PI_4 + 0.3;
            let (dx, dy) = (a.cos() * 16.0, a.sin() * 12.0);
            format!(
                "<circle class=\"ls\" cx=\"{}\" cy=\"{cy}\" r=\"1.1\" fill=\"{}\" opacity=\"0\" style=\"--dx:{}px;--dy:{}px\"/>",
                num(cx),
                ["#ffd23f", "#ff4fa3", "#2ef2ff"][i % 3],
                num(dx),
                num(dy)
            )
        })
        .collect();

    let text = |x: f64, s: &str, fill: &str| {
        format!(
            "<text x=\"{}\" y=\"15\" fill=\"#010101\" fill-opacity=\".3\">{s}</text><text x=\"{}\" y=\"14\" fill=\"{fill}\">{s}</text>",
            num(x),
            num(x)
        )
    };

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" {dims} viewBox=\"0 0 {vw} {vh}\" role=\"img\" aria-label=\"badgemaxxing\">\
<title>badgemaxxing</title><style>{css}</style>\
<linearGradient id=\"lgl\" x2=\"0\" y2=\"100%\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\".18\"/><stop offset=\"1\" stop-opacity=\".12\"/></linearGradient>\
<linearGradient id=\"lgb\"><stop offset=\"0\" stop-color=\"#ff4fa3\"/><stop offset=\".55\" stop-color=\"#8b7bff\"/><stop offset=\"1\" stop-color=\"#2ef2ff\"/></linearGradient>\
<linearGradient id=\"lgx\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#ffe56b\"/><stop offset=\"1\" stop-color=\"#ff4fa3\"/></linearGradient>\
<linearGradient id=\"lgs\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\"0\"/><stop offset=\".5\" stop-color=\"#fff\" stop-opacity=\".45\"/><stop offset=\"1\" stop-color=\"#fff\" stop-opacity=\"0\"/></linearGradient>\
<clipPath id=\"lc\"><rect width=\"{w}\" height=\"{H}\" rx=\"3\"/></clipPath>\
<g transform=\"translate({ROOM} {ROOM})\">\
<g clip-path=\"url(#lc)\"><rect width=\"{lw}\" height=\"{H}\" fill=\"#1b1a24\"/><rect x=\"{lw}\" width=\"{mw}\" height=\"{H}\" fill=\"#2a1440\"/>\
<rect class=\"lb\" x=\"{lw}\" width=\"{mw}\" height=\"{H}\" fill=\"url(#lgb)\" opacity=\".6\"/>\
<rect class=\"lf\" width=\"{w}\" height=\"{H}\" fill=\"#fff\" opacity=\"0\"/>\
<rect class=\"lh\" x=\"-30\" width=\"30\" height=\"{H}\" fill=\"url(#lgs)\"/>\
<rect width=\"{w}\" height=\"{H}\" fill=\"url(#lgl)\"/></g>\
<circle class=\"lr\" cx=\"{}\" cy=\"{cy}\" r=\"4\" fill=\"none\" stroke=\"#ffd23f\" stroke-width=\"1.2\" opacity=\"0\"/>\
<g font-family=\"Verdana,Geneva,DejaVu Sans,sans-serif\" font-size=\"11\" text-rendering=\"geometricPrecision\">\
<g text-anchor=\"middle\">{}</g>\
<g text-anchor=\"start\">{}<g class=\"lx\">{}</g>{}</g></g>\
{sparks}</g></svg>",
        num(cx),
        text(lw / 2.0, label, "#ffffff"),
        text(x0, before, "#ffffff"),
        text(x_xx, xx, "url(#lgx)"),
        text(x_after, after, "#ffffff"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logo_is_a_valid_animated_badge() {
        let svg = render_logo(None);
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg.contains("aria-label=\"badgemaxxing\""));
        assert!(svg.contains("prefers-reduced-motion"));
        assert!(!svg.contains("<script"));
        // the pieces of the message add up to "maxxing"
        for piece in [">ma<", ">xx<", ">ing<", ">badge<"] {
            assert!(svg.contains(piece), "{piece}");
        }
    }

    #[test]
    fn the_logo_scales() {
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
        let normal = render_logo(None);
        assert_eq!(w(&render_logo(Some(400))), w(&normal) * 4.0);
        assert_eq!(render_logo(Some(100)), normal);
    }
}
