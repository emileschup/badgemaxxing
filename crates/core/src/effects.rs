//! The bigger set of animations (text tricks, movement, status, weather,
//! characters...). Each one only *adds* to the badge that `render` lays out:
//! CSS, defs, and layers in front of, behind or inside it. Geometry, slots and
//! colour overrides are worked out in `render`, so all of them still stack.

use crate::render::{char_width, escape_xml, num, Anim};

/// Where things are on the badge being decorated (badge coordinates).
pub(crate) struct Geo<'a> {
    pub id: &'a str,
    pub w: f64,
    pub h: f64,
    pub lw: f64,
    pub mw: f64,
    pub rx: f64,
    /// Where the message text area starts and how wide it is (slots excluded).
    pub msg_x: f64,
    pub msg_w: f64,
    pub msg_cx: f64,
    /// Width of the message text itself.
    pub text_w: f64,
    pub text_y: f64,
    pub font: f64,
    pub bold: bool,
    pub ls: f64,
    pub message: &'a str,
    pub color: &'a str,
    pub msg_text: &'a str,
    /// Fill of the text shadow, when the style has one.
    pub shadow: Option<&'a str>,
    pub emoji: &'a str,
    /// Where each slot-taking animation's slot starts.
    pub slots: &'a [(Anim, f64)],
}

impl Geo<'_> {
    fn slot(&self, a: Anim) -> f64 {
        self.slots
            .iter()
            .find(|(s, _)| *s == a)
            .map_or(0.0, |(_, x)| *x)
    }
}

/// Randomness and timing, shared with the rest of the renderer.
pub(crate) struct Tools<'a> {
    pub dur: &'a dyn Fn(f64) -> String,
    pub rand: &'a dyn Fn(f64, f64) -> f64,
}

/// What the animations add up to.
#[derive(Default)]
pub(crate) struct Layers {
    pub css: String,
    pub defs: String,
    /// Classes to freeze for prefers-reduced-motion.
    pub animated: Vec<String>,
    /// Under everything that moves (a shadow on the ground).
    pub ground: String,
    /// Groups around the whole badge, outermost first; each closes with `</g>`.
    pub wraps: Vec<String>,
    pub behind: String,
    /// Inside the badge's clip, over its background.
    pub inside: String,
    pub on_top: String,
    /// Replaces the message text (letters that move on their own).
    pub message_base: Option<String>,
    /// Groups around the message text, innermost first; each closes with `</g>`.
    pub text_wraps: Vec<String>,
    /// More text drawn just before the message (glitch copies, scrambles).
    pub text_extra: String,
    /// A filter on all the text.
    pub text_filter: Option<String>,
    /// `echo` draws the finished badge several times; this is its class.
    pub echo: Option<String>,
}

impl Layers {
    /// Add `@keyframes c{frames}` and `.c{rule}`, and freeze `c` for reduced motion.
    fn anim(&mut self, c: &str, frames: &str, rule: &str) {
        self.css
            .push_str(&format!("@keyframes {c}{{{frames}}}.{c}{{{rule}}}"));
        self.animated.push(c.to_string());
    }
}

const BOX: &str = "transform-box:fill-box;transform-origin:center;";
const BOX_BASE: &str = "transform-box:fill-box;transform-origin:50% 100%;";

pub(crate) fn add(a: Anim, g: &Geo, t: &Tools, out: &mut Layers) {
    let id = g.id;
    let d = |s: f64| (t.dur)(s);
    let r = |lo: f64, hi: f64| (t.rand)(lo, hi);
    let delay = |base: f64| format!("animation-delay:-{}", d(base * r(0.0, 1.0)));
    let class = |n: &str| format!("{n}{id}");
    let (w, h) = (g.w, g.h);
    let msg = escape_xml(g.message);
    match a {
        // ------------------------------------------------------------ text
        Anim::Glitch => {
            let (c1, c2, k) = (class("ga"), class("gb"), class("gk"));
            out.anim(&c1, "0%,88%,100%{transform:none}90%{transform:translate(-2px,1px)}93%{transform:translate(2px,-1px)}96%{transform:translate(-1px,0)}",
                &format!("animation:{c1} {} steps(1) infinite", d(2.2)));
            out.anim(&c2, "0%,88%,100%{transform:none}90%{transform:translate(2px,-1px)}93%{transform:translate(-2px,1px)}96%{transform:translate(1px,1px)}",
                &format!("animation:{c2} {} steps(1) infinite", d(2.2)));
            out.anim(&k, "0%,89%,100%{transform:none}91%{transform:skewX(-8deg)}94%{transform:skewX(5deg)}",
                &format!("{BOX}animation:{k} {} steps(1) infinite", d(2.2)));
            for (c, fill) in [(&c1, "#00f0ff"), (&c2, "#ff00c8")] {
                out.text_extra.push_str(&format!(
                    "<text class=\"{c}\" x=\"{}\" y=\"{}\" fill=\"{fill}\" style=\"mix-blend-mode:screen\">{msg}</text>",
                    g.msg_cx, g.text_y
                ));
            }
            out.wraps.push(format!("<g class=\"{k}\">"));
        }
        Anim::Wave => {
            let c = class("wv");
            out.anim(&c, "0%,60%,100%{transform:translateY(0)}20%{transform:translateY(-3px)}40%{transform:translateY(1px)}",
                &format!("animation:{c} {} ease-in-out infinite", d(1.6)));
            // one <text> per letter, placed with the same widths the badge was measured with
            let mut x = g.msg_cx - g.text_w / 2.0;
            let mut letters = String::new();
            for (i, ch) in g.message.chars().enumerate() {
                let s = escape_xml(&ch.to_string());
                let style = format!("animation-delay:{}", d(i as f64 * 0.07));
                if let Some(sh) = g.shadow {
                    letters.push_str(&format!(
                        "<text class=\"{c}\" x=\"{}\" y=\"{}\" fill=\"{sh}\" fill-opacity=\".25\" text-anchor=\"start\" style=\"{style}\">{s}</text>",
                        num(x), g.text_y + 1.0
                    ));
                }
                letters.push_str(&format!(
                    "<text class=\"{c}\" x=\"{}\" y=\"{}\" fill=\"{}\" text-anchor=\"start\" style=\"{style}\">{s}</text>",
                    num(x), g.text_y, g.msg_text
                ));
                x += char_width(ch) * (g.font / 11.0) * if g.bold { 1.08 } else { 1.0 } + g.ls;
            }
            out.message_base = Some(letters);
        }
        Anim::Decode => {
            // three scrambled versions flash by, then the real message stays (start late, so frame one reads)
            const NOISE: &[char] = &['#', '%', '@', '$', '!', '?', '*', '0', '1', '+'];
            for k in 0..3 {
                let c = class(&format!("dc{k}"));
                let (on, off) = (k * 8, k * 8 + 8);
                out.anim(&c, &format!("0%,{on}%{{opacity:0}}{on}.01%,{off}%{{opacity:1}}{off}.01%,100%{{opacity:0}}"),
                    &format!("animation:{c} {} steps(1) -{} infinite", d(3.5), d(2.0)));
                let keep = 0.15 + 0.3 * k as f64;
                let fake: String = g.message.chars().map(|ch| {
                    if ch.is_alphanumeric() && r(0.0, 1.0) > keep {
                        NOISE[(r(0.0, NOISE.len() as f64) as usize).min(NOISE.len() - 1)]
                    } else {
                        ch
                    }
                }).collect();
                out.text_extra.push_str(&format!(
                    "<text class=\"{c}\" x=\"{}\" y=\"{}\" fill=\"{}\" opacity=\"0\">{}</text>",
                    g.msg_cx, g.text_y, g.msg_text, escape_xml(&fake)
                ));
            }
            let c = class("dr");
            out.anim(&c, "0%,24%{opacity:0}24.01%,100%{opacity:1}",
                &format!("animation:{c} {} steps(1) -{} infinite", d(3.5), d(2.0)));
            out.text_wraps.push(format!("<g class=\"{c}\">"));
        }
        Anim::Caret => {
            let c = class("ca");
            out.anim(&c, "0%,49%{opacity:1}50%,100%{opacity:0}", &format!("animation:{c} {} infinite", d(1.0)));
            out.on_top.push_str(&format!(
                "<rect class=\"{c}\" x=\"{}\" y=\"{}\" width=\"1.6\" height=\"{}\" fill=\"{}\"/>",
                num(g.slot(Anim::Caret) + 1.5), num(g.text_y - g.font * 0.86), num(g.font), g.msg_text
            ));
        }
        Anim::Slot => {
            let c = class("sr");
            out.anim(&c, &format!("0%{{transform:translateY(-{h}px)}}12%{{transform:translateY(2px)}}16%,80%{{transform:translateY(0)}}92%,100%{{transform:translateY({}px)}}", h + 2.0),
                &format!("animation:{c} {} cubic-bezier(.3,1.4,.6,1) -{} infinite", d(3.0), d(1.2)));
            out.defs.push_str(&format!(
                "<clipPath id=\"sl{id}\"><rect x=\"{}\" width=\"{}\" height=\"{h}\"/></clipPath>", g.lw, g.mw
            ));
            out.text_wraps.push(format!("<g class=\"{c}\">"));
            out.text_wraps.push(format!("<g clip-path=\"url(#sl{id})\">"));
        }
        Anim::Handwriting => {
            let c = class("hw");
            // the outline draws itself, then the letters fill in; shadows stay plain
            out.anim(&c, "0%{stroke-dashoffset:60;fill-opacity:0}55%{stroke-dashoffset:0;fill-opacity:0}70%,90%{stroke-dashoffset:0;fill-opacity:1}100%{stroke-dashoffset:0;fill-opacity:0}",
                &format!("stroke-dasharray:60;animation:{c} {} ease-in-out -{} infinite", d(4.0), d(2.6)));
            out.css.push_str(&format!(".{c} text[fill-opacity]{{stroke:none}}"));
            out.text_wraps.push(format!("<g class=\"{c}\" stroke=\"{}\" stroke-width=\".5\">", g.msg_text));
        }
        Anim::Underline => {
            let c = class("ul");
            out.anim(&c, "0%{transform:scaleX(0);transform-origin:left}40%,60%{transform:scaleX(1);transform-origin:left}60.01%{transform-origin:right}100%{transform:scaleX(0);transform-origin:right}",
                &format!("transform-box:fill-box;animation:{c} {} ease-in-out -{} infinite", d(2.4), d(1.2)));
            out.on_top.push_str(&format!(
                "<rect class=\"{c}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"1.3\" fill=\"{}\"/>",
                num(g.msg_cx - g.text_w / 2.0), num(g.text_y + 2.0), num(g.text_w), g.msg_text
            ));
        }
        Anim::Neon => {
            let c = class("nn");
            out.anim(&c, "0%,8%,10%,58%,61%,100%{opacity:1}9%,59%,60%{opacity:.25}", &format!("animation:{c} {} infinite", d(3.0)));
            out.defs.push_str(&format!(
                "<filter id=\"ng{id}\" x=\"-20%\" y=\"-80%\" width=\"140%\" height=\"260%\"><feGaussianBlur stdDeviation=\"1.4\" result=\"b\"/>\
<feMerge><feMergeNode in=\"b\"/><feMergeNode in=\"b\"/><feMergeNode in=\"SourceGraphic\"/></feMerge></filter>"
            ));
            out.text_filter = Some(format!("url(#ng{id})"));
            out.text_wraps.push(format!("<g class=\"{c}\">"));
        }
        Anim::Dots => {
            let c = class("dt");
            out.anim(&c, "0%,60%,100%{transform:translateY(0)}30%{transform:translateY(-3px)}", &format!("animation:{c} {} ease-in-out infinite", d(1.0)));
            let x0 = g.slot(Anim::Dots) + 3.0;
            for i in 0..3 {
                out.on_top.push_str(&format!(
                    "<circle class=\"{c}\" cx=\"{}\" cy=\"{}\" r=\"1.2\" fill=\"{}\" style=\"animation-delay:{}\"/>",
                    num(x0 + f64::from(i) * 4.0), num(g.text_y - g.font * 0.14), g.msg_text, d(f64::from(i) * 0.15)
                ));
            }
        }

        // ------------------------------------------------------------ movement
        Anim::Swing => {
            let c = class("sw");
            // hangs from a nail above the middle, on two strings
            let pin = format!("{}px -9px", num(w / 2.0));
            out.anim(&c, "0%,100%{transform:rotate(4deg)}50%{transform:rotate(-4deg)}",
                &format!("transform-origin:{pin};animation:{c} {} ease-in-out infinite", d(2.4)));
            out.wraps.push(format!("<g class=\"{c}\">"));
            out.behind.push_str(&format!(
                "<path d=\"M{0},-9 L6,0 M{0},-9 L{1},0\" stroke=\"#9a8f86\" stroke-width=\".8\" fill=\"none\"/>",
                num(w / 2.0), num(w - 6.0)
            ));
            out.on_top.push_str(&format!("<circle cx=\"{}\" cy=\"-9\" r=\"1.6\" fill=\"#c9c2bb\"/>", num(w / 2.0)));
        }
        Anim::Jelly => wrap(out, &class("je"), "0%,60%,100%{transform:scale(1,1)}10%{transform:scale(1.12,.86)}20%{transform:scale(.92,1.1)}30%{transform:scale(1.05,.95)}40%{transform:scale(.98,1.02)}", "ease-in-out", d(2.0)),
        Anim::Rubber => wrap(out, &class("ru"), "0%,50%,100%{transform:scale(1,1)}15%{transform:scale(1.18,.78)}22%{transform:scale(.8,1.15)}29%{transform:scale(1.1,.88)}36%{transform:scale(.96,1.04)}43%{transform:scale(1.03,.98)}", "linear", d(2.4)),
        Anim::Tada => wrap(out, &class("ta"), "0%,40%,100%{transform:scale(1) rotate(0)}4%,8%{transform:scale(.92) rotate(-3deg)}12%,20%,28%{transform:scale(1.08) rotate(3deg)}16%,24%{transform:scale(1.08) rotate(-3deg)}32%{transform:scale(1) rotate(0)}", "linear", d(2.5)),
        Anim::Flip => wrap(out, &class("fp"), "0%,70%,100%{transform:scaleY(1)}78%{transform:scaleY(.02)}86%{transform:scaleY(1.06)}92%{transform:scaleY(.98)}", "ease-in-out", d(3.0)),
        Anim::Pop => wrap(out, &class("po"), "0%,30%,100%{transform:scale(1)}8%{transform:scale(1.15)}16%{transform:scale(.95)}22%{transform:scale(1.03)}", "ease-out", d(2.0)),
        Anim::Lift => {
            let (c, s) = (class("lf"), class("ls"));
            out.anim(&c, "0%,100%{transform:translateY(0)}50%{transform:translateY(-4px)}", &format!("animation:{c} {} ease-in-out infinite", d(2.6)));
            out.anim(&s, "0%,100%{transform:scaleX(1);opacity:.55}50%{transform:scaleX(.8);opacity:.25}", &format!("{BOX}animation:{s} {} ease-in-out infinite", d(2.6)));
            out.defs.push_str(&format!(
                "<filter id=\"lb{id}\" x=\"-20%\" y=\"-200%\" width=\"140%\" height=\"500%\"><feGaussianBlur stdDeviation=\"1.6\"/></filter>"
            ));
            // the shadow stays on the ground while the badge rises
            out.ground.push_str(&format!(
                "<ellipse class=\"{s}\" cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"2.2\" fill=\"#000\" filter=\"url(#lb{id})\"/>",
                num(w / 2.0), h + 3.0, num((w / 2.0 - 4.0).max(4.0))
            ));
            out.wraps.push(format!("<g class=\"{c}\">"));
        }
        Anim::Slide => {
            let c = class("sd");
            // starts mid-loop with the badge in place, so the first frame isn't empty
            out.anim(&c, "0%{transform:translateX(-140%) skewX(-20deg)}12%{transform:translateX(4%) skewX(8deg)}16%,82%{transform:translateX(0) skewX(0)}92%,100%{transform:translateX(140%) skewX(-20deg)}",
                &format!("{BOX}animation:{c} {} ease-out -{} infinite", d(4.0), d(1.6)));
            out.wraps.push(format!("<g class=\"{c}\">"));
        }
        Anim::Ghost => {
            let c = class("gh");
            out.anim(&c, "0%,100%{transform:translate(0,0);opacity:1}50%{transform:translate(0,-3px);opacity:.25}", &format!("animation:{c} {} ease-in-out infinite", d(3.2)));
            out.wraps.push(format!("<g class=\"{c}\">"));
        }
        Anim::Echo => {
            let c = class("ec");
            out.anim(&c, "0%,100%{transform:translateX(-5px)}50%{transform:translateX(5px)}", &format!("animation:{c} {} ease-in-out infinite", d(1.4)));
            out.echo = Some(c);
        }
        Anim::Heartbeat => {
            let (c, e) = (class("hb"), class("he"));
            out.anim(&c, "0%,40%,100%{transform:scale(1)}8%{transform:scale(1.07)}16%{transform:scale(1)}24%{transform:scale(1.05)}", &format!("{BOX}animation:{c} {} ease-out infinite", d(1.4)));
            out.anim(&e, "from{stroke-dashoffset:0}to{stroke-dashoffset:-260}", &format!("animation:{e} {} linear infinite", d(1.4)));
            out.wraps.push(format!("<g class=\"{c}\">"));
            let mid = h / 2.0;
            out.inside.push_str(&format!(
                "<path class=\"{e}\" d=\"M{},{mid} h20 l3,-6 l4,12 l3,-9 l2,3 H{}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\".45\" stroke-width=\"1\" stroke-dasharray=\"40 220\"/>",
                g.lw, w, g.msg_text
            ));
        }

        // ------------------------------------------------------------ colour and light
        Anim::Matrix => {
            let c = class("mx");
            out.anim(&c, &format!("from{{transform:translateY(-34px)}}to{{transform:translateY({}px)}}", h + 4.0), &format!("animation:{c} {} linear infinite", d(1.6)));
            out.defs.push_str(&message_clip(&format!("mk{id}"), g));
            let mut cols = String::new();
            let mut x = g.lw + 2.0;
            while x < w - 1.0 {
                let glyphs: String = (0..6).map(|_| {
                    let ch = ["0", "1", "$", "#", "+", "*"][(r(0.0, 6.0) as usize).min(5)];
                    format!("<tspan x=\"{}\" dy=\"5\">{}</tspan>", num(x), escape_xml(ch))
                }).collect();
                cols.push_str(&format!(
                    "<text class=\"{c}\" y=\"0\" font-family=\"monospace\" font-size=\"5\" fill=\"#3cff6a\" fill-opacity=\"{}\" style=\"{};animation-duration:{}\">{glyphs}</text>",
                    num(r(0.35, 0.8)), delay(1.6), d(r(1.1, 2.2))
                ));
                x += 4.5;
            }
            out.inside.push_str(&format!("<g clip-path=\"url(#mk{id})\">{cols}</g>"));
        }
        Anim::Progress => {
            let c = class("pg");
            out.anim(&c, "0%{transform:scaleX(0);opacity:1}80%{transform:scaleX(1);opacity:1}100%{transform:scaleX(1);opacity:0}",
                &format!("transform-box:fill-box;transform-origin:left;animation:{c} {} ease-in-out infinite", d(2.5)));
            out.inside.push_str(&format!(
                "<rect class=\"{c}\" y=\"{}\" width=\"{w}\" height=\"2.5\" fill=\"{}\" fill-opacity=\".85\"/>", h - 2.5, g.msg_text
            ));
        }
        Anim::Barber => {
            let c = class("bs");
            // stripes at 45° repeat every 10/cos 45° = 14.14px along x, so sliding by that loops seamlessly
            out.anim(&c, "from{transform:translateX(0)}to{transform:translateX(14.14px)}", &format!("animation:{c} {} linear infinite", d(0.6)));
            out.defs.push_str(&format!(
                "<pattern id=\"bp{id}\" width=\"10\" height=\"10\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\"><rect width=\"5\" height=\"10\" fill=\"#fff\" fill-opacity=\".22\"/></pattern>{}",
                message_clip(&format!("bk{id}"), g)
            ));
            out.inside.push_str(&format!(
                "<g clip-path=\"url(#bk{id})\"><rect class=\"{c}\" x=\"{}\" width=\"{}\" height=\"{h}\" fill=\"url(#bp{id})\"/></g>",
                g.lw - 15.0, g.mw + 15.0
            ));
        }
        Anim::Gold => {
            let c = class("au");
            // a repeating, slanted sheen with a 60px period that slides by exactly one period
            out.anim(&c, "from{transform:translateX(0)}to{transform:translateX(60px)}", &format!("animation:{c} {} linear infinite", d(3.0)));
            out.defs.push_str(&format!(
                "<linearGradient id=\"ag{id}\" gradientUnits=\"userSpaceOnUse\" x2=\"60\" spreadMethod=\"repeat\" gradientTransform=\"skewX(-20)\">\
<stop offset=\"0\" stop-color=\"#8a6212\"/><stop offset=\".3\" stop-color=\"#e3b542\"/><stop offset=\".45\" stop-color=\"#fff2b8\"/><stop offset=\".6\" stop-color=\"#d9a531\"/><stop offset=\"1\" stop-color=\"#8a6212\"/></linearGradient>{}",
                message_clip(&format!("ak{id}"), g)
            ));
            out.inside.push_str(&format!(
                "<g clip-path=\"url(#ak{id})\"><rect class=\"{c}\" x=\"{}\" width=\"{}\" height=\"{h}\" fill=\"url(#ag{id})\"/></g>",
                g.lw - 60.0, g.mw + 60.0
            ));
        }
        Anim::Holo => {
            let c = class("ho");
            out.anim(&c, "from{transform:translateX(0)}to{transform:translateX(60px)}", &format!("animation:{c} {} linear infinite", d(2.5)));
            let stops: String = ["#ff9ad5", "#ffd59a", "#c4ff9a", "#9affea", "#9ab8ff", "#e19aff", "#ff9ad5"]
                .iter().enumerate()
                .map(|(i, col)| format!("<stop offset=\"{}\" stop-color=\"{col}\"/>", num(i as f64 / 6.0)))
                .collect();
            out.defs.push_str(&format!(
                "<linearGradient id=\"hg{id}\" gradientUnits=\"userSpaceOnUse\" x2=\"60\" y2=\"20\" spreadMethod=\"repeat\">{stops}</linearGradient>"
            ));
            out.inside.push_str(&format!(
                "<rect class=\"{c}\" x=\"-60\" width=\"{}\" height=\"{h}\" fill=\"url(#hg{id})\" opacity=\".55\" style=\"mix-blend-mode:overlay\"/>",
                w + 60.0
            ));
        }
        Anim::Aurora => {
            let (c1, c2) = (class("aa"), class("ab"));
            let span = num(g.msg_w * 0.25);
            out.anim(&c1, &format!("0%,100%{{transform:translateX(-{span}px)}}50%{{transform:translateX({span}px)}}"), &format!("animation:{c1} {} ease-in-out infinite", d(5.0)));
            out.anim(&c2, &format!("0%,100%{{transform:translateX({span}px)}}50%{{transform:translateX(-{span}px)}}"), &format!("animation:{c2} {} ease-in-out infinite", d(6.0)));
            out.defs.push_str(&format!(
                "<filter id=\"ab{id}\" x=\"-50%\" y=\"-50%\" width=\"200%\" height=\"200%\"><feGaussianBlur stdDeviation=\"4\"/></filter>{}",
                message_clip(&format!("am{id}"), g)
            ));
            out.inside.push_str(&format!(
                "<g clip-path=\"url(#am{id})\"><g filter=\"url(#ab{id})\">\
<ellipse class=\"{c1}\" cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"#33ffb0\" opacity=\".8\"/>\
<ellipse class=\"{c2}\" cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"#a46bff\" opacity=\".8\"/></g></g>",
                num(g.msg_x + g.msg_w * 0.3), num(h * 0.6), num(g.msg_w * 0.3), num(h * 0.3),
                num(g.msg_x + g.msg_w * 0.7), num(h * 0.4), num(g.msg_w * 0.3), num(h * 0.25)
            ));
        }
        Anim::Night => {
            let (c, s) = (class("ns"), class("nh"));
            out.anim(&c, "0%,100%{opacity:.2}50%{opacity:1}", &format!("animation:{c} {} ease-in-out infinite", d(1.8)));
            out.anim(&s, "0%,82%{transform:translate(0,0);opacity:0}84%{opacity:1}94%,100%{transform:translate(-60px,18px);opacity:0}", &format!("animation:{s} {} ease-out infinite", d(4.0)));
            let n = (g.msg_w / 5.0).clamp(4.0, 60.0) as usize;
            for _ in 0..n {
                out.inside.push_str(&format!(
                    "<circle class=\"{c}\" cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#fff\" style=\"{}\"/>",
                    num(r(g.lw + 2.0, w - 2.0)), num(r(2.0, h - 2.0)), num(r(0.3, 0.7)), delay(1.8)
                ));
            }
            out.inside.push_str(&format!(
                "<path class=\"{s}\" d=\"M{},1 l-8,2.4\" stroke=\"#fff\" stroke-width=\".8\" stroke-linecap=\"round\"/>", num(w - 8.0)
            ));
        }
        Anim::Ocean => {
            let (c1, c2) = (class("oa"), class("ob"));
            out.anim(&c1, "from{transform:translateX(0)}to{transform:translateX(-30px)}", &format!("animation:{c1} {} linear infinite", d(2.2)));
            out.anim(&c2, "from{transform:translateX(-30px)}to{transform:translateX(0)}", &format!("animation:{c2} {} linear infinite", d(3.1)));
            let waves = |y: f64| {
                let reps = (w / 30.0).ceil() as usize + 3;
                format!("M-30,{} {} V{} H-30 Z", num(y), "q7.5,-3 15,0 t15,0 ".repeat(reps).trim_end(), h + 2.0)
            };
            out.inside.push_str(&format!(
                "<path class=\"{c2}\" d=\"{}\" fill=\"#38bdf8\" fill-opacity=\".75\"/><path class=\"{c1}\" d=\"{}\" fill=\"#0ea5e9\" fill-opacity=\".85\"/>",
                waves(h - 5.0), waves(h - 3.5)
            ));
        }

        // ------------------------------------------------------------ status
        Anim::Equalizer => {
            let c = class("eq");
            out.anim(&c, "0%,100%{transform:scaleY(.3)}50%{transform:scaleY(1)}", &format!("{BOX_BASE}animation:{c} {} ease-in-out infinite", d(0.8)));
            let x0 = g.slot(Anim::Equalizer) + 4.0;
            for (i, (dl, len)) in [(0.2, 0.7), (0.5, 0.9), (0.1, 0.6), (0.35, 0.8)].into_iter().enumerate() {
                out.on_top.push_str(&format!(
                    "<rect class=\"{c}\" x=\"{}\" y=\"{}\" width=\"1.8\" height=\"{}\" fill=\"{}\" style=\"animation-delay:-{};animation-duration:{}\"/>",
                    num(x0 + i as f64 * 2.6), num(h / 4.0), num(h / 2.0), g.msg_text, d(dl), d(len)
                ));
            }
        }
        Anim::Spinner => {
            let c = class("sn");
            let cx = num(g.slot(Anim::Spinner) + 8.5);
            let cy = num(h / 2.0);
            out.anim(&c, "to{transform:rotate(360deg)}", &format!("transform-origin:{cx}px {cy}px;animation:{c} {} linear infinite", d(0.9)));
            out.on_top.push_str(&format!(
                "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"4\" fill=\"none\" stroke=\"{0}\" stroke-opacity=\".3\" stroke-width=\"1.6\"/>\
<circle class=\"{c}\" cx=\"{cx}\" cy=\"{cy}\" r=\"4\" fill=\"none\" stroke=\"{0}\" stroke-width=\"1.6\" stroke-dasharray=\"8 20\" stroke-linecap=\"round\"/>",
                g.msg_text
            ));
        }
        Anim::Radar => {
            let c = class("rd");
            let cx = num(g.slot(Anim::Radar) + 7.0);
            let cy = num(h / 2.0);
            out.anim(&c, "0%{transform:scale(.5);opacity:1}100%{transform:scale(3);opacity:0}", &format!("{BOX}animation:{c} {} ease-out infinite", d(1.6)));
            for dl in [0.0, 0.8] {
                out.on_top.push_str(&format!(
                    "<circle class=\"{c}\" cx=\"{cx}\" cy=\"{cy}\" r=\"2.5\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\" style=\"animation-delay:-{}\"/>",
                    g.msg_text, d(dl)
                ));
            }
            out.on_top.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"2.5\" fill=\"{}\"/>", g.msg_text));
        }

        // ------------------------------------------------------------ around the edge
        Anim::Ripple => {
            let c = class("rp");
            out.anim(&c, "0%{transform:scale(1);opacity:.9}100%{transform:scale(1.18,1.9);opacity:0}", &format!("{BOX}animation:{c} {} ease-out infinite", d(1.8)));
            for dl in [0.0, 0.9] {
                out.behind.push_str(&format!(
                    "<rect class=\"{c}\" width=\"{w}\" height=\"{h}\" rx=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.2\" style=\"animation-delay:-{}\"/>",
                    g.rx, g.color, d(dl)
                ));
            }
        }
        Anim::Trace => {
            let c = class("tr");
            let per = (2.0 * (w + h + 4.0)).round();
            out.anim(&c, &format!("from{{stroke-dashoffset:0}}to{{stroke-dashoffset:-{per}}}"), &format!("animation:{c} {} linear infinite", d(2.0)));
            out.defs.push_str(&format!(
                "<filter id=\"tg{id}\" x=\"-20%\" y=\"-80%\" width=\"140%\" height=\"260%\"><feGaussianBlur stdDeviation=\"1.2\"/></filter>"
            ));
            for (stroke, extra) in [("#ff9ce0", format!(" filter=\"url(#tg{id})\"")), ("#fff", String::new())] {
                out.on_top.push_str(&format!(
                    "<rect class=\"{c}\" x=\"-1\" y=\"-1\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"1.6\" stroke-dasharray=\"26 {}\" stroke-linecap=\"round\"{extra}/>",
                    w + 2.0, h + 2.0, g.rx + 1.0, per - 26.0
                ));
            }
        }
        Anim::Ants => {
            let c = class("an");
            out.anim(&c, "to{stroke-dashoffset:-8}", &format!("animation:{c} {} linear infinite", d(0.5)));
            let ring = format!(
                "<rect x=\"-1.5\" y=\"-1.5\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke-width=\"1\"",
                w + 3.0, h + 3.0, g.rx + 1.5
            );
            out.on_top.push_str(&format!("{ring} stroke=\"#fff\"/>{ring} stroke=\"#111\" class=\"{c}\" stroke-dasharray=\"4 4\"/>"));
        }
        Anim::Rgb => {
            let c = class("rg");
            let (cx, cy) = (num(w / 2.0), num(h / 2.0));
            out.anim(&c, "to{transform:rotate(360deg)}", &format!("transform-origin:{cx}px {cy}px;animation:{c} {} linear infinite", d(2.0)));
            let stops: String = ["#ff0000", "#ffff00", "#00ff00", "#00ffff", "#0000ff", "#ff00ff", "#ff0000"]
                .iter().enumerate()
                .map(|(i, col)| format!("<stop offset=\"{}\" stop-color=\"{col}\"/>", num(i as f64 / 6.0)))
                .collect();
            // a ring-shaped mask over a big spinning rainbow square
            out.defs.push_str(&format!(
                "<linearGradient id=\"rgg{id}\">{stops}</linearGradient><mask id=\"rgm{id}\">\
<rect x=\"-2\" y=\"-2\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"#fff\"/><rect width=\"{w}\" height=\"{h}\" rx=\"{}\" fill=\"#000\"/></mask>",
                w + 4.0, h + 4.0, g.rx + 2.0, g.rx
            ));
            let big = w.max(h) * 1.3;
            out.behind.push_str(&format!(
                "<g mask=\"url(#rgm{id})\"><rect class=\"{c}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#rgg{id})\"/></g>",
                num(w / 2.0 - big / 2.0), num(h / 2.0 - big / 2.0), num(big), num(big)
            ));
        }
        Anim::Electric => {
            let (z, y, x) = (class("ez"), class("ey"), class("ex"));
            let flash = "0%,100%{opacity:0}2%,6%{opacity:1}4%,8%{opacity:0}";
            out.anim(&z, flash, &format!("animation:{z} {} steps(1) infinite", d(2.2)));
            out.anim(&y, flash, &format!("animation:{y} {} steps(1) -{} infinite", d(2.2), d(1.1)));
            out.anim(&x, "0%,100%{opacity:0}2%{opacity:.5}4%{opacity:0}", &format!("animation:{x} {} steps(1) infinite", d(2.2)));
            out.defs.push_str(&format!(
                "<filter id=\"eg{id}\" x=\"-50%\" y=\"-50%\" width=\"200%\" height=\"200%\"><feGaussianBlur stdDeviation=\"1\" result=\"b\"/><feMerge><feMergeNode in=\"b\"/><feMergeNode in=\"SourceGraphic\"/></feMerge></filter>"
            ));
            let bolt = |cls: &str, path: String| format!(
                "<path class=\"{cls}\" d=\"{path}\" stroke=\"#bfe9ff\" stroke-width=\"1.1\" fill=\"none\" opacity=\"0\" filter=\"url(#eg{id})\"/>"
            );
            out.on_top.push_str(&bolt(&z, format!("M8,-6 l4,5 l-3,1 l5,6 M{},-6 l-3,4 l3,1 l-4,5", num(w - 20.0))));
            out.on_top.push_str(&bolt(&y, format!("M{},{} l3,-4 l-3,-1 l4,-5 M{},4 l-4,4 l3,1 l-4,5 M-5,6 l4,3 l-3,2 l4,5", num(w / 2.0), h + 6.0, num(w + 5.0))));
            out.inside.push_str(&format!("<rect class=\"{x}\" width=\"{w}\" height=\"{h}\" fill=\"#fff\" opacity=\"0\"/>"));
        }

        // ------------------------------------------------------------ particles
        Anim::Snow => {
            let c = class("sf");
            out.anim(&c, &format!("from{{transform:translate(0,0)}}to{{transform:translate(var(--dx),{}px)}}", h + 16.0), &format!("animation:{c} {} linear infinite", d(3.0)));
            // a cap of snow on the top edge
            let n = (w / 10.0).ceil().max(3.0);
            let step = (w - 2.0) / n;
            let bumps: String = (0..n as usize).map(|_| format!("q{},-{} {},0 ", num(step / 2.0), num(r(2.0, 3.5)), num(step))).collect();
            out.on_top.push_str(&format!("<path d=\"M1,1 {}v1.6 H1 Z\" fill=\"#fff\"/>", bumps));
            for _ in 0..(w / 5.0).clamp(8.0, 50.0) as usize {
                out.on_top.push_str(&format!(
                    "<circle class=\"{c}\" cx=\"{}\" cy=\"-8\" r=\"{}\" fill=\"#fff\" style=\"--dx:{}px;{};animation-duration:{}\"/>",
                    num(r(-2.0, w + 2.0)), num(r(0.6, 1.3)), num(r(-6.0, 6.0)), delay(3.0), d(r(2.4, 4.0))
                ));
            }
        }
        Anim::Hearts => {
            let c = class("ht");
            out.anim(&c, "0%{transform:translate(0,0) scale(.4);opacity:0}20%{opacity:1}100%{transform:translate(var(--dx),-20px) scale(1);opacity:0}", &format!("{BOX}animation:{c} {} ease-out infinite", d(2.2)));
            for i in 0..(w / 12.0).clamp(4.0, 24.0) as usize {
                let fill = ["#ff4d8d", "#ff8fb8", "#ff2e63"][i % 3];
                out.on_top.push_str(&format!(
                    "<g transform=\"translate({} 2)\"><path class=\"{c}\" d=\"M0,-1.5 C-1,-3.5 -4,-2.5 -3,0 L0,3 L3,0 C4,-2.5 1,-3.5 0,-1.5Z\" fill=\"{fill}\" opacity=\"0\" style=\"--dx:{}px;{}\"/></g>",
                    num(r(6.0, w - 6.0)), num(r(-5.0, 5.0)), delay(2.2)
                ));
            }
        }
        Anim::EmojiRain => {
            let c = class("er");
            out.anim(&c, &format!("from{{transform:translate(0,0) rotate(0)}}to{{transform:translate(0,{}px) rotate(var(--r))}}", h + 20.0), &format!("{BOX}animation:{c} {} linear infinite", d(2.6)));
            // the badge's own emoji if it has one, a party otherwise
            let own: Vec<String> = if g.emoji.is_empty() { vec![] } else { vec![g.emoji.to_string()] };
            let party = ["🎉", "✨", "🚀", "⭐"].map(String::from).to_vec();
            let pool = if own.is_empty() { party } else { own };
            for i in 0..(w / 10.0).clamp(4.0, 30.0) as usize {
                let spin = if i % 2 == 0 { 1.0 } else { -1.0 } * r(90.0, 360.0);
                out.on_top.push_str(&format!(
                    "<text class=\"{c}\" x=\"{}\" y=\"-6\" font-size=\"7\" style=\"--r:{}deg;{}\">{}</text>",
                    num(r(2.0, w - 8.0)), num(spin), delay(2.6), escape_xml(&pool[i % pool.len()])
                ));
            }
        }

        // ------------------------------------------------------------ characters
        Anim::Cat => {
            let c = class("ct");
            out.anim(&c, "0%,40%,100%{transform:translateY(12px)}50%,80%{transform:translateY(0)}88%{transform:translateY(12px)}", // start mid-peek, so the first frame (a thumbnail) shows the cat
                &format!("animation:{c} {} ease-in-out -{} infinite", d(4.5), d(2.8)));
            let x = (w - 22.0).max(10.0);
            let p = |dx: f64| num(x + dx);
            out.behind.push_str(&format!(
                "<g class=\"{c}\"><path d=\"M{},2 L{},-9 L{},-6 L{},-6 L{},-9 L{},2 Z\" fill=\"#2d2d2d\"/>\
<path d=\"M{},-7 L{},-4 M{},-7 L{},-4\" stroke=\"#ff9cbc\" stroke-width=\"1.2\"/>\
<circle cx=\"{}\" cy=\"-3\" r=\"1.1\" fill=\"#ffe14d\"/><circle cx=\"{}\" cy=\"-3\" r=\"1.1\" fill=\"#ffe14d\"/>\
<path d=\"M{},-1 h1.2 l-.6,.7z\" fill=\"#ff9cbc\"/></g>",
                p(-7.0), p(-6.0), p(-2.0), p(2.0), p(6.0), p(7.0),
                p(-5.0), p(-4.0), p(5.0), p(4.0),
                p(-2.6), p(2.6), p(-0.6)
            ));
        }
        Anim::Hello => {
            let c = class("hi");
            let x = g.slot(Anim::Hello);
            let size = num(h * 0.55);
            out.anim(&c, "0%,60%,100%{transform:rotate(0)}10%,30%{transform:rotate(14deg)}20%,40%{transform:rotate(-8deg)}50%{transform:rotate(10deg)}",
                &format!("transform-origin:{}px {}px;animation:{c} {} ease-in-out infinite", num(x + 9.0), num(h * 0.75), d(2.0)));
            out.on_top.push_str(&format!(
                "<text class=\"{c}\" x=\"{}\" y=\"{}\" font-size=\"{size}\">👋</text>", num(x + 2.0), num(h * 0.72)
            ));
        }
        Anim::Invader => {
            let (m, f1, f2) = (class("iv"), class("i1"), class("i2"));
            out.anim(&m, &format!("0%,100%{{transform:translateX(0)}}50%{{transform:translateX({}px)}}", num((w - 14.0).max(0.0))), &format!("animation:{m} {} steps(20) infinite", d(5.0)));
            out.anim(&f1, "0%,49.9%{opacity:1}50%,100%{opacity:0}", &format!("animation:{f1} {} steps(1) infinite", d(0.5)));
            out.anim(&f2, "0%,49.9%{opacity:0}50%,100%{opacity:1}", &format!("animation:{f2} {} steps(1) infinite", d(0.5)));
            const A: [&str; 8] = ["..X.....X..", "...X...X...", "..XXXXXXX..", ".XX.XXX.XX.", "XXXXXXXXXXX", "X.XXXXXXX.X", "X.X.....X.X", "...XX.XX..."];
            const B: [&str; 8] = ["..X.....X..", "X..X...X..X", "X.XXXXXXX.X", "XXX.XXX.XXX", "XXXXXXXXXXX", ".XXXXXXXXX.", "..X.....X..", ".X.......X."];
            let px = |rows: &[&str; 8]| -> String {
                rows.iter().enumerate().flat_map(|(y, row)| {
                    row.chars().enumerate().filter(|(_, ch)| *ch == 'X').map(move |(x, _)| format!("<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\"/>"))
                }).collect()
            };
            out.on_top.push_str(&format!(
                "<g class=\"{m}\"><g transform=\"translate(2 -9)\" fill=\"#7dff6b\" shape-rendering=\"crispEdges\"><g class=\"{f1}\">{}</g><g class=\"{f2}\">{}</g></g></g>",
                px(&A), px(&B)
            ));
        }

        // ------------------------------------------------------------ newer ones
        Anim::Confetti => {
            let (c, f) = (class("cf"), class("cg"));
            out.anim(&c, &format!("from{{transform:translate(0,0) rotate(0)}}to{{transform:translate(var(--dx),{}px) rotate(var(--r))}}", h + 18.0),
                &format!("{BOX}animation:{c} {} linear infinite", d(2.8)));
            // each piece also flips over as it falls
            out.anim(&f, "0%,100%{transform:scaleX(1)}50%{transform:scaleX(-.2)}", &format!("{BOX}animation:{f} {} ease-in-out infinite", d(0.7)));
            for i in 0..(w / 7.0).clamp(6.0, 36.0) as usize {
                let fill = ["#ff4d6d", "#ffd23f", "#3bceac", "#4d96ff", "#b15cff", "#ff8c42"][i % 6];
                out.on_top.push_str(&format!(
                    "<g class=\"{c}\" style=\"--dx:{}px;--r:{}deg;{};animation-duration:{}\"><rect class=\"{f}\" x=\"{}\" y=\"-7\" width=\"{}\" height=\"{}\" fill=\"{fill}\" style=\"{}\"/></g>",
                    num(r(-6.0, 6.0)), num(r(-400.0, 400.0)), delay(2.8), d(r(2.2, 3.4)),
                    num(r(1.0, w - 3.0)), num(r(1.6, 2.4)), num(r(2.6, 3.6)), delay(0.7)
                ));
            }
        }
        Anim::Disco => {
            let (s, b) = (class("ds"), class("dk"));
            out.anim(&s, &format!("0%,100%{{transform:translateX(0)}}50%{{transform:translateX({}px)}}", num(w)),
                &format!("animation:{s} {} ease-in-out infinite", d(3.2)));
            out.anim(&b, "0%,100%{opacity:0;transform:scale(.4)}50%{opacity:1;transform:scale(1)}", &format!("{BOX}animation:{b} {} ease-in-out infinite", d(0.9)));
            // colored spots of light, each sweeping across from its own start
            for (i, col) in ["#ff2fb0", "#22d3ff", "#ffe600", "#5dff3a", "#a64dff"].iter().enumerate() {
                out.inside.push_str(&format!(
                    "<circle class=\"{s}\" cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{col}\" opacity=\".55\" style=\"mix-blend-mode:screen;animation-delay:-{}\"/>",
                    num(-w / 2.0 + w * i as f64 / 5.0), num(h * r(0.25, 0.75)), num(h * 0.3), d(0.64 * i as f64)
                ));
            }
            // the ball: a string, mirrored tiles, and glints that pop
            let cx = w / 2.0;
            out.defs.push_str(&format!(
                "<radialGradient id=\"dg{id}\" cx=\".35\" cy=\".35\"><stop offset=\"0\" stop-color=\"#ffffff\"/><stop offset=\".5\" stop-color=\"#c7ccd6\"/><stop offset=\"1\" stop-color=\"#5d6470\"/></radialGradient>"
            ));
            let mut tiles = String::new();
            for row in 0..4 {
                for col in 0..4 {
                    let shade = if (row + col) % 2 == 0 { "#ffffff" } else { "#7a828f" };
                    tiles.push_str(&format!(
                        "<rect x=\"{}\" y=\"{}\" width=\"1.6\" height=\"1.6\" fill=\"{shade}\" opacity=\".45\"/>",
                        num(cx - 3.6 + col as f64 * 1.9), num(-8.6 + row as f64 * 1.9)
                    ));
                }
            }
            out.on_top.push_str(&format!(
                "<path d=\"M{cx},-12 V-9\" stroke=\"#8b929c\" stroke-width=\".6\"/><circle cx=\"{cx}\" cy=\"-5\" r=\"4.4\" fill=\"url(#dg{id})\"/>{tiles}"
            ));
            for (dx, dy, k) in [(-3.0, -7.0, 0.0), (2.6, -4.0, 0.33), (-0.6, -2.0, 0.66)] {
                out.on_top.push_str(&format!(
                    "<path class=\"{b}\" d=\"M{},{} l.5,1.3 1.3,.5 -1.3,.5 -.5,1.3 -.5,-1.3 -1.3,-.5 1.3,-.5z\" fill=\"#fff\" style=\"animation-delay:-{}\"/>",
                    num(cx + dx), num(dy - 1.8), d(0.9 * k)
                ));
            }
        }
        Anim::Shades => {
            let c = class("sg");
            // drop in with a bounce, sit, lift off; starts sitting, so a still frame wears them
            out.anim(&c, "0%{transform:translateY(-14px);opacity:0}12%{transform:translateY(0);opacity:1}80%{transform:translateY(0);opacity:1}92%,100%{transform:translateY(-14px);opacity:0}",
                &format!("animation:{c} {} cubic-bezier(.3,1.4,.6,1) -{} infinite", d(5.0), d(2.0)));
            const GLASSES: [&str; 4] = ["XXXXXXXXXXXXXXX", ".XWXXX.X.XWXXX.", ".XXWXX...XXWXX.", "..XXX.....XXX.."];
            // a pixel is a twelfth of the badge's height, so they fit every style
            let k = (h / 12.0).max(1.0);
            let x0 = (g.msg_cx - 7.5 * k).round();
            let mut px = String::new();
            for (y, row) in GLASSES.iter().enumerate() {
                for (x, ch) in row.chars().enumerate() {
                    let fill = match ch {
                        'X' => "#000",
                        'W' => "#fff",
                        _ => continue,
                    };
                    px.push_str(&format!(
                        "<rect x=\"{}\" y=\"{}\" width=\"{k}\" height=\"{k}\" fill=\"{fill}\"/>",
                        num(x0 + x as f64 * k), num((y as f64 - 1.5) * k)
                    ));
                }
            }
            out.on_top.push_str(&format!("<g class=\"{c}\" shape-rendering=\"crispEdges\">{px}</g>"));
        }
        Anim::Orbit => {
            let (ox, oy, front, back) = (class("ox"), class("oy"), class("of"), class("ob"));
            let (a, b) = (w / 2.0 + 4.0, h / 2.0 + 4.0);
            let len = d(3.0);
            let ease = "cubic-bezier(.37,0,.63,1)";
            // x and y swing a quarter turn apart, which makes an ellipse
            out.anim(&ox, &format!("0%,100%{{transform:translateX(-{a}px)}}50%{{transform:translateX({a}px)}}", a = num(a)), &format!("animation:{ox} {len} {ease} infinite"));
            out.anim(&oy, &format!("0%,100%{{transform:translateY(-{b}px)}}50%{{transform:translateY({b}px)}}", b = num(b)), &format!("animation:{oy} {len} {ease} -{} infinite", d(0.75)));
            // the half of the orbit nearer to us is drawn in front of the badge
            out.anim(&front, "0%,49.9%{opacity:1}50%,100%{opacity:0}", &format!("animation:{front} {len} step-end infinite"));
            out.anim(&back, "0%,49.9%{opacity:0}50%,100%{opacity:1}", &format!("animation:{back} {len} step-end infinite"));
            let moon = |c: &str| format!(
                "<g class=\"{ox}\"><g class=\"{oy}\"><g class=\"{c}\"><circle cx=\"{}\" cy=\"{}\" r=\"3.2\" fill=\"#ffe9a8\" opacity=\".35\"/><circle cx=\"{0}\" cy=\"{1}\" r=\"2\" fill=\"#ffe066\"/><circle cx=\"{}\" cy=\"{}\" r=\".6\" fill=\"#e0b83a\"/></g></g></g>",
                num(w / 2.0), num(h / 2.0), num(w / 2.0 + 0.5), num(h / 2.0 - 0.4)
            );
            out.behind.push_str(&moon(&back));
            out.on_top.push_str(&moon(&front));
        }
        Anim::Crt => {
            let (roll, fl) = (class("cr"), class("cl"));
            out.anim(&roll, &format!("from{{transform:translateY(-6px)}}to{{transform:translateY({}px)}}", h + 2.0), &format!("animation:{roll} {} linear infinite", d(2.6)));
            out.anim(&fl, "0%,100%{opacity:1}7%{opacity:.86}9%{opacity:1}52%{opacity:.93}54%{opacity:1}", &format!("animation:{fl} {} steps(1) infinite", d(3.0)));
            out.defs.push_str(&format!(
                "<pattern id=\"cp{id}\" width=\"4\" height=\"2\" patternUnits=\"userSpaceOnUse\"><rect width=\"4\" height=\"1\" fill=\"#000\" opacity=\".22\"/></pattern>\
<radialGradient id=\"cv{id}\" r=\".75\"><stop offset=\".55\" stop-opacity=\"0\"/><stop offset=\"1\" stop-opacity=\".45\"/></radialGradient>\
<linearGradient id=\"cb{id}\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\"0\"/><stop offset=\".5\" stop-color=\"#fff\" stop-opacity=\".22\"/><stop offset=\"1\" stop-color=\"#fff\" stop-opacity=\"0\"/></linearGradient>"
            ));
            out.inside.push_str(&format!(
                "<rect width=\"{w}\" height=\"{h}\" fill=\"url(#cp{id})\"/><rect class=\"{roll}\" width=\"{w}\" height=\"6\" fill=\"url(#cb{id})\"/><rect width=\"{w}\" height=\"{h}\" fill=\"url(#cv{id})\"/>"
            ));
            out.wraps.push(format!("<g class=\"{fl}\">"));
        }
        Anim::Aura => {
            let (c, p) = (class("au"), class("ap"));
            out.anim(&c, &format!("0%{{transform:translateY(0) scale(1);opacity:0}}20%{{opacity:1}}100%{{transform:translateY(-{}px) scale(.4);opacity:0}}", num(h / 2.0 + 12.0)),
                &format!("{BOX}animation:{c} {} ease-out infinite", d(1.8)));
            out.anim(&p, "0%,100%{opacity:.35}50%{opacity:.7}", &format!("animation:{p} {} ease-in-out infinite", d(2.4)));
            out.defs.push_str(&format!("<filter id=\"av{id}\" x=\"-50%\" y=\"-50%\" width=\"200%\" height=\"200%\"><feGaussianBlur stdDeviation=\"1.1\"/></filter>"));
            // a soft glow hugging the badge, and wisps rising from behind it
            out.behind.push_str(&format!(
                "<rect class=\"{p}\" x=\"-2\" y=\"-2\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"#a855f7\" filter=\"url(#av{id})\"/>",
                w + 4.0, h + 4.0, num(g.rx + 2.0)
            ));
            for i in 0..(w / 6.0).clamp(6.0, 40.0) as usize {
                let fill = ["#c084fc", "#a855f7", "#e9d5ff", "#7c3aed"][i % 4];
                out.behind.push_str(&format!(
                    "<ellipse class=\"{c}\" cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{fill}\" filter=\"url(#av{id})\" style=\"{};animation-duration:{}\"/>",
                    num(r(1.0, w - 1.0)), num(h * 0.4), num(r(2.4, 3.8)), num(r(4.0, 6.5)), delay(1.8), d(r(1.4, 2.2))
                ));
            }
        }
        // ------------------------------------------------------------ animated emoji
        Anim::Rocket | Anim::Heart | Anim::Party | Anim::Eyes | Anim::Skull | Anim::Twinkle | Anim::Zap | Anim::Money => {
            let x = g.slot(a);
            let size = num(h * 0.55);
            let (cx, cy) = (x + 7.0, h * 0.5);
            let c = class(&format!("e{}", &a.name()[..2]));
            let (glyph, frames, rule) = match a {
                Anim::Rocket => ("🚀",
                    "0%,30%,100%{transform:translate(0,0)}34%,42%{transform:translate(-.4px,.3px)}38%,46%{transform:translate(.4px,-.3px)}60%{transform:translate(2px,-3px)}72%{transform:translate(0,0)}",
                    format!("animation:{c} {} ease-in-out infinite", d(2.4))),
                Anim::Heart => ("❤️",
                    "0%,45%,100%{transform:scale(1)}12%{transform:scale(1.25)}22%{transform:scale(1)}32%{transform:scale(1.16)}",
                    format!("{BOX}animation:{c} {} ease-out infinite", d(1.2))),
                Anim::Party => ("🎉",
                    "0%,60%,100%{transform:rotate(0)}10%{transform:rotate(-14deg)}18%{transform:rotate(8deg)}26%{transform:rotate(0)}",
                    format!("{BOX}animation:{c} {} ease-out infinite", d(1.8))),
                Anim::Eyes => ("👀",
                    "0%,30%,90%,100%{transform:translateX(0)}36%,55%{transform:translateX(-1.4px)}61%,84%{transform:translateX(1.4px)}",
                    format!("animation:{c} {} ease-in-out infinite", d(3.0))),
                Anim::Skull => ("💀",
                    "0%,50%,100%{transform:rotate(0) translateY(0)}8%,24%,40%{transform:rotate(-10deg) translateY(-.6px)}16%,32%{transform:rotate(10deg) translateY(0)}",
                    format!("{BOX_BASE}animation:{c} {} ease-in-out infinite", d(1.6))),
                Anim::Twinkle => ("✨",
                    "0%,100%{transform:scale(.8) rotate(0);opacity:.75}50%{transform:scale(1.15) rotate(18deg);opacity:1}",
                    format!("{BOX}animation:{c} {} ease-in-out infinite", d(1.4))),
                Anim::Zap => ("⚡",
                    "0%,44%,50%,56%,100%{opacity:1}47%,53%{opacity:.15}",
                    format!("animation:{c} {} steps(1) infinite", d(2.0))),
                _ => ("💸",
                    "0%,35%{transform:translate(0,0);opacity:1}65%{transform:translate(4px,-4px);opacity:0}66%{transform:translate(-3px,2px);opacity:0}82%,100%{transform:translate(0,0);opacity:1}",
                    format!("animation:{c} {} ease-in-out infinite", d(2.6))),
            };
            out.anim(&c, frames, &rule);
            out.on_top.push_str(&format!(
                "<text class=\"{c}\" x=\"{}\" y=\"{}\" font-size=\"{size}\">{glyph}</text>", num(x + 2.0), num(h * 0.72)
            ));
            // a few extras: exhaust for the rocket, confetti for the party popper
            if a == Anim::Rocket {
                let p = class("erp");
                out.anim(&p, "0%,30%{transform:translate(0,0) scale(.3);opacity:0}38%{opacity:.8}60%,100%{transform:translate(-4px,4px) scale(1.4);opacity:0}",
                    &format!("{BOX}animation:{p} {} ease-out infinite", d(2.4)));
                for k in 0..2 {
                    out.on_top.push_str(&format!(
                        "<circle class=\"{p}\" cx=\"{}\" cy=\"{}\" r=\"1.3\" fill=\"#c9d1d9\" style=\"animation-delay:-{}\"/>",
                        num(cx - 4.0), num(cy + 4.0), d(0.15 * k as f64)
                    ));
                }
            }
            if a == Anim::Party {
                let p = class("epc");
                out.anim(&p, "0%,6%{transform:translate(0,0);opacity:0}10%{opacity:1}40%,100%{transform:translate(var(--dx),var(--dy));opacity:0}",
                    &format!("{BOX}animation:{p} {} ease-out infinite", d(1.8)));
                for (k, (dx, dy, col)) in [(3.0, -6.0, "#ff4d6d"), (6.0, -3.0, "#ffd23f"), (1.0, -7.0, "#3bceac"), (5.0, -6.5, "#4d96ff"), (7.0, -1.0, "#b15cff")].iter().enumerate() {
                    out.on_top.push_str(&format!(
                        "<rect class=\"{p}\" x=\"{}\" y=\"{}\" width=\"1.2\" height=\"1.8\" fill=\"{col}\" style=\"--dx:{dx}px;--dy:{dy}px;animation-delay:-{}\"/>",
                        num(cx + 3.0), num(cy - 3.0), d(0.03 * k as f64)
                    ));
                }
            }
        }
        _ => {}
    }
}

/// A whole-badge animation: one class on a wrapper group.
fn wrap(out: &mut Layers, c: &str, frames: &str, easing: &str, len: String) {
    out.anim(
        c,
        frames,
        &format!("{BOX}animation:{c} {len} {easing} infinite"),
    );
    out.wraps.push(format!("<g class=\"{c}\">"));
}

/// A clip path covering the message side of the badge.
fn message_clip(cid: &str, g: &Geo) -> String {
    format!(
        "<clipPath id=\"{cid}\"><rect x=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>",
        g.lw, g.mw, g.h
    )
}
