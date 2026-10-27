//! SVG badge renderer, used by both the server and the browser (wasm).
//!
//! Badges without animations must stay byte-for-byte what they have always
//! been: `tests/golden.json` pins the exact output of existing badge URLs.
//! Animated badges are a separate code path (see [`Anim`]).

use crate::{effects, logos};

pub const STYLES: [&str; 4] = ["flat", "flat-square", "for-the-badge", "pill"];

/// The current rendering version, written into new links as `/badge/v1/...`.
///
/// A versioned link must draw the same badge forever, so released output never
/// changes. To change how an existing badge looks: bump this, branch on
/// [`BadgeOpts::render_version`] so only links with the new version get the new
/// output, and keep every older version's frozen tests (`tests/golden.json`,
/// `tests/frozen_v1.txt`) passing untouched. Purely additive changes (a new
/// animation, a new option) don't need a new version, since no existing link
/// can use them. Links without a version mean "the newest" and follow along.
pub const VERSION: u16 = 1;

/// Badge animations. Any combination can be stacked: each one moves its own
/// layer of the badge (or a different property), so they never cancel out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Anim {
    /// A light sweep across the whole badge.
    Shine,
    /// The message side glows on and off.
    Pulse,
    /// The message color drifts to a neighbouring hue and back.
    Gradient,
    /// A blinking dot before the message, like "● live".
    Blink,
    /// The message types itself out, letter by letter.
    Typing,
    /// The whole badge does a small bounce now and then.
    Bounce,
    /// A rainbow flows across the whole badge (the text turns white).
    Rainbow,
    /// Two rows of flames flicker along the top edge and embers float up.
    Fire,
    /// Little stars twinkle on the badge.
    Sparkle,
    /// A soft neon glow in the message color breathes around the badge.
    Glow,
    /// The badge floats gently up and down.
    Float,
    /// The badge shakes now and then, like a notification.
    Shake,
    /// The message scrolls through, like a news ticker.
    Marquee,
    /// Fire climbs up from under the badge and along both sides.
    Engulf,
    /// The message itself burns, on a charred background.
    Burning,
    /// The badge wobbles like hot air, with a warm glow underneath.
    Haze,
    /// 8-bit flames along the top edge.
    PixelFire,
    /// A dashed line of fire runs around the edge.
    FireLine,
    /// A flame burns at the start of the badge, like an animated emoji.
    Torch,
    /// The badge burns away from the bottom up, then fades back in.
    Burnout,
    /// The message background turns into rising fire.
    Lava,
    /// Ghostly green-teal flames rise from the top edge.
    SoulFire,
    /// The message splits into cyan and magenta copies that jitter now and then.
    Glitch,
    /// The letters of the message ride a wave, one after another.
    Wave,
    /// Scrambled symbols resolve into the message, like a hacker movie.
    Decode,
    /// A text cursor blinks after the message.
    Caret,
    /// The message drops in like a slot machine reel, then rolls away.
    Slot,
    /// The message outline draws itself, then fills in.
    Handwriting,
    /// A line draws itself under the message, then slides away.
    Underline,
    /// Neon tubes that hum and flicker on a dark background.
    Neon,
    /// Three dots bounce after the message.
    Dots,
    /// The badge hangs from a nail on two strings and swings.
    Swing,
    /// Squash and stretch, like the badge is made of jelly.
    Jelly,
    /// A stretchy twang sideways, then it snaps back.
    Rubber,
    /// A shrink, a wiggle and a grow.
    Tada,
    /// The badge flips over like a coin now and then.
    Flip,
    /// A quick pop with overshoot.
    Pop,
    /// The badge lifts off the page over a shrinking shadow.
    Lift,
    /// The badge zooms in from the left, sits, then leaves to the right.
    Slide,
    /// The badge drifts and fades in and out.
    Ghost,
    /// The badge sways and leaves fading copies behind it.
    Echo,
    /// Lub-dub, with an ECG blip running through the message.
    Heartbeat,
    /// Green digits rain down behind the message on a black screen.
    Matrix,
    /// A thin bar fills along the bottom, then restarts.
    Progress,
    /// Diagonal stripes slide across the message, like a running build.
    Barber,
    /// The message side turns to gold that catches the light.
    Gold,
    /// A pastel rainbow sheen glides across, like a holographic sticker.
    Holo,
    /// Soft green and violet lights drift behind the message.
    Aurora,
    /// Stars twinkle on a midnight blue message, with a shooting star.
    Night,
    /// Two layers of waves roll along the bottom.
    Ocean,
    /// Little music bars bounce before the message.
    Equalizer,
    /// A small spinner before the message.
    Spinner,
    /// A dot before the message sends out rings.
    Radar,
    /// Outlines of the badge ripple outwards.
    Ripple,
    /// A bright spark races around the edge.
    Trace,
    /// A dashed selection outline marches around the badge.
    Ants,
    /// A rainbow border spins around the badge.
    Rgb,
    /// Lightning crackles around the badge and flashes it.
    Electric,
    /// Snow falls past a badge wearing a cap of snow.
    Snow,
    /// Little hearts float up from the badge.
    Hearts,
    /// Emoji tumble down over the badge (its own emoji, if it has one).
    EmojiRain,
    /// A cat pokes its head over the top now and then.
    Cat,
    /// A hand waves hello at the start of the badge.
    Hello,
    /// A pixel space invader marches along the top.
    Invader,
    /// Confetti flutters down over the badge.
    Confetti,
    /// A disco ball hangs over the badge and colored lights sweep across it.
    Disco,
    /// Pixel sunglasses drop onto the badge. Deal with it.
    Shades,
    /// A little moon orbits the badge, passing behind it and in front.
    Orbit,
    /// An old CRT screen: scanlines, a rolling bar and a flicker.
    Crt,
    /// A violet aura rises from behind the badge.
    Aura,
    /// A rocket shakes, lifts off a little and puffs exhaust at the start of the badge.
    Rocket,
    /// A heart beats at the start of the badge.
    Heart,
    /// A party popper pops confetti at the start of the badge.
    Party,
    /// Eyes glance left and right at the start of the badge.
    Eyes,
    /// A skull laughs itself silly at the start of the badge.
    Skull,
    /// Sparkles twinkle at the start of the badge.
    Twinkle,
    /// A lightning bolt flickers at the start of the badge.
    Zap,
    /// Money flies away and comes back at the start of the badge.
    Money,
}

impl Anim {
    /// Every animation, in the canonical order used in URLs. New ones go at the
    /// end, so links that already exist keep their exact output.
    pub const ALL: [Anim; 78] = [
        Anim::Shine,
        Anim::Pulse,
        Anim::Gradient,
        Anim::Blink,
        Anim::Typing,
        Anim::Bounce,
        Anim::Rainbow,
        Anim::Fire,
        Anim::Sparkle,
        Anim::Glow,
        Anim::Float,
        Anim::Shake,
        Anim::Marquee,
        Anim::Engulf,
        Anim::Burning,
        Anim::Haze,
        Anim::PixelFire,
        Anim::FireLine,
        Anim::Torch,
        Anim::Burnout,
        Anim::Lava,
        Anim::SoulFire,
        Anim::Glitch,
        Anim::Wave,
        Anim::Decode,
        Anim::Caret,
        Anim::Slot,
        Anim::Handwriting,
        Anim::Underline,
        Anim::Neon,
        Anim::Dots,
        Anim::Swing,
        Anim::Jelly,
        Anim::Rubber,
        Anim::Tada,
        Anim::Flip,
        Anim::Pop,
        Anim::Lift,
        Anim::Slide,
        Anim::Ghost,
        Anim::Echo,
        Anim::Heartbeat,
        Anim::Matrix,
        Anim::Progress,
        Anim::Barber,
        Anim::Gold,
        Anim::Holo,
        Anim::Aurora,
        Anim::Night,
        Anim::Ocean,
        Anim::Equalizer,
        Anim::Spinner,
        Anim::Radar,
        Anim::Ripple,
        Anim::Trace,
        Anim::Ants,
        Anim::Rgb,
        Anim::Electric,
        Anim::Snow,
        Anim::Hearts,
        Anim::EmojiRain,
        Anim::Cat,
        Anim::Hello,
        Anim::Invader,
        Anim::Confetti,
        Anim::Disco,
        Anim::Shades,
        Anim::Orbit,
        Anim::Crt,
        Anim::Aura,
        Anim::Rocket,
        Anim::Heart,
        Anim::Party,
        Anim::Eyes,
        Anim::Skull,
        Anim::Twinkle,
        Anim::Zap,
        Anim::Money,
    ];

    /// The name used in URLs (`?anim=shine,blink`).
    pub fn name(self) -> &'static str {
        match self {
            Anim::Shine => "shine",
            Anim::Pulse => "pulse",
            Anim::Gradient => "gradient",
            Anim::Blink => "blink",
            Anim::Typing => "typing",
            Anim::Bounce => "bounce",
            Anim::Rainbow => "rainbow",
            Anim::Fire => "fire",
            Anim::Sparkle => "sparkle",
            Anim::Glow => "glow",
            Anim::Float => "float",
            Anim::Shake => "shake",
            Anim::Marquee => "marquee",
            Anim::Engulf => "engulf",
            Anim::Burning => "burning",
            Anim::Haze => "haze",
            Anim::PixelFire => "pixelfire",
            Anim::FireLine => "fireline",
            Anim::Torch => "torch",
            Anim::Burnout => "burnout",
            Anim::Lava => "lava",
            Anim::SoulFire => "soulfire",
            Anim::Glitch => "glitch",
            Anim::Wave => "wave",
            Anim::Decode => "decode",
            Anim::Caret => "caret",
            Anim::Slot => "slot",
            Anim::Handwriting => "handwriting",
            Anim::Underline => "underline",
            Anim::Neon => "neon",
            Anim::Dots => "dots",
            Anim::Swing => "swing",
            Anim::Jelly => "jelly",
            Anim::Rubber => "rubber",
            Anim::Tada => "tada",
            Anim::Flip => "flip",
            Anim::Pop => "pop",
            Anim::Lift => "lift",
            Anim::Slide => "slide",
            Anim::Ghost => "ghost",
            Anim::Echo => "echo",
            Anim::Heartbeat => "heartbeat",
            Anim::Matrix => "matrix",
            Anim::Progress => "progress",
            Anim::Barber => "barber",
            Anim::Gold => "gold",
            Anim::Holo => "holo",
            Anim::Aurora => "aurora",
            Anim::Night => "night",
            Anim::Ocean => "ocean",
            Anim::Equalizer => "equalizer",
            Anim::Spinner => "spinner",
            Anim::Radar => "radar",
            Anim::Ripple => "ripple",
            Anim::Trace => "trace",
            Anim::Ants => "ants",
            Anim::Rgb => "rgb",
            Anim::Electric => "electric",
            Anim::Snow => "snow",
            Anim::Hearts => "hearts",
            Anim::EmojiRain => "emojirain",
            Anim::Cat => "cat",
            Anim::Hello => "hello",
            Anim::Invader => "invader",
            Anim::Confetti => "confetti",
            Anim::Disco => "disco",
            Anim::Shades => "shades",
            Anim::Orbit => "orbit",
            Anim::Crt => "crt",
            Anim::Aura => "aura",
            Anim::Rocket => "rocket",
            Anim::Heart => "heart",
            Anim::Party => "party",
            Anim::Eyes => "eyes",
            Anim::Skull => "skull",
            Anim::Twinkle => "twinkle",
            Anim::Zap => "zap",
            Anim::Money => "money",
        }
    }

    pub fn from_name(name: &str) -> Option<Anim> {
        let name = name.trim();
        Anim::ALL
            .into_iter()
            .find(|a| a.name().eq_ignore_ascii_case(name))
    }

    /// A short description for the builder.
    pub fn describe(self) -> &'static str {
        match self {
            Anim::Shine => "light sweep",
            Anim::Pulse => "glowing message",
            Anim::Gradient => "shifting color",
            Anim::Blink => "blinking dot",
            Anim::Typing => "types itself out",
            Anim::Bounce => "little bounce",
            Anim::Rainbow => "rainbow colors",
            Anim::Fire => "on fire",
            Anim::Sparkle => "twinkling stars",
            Anim::Glow => "neon glow",
            Anim::Float => "floats around",
            Anim::Shake => "shakes",
            Anim::Marquee => "scrolling text",
            Anim::Engulf => "engulfed in fire",
            Anim::Burning => "burning text",
            Anim::Haze => "heat haze",
            Anim::PixelFire => "8-bit fire",
            Anim::FireLine => "fire outline",
            Anim::Torch => "fire torch",
            Anim::Burnout => "burns away",
            Anim::Lava => "lava background",
            Anim::SoulFire => "green soul fire",
            Anim::Glitch => "glitchy RGB split",
            Anim::Wave => "letters ride a wave",
            Anim::Decode => "decodes itself",
            Anim::Caret => "blinking cursor",
            Anim::Slot => "slot machine reel",
            Anim::Handwriting => "writes itself",
            Anim::Underline => "underline draws",
            Anim::Neon => "neon sign",
            Anim::Dots => "loading dots",
            Anim::Swing => "hangs and swings",
            Anim::Jelly => "jelly wobble",
            Anim::Rubber => "rubber band",
            Anim::Tada => "tada!",
            Anim::Flip => "coin flip",
            Anim::Pop => "pops",
            Anim::Lift => "lifts off",
            Anim::Slide => "slides in and out",
            Anim::Ghost => "fades like a ghost",
            Anim::Echo => "motion trail",
            Anim::Heartbeat => "heartbeat",
            Anim::Matrix => "matrix rain",
            Anim::Progress => "progress bar",
            Anim::Barber => "moving stripes",
            Anim::Gold => "polished gold",
            Anim::Holo => "holographic",
            Anim::Aurora => "northern lights",
            Anim::Night => "starry night",
            Anim::Ocean => "ocean waves",
            Anim::Equalizer => "music bars",
            Anim::Spinner => "spinner",
            Anim::Radar => "radar ping",
            Anim::Ripple => "ripples out",
            Anim::Trace => "edge spark",
            Anim::Ants => "marching ants",
            Anim::Rgb => "RGB border",
            Anim::Electric => "lightning",
            Anim::Snow => "snowfall",
            Anim::Hearts => "floating hearts",
            Anim::EmojiRain => "emoji rain",
            Anim::Cat => "peeking cat",
            Anim::Hello => "waving hand",
            Anim::Invader => "space invader",
            Anim::Confetti => "confetti",
            Anim::Disco => "disco ball",
            Anim::Shades => "deal with it",
            Anim::Orbit => "a moon orbits",
            Anim::Crt => "old CRT screen",
            Anim::Aura => "rising aura",
            Anim::Rocket => "launching rocket",
            Anim::Heart => "beating heart",
            Anim::Party => "party popper",
            Anim::Eyes => "shifty eyes",
            Anim::Skull => "laughing skull",
            Anim::Twinkle => "twinkling sparkles",
            Anim::Zap => "flickering bolt",
            Anim::Money => "flying money",
        }
    }

    /// The heading this animation is listed under in the builder (see [`Anim::GROUPS`]).
    pub fn group(self) -> &'static str {
        use Anim::*;
        match self {
            Typing | Marquee | Glitch | Wave | Decode | Caret | Slot | Handwriting | Underline
            | Neon | Dots => "Text",
            Bounce | Float | Shake | Swing | Jelly | Rubber | Tada | Flip | Pop | Lift | Slide
            | Ghost | Echo | Heartbeat => "Movement",
            Shine | Pulse | Gradient | Rainbow | Glow | Gold | Holo | Aurora | Night | Ocean
            | Matrix | Disco | Crt => "Color and light",
            Blink | Progress | Barber | Equalizer | Spinner | Radar => "Status",
            Ripple | Trace | Ants | Rgb | Electric | Orbit | Aura => "Around the edge",
            Sparkle | Snow | Hearts | EmojiRain | Confetti => "Particles",
            Cat | Invader | Shades => "Characters",
            Torch | Hello | Rocket | Heart | Party | Eyes | Skull | Twinkle | Zap | Money => {
                "Emoji"
            }
            Fire | Engulf | Burning | Haze | PixelFire | FireLine | Burnout | Lava | SoulFire => {
                "Fire"
            }
        }
    }

    /// Builder headings, in the order they're shown.
    pub const GROUPS: [&'static str; 9] = [
        "Text",
        "Movement",
        "Color and light",
        "Status",
        "Around the edge",
        "Particles",
        "Characters",
        "Emoji",
        "Fire",
    ];

    /// Width of the slot this animation takes in the badge, if any (see `render`).
    fn slot_width(self) -> f64 {
        match self {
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
        }
    }

    /// Space this animation needs around the badge: (each side, top, bottom).
    fn room(self) -> (f64, f64, f64) {
        match self {
            Anim::Glow | Anim::Float | Anim::Shake => (MARGIN, MARGIN, MARGIN),
            Anim::Fire | Anim::PixelFire => (0.0, 16.0, 0.0),
            Anim::Engulf => (10.0, 24.0, 5.0),
            Anim::SoulFire => (6.0, 26.0, 2.0),
            Anim::Burning => (0.0, 8.0, 0.0),
            Anim::Haze => (5.0, 4.0, 8.0),
            Anim::FireLine => (5.0, 5.0, 5.0),
            Anim::Torch => (0.0, 2.0, 0.0),
            Anim::Swing => (10.0, 11.0, 8.0),
            Anim::Jelly => (8.0, 3.0, 3.0),
            Anim::Rubber => (12.0, 3.0, 3.0),
            Anim::Tada => (8.0, 7.0, 7.0),
            Anim::Pop => (10.0, 3.0, 3.0),
            Anim::Lift => (0.0, 5.0, 6.0),
            Anim::Ghost => (0.0, 4.0, 1.0),
            Anim::Echo => (7.0, 0.0, 0.0),
            Anim::Heartbeat => (6.0, 2.0, 2.0),
            Anim::Wave => (0.0, 3.0, 1.0),
            Anim::Dots => (0.0, 2.0, 0.0),
            Anim::Ripple => (12.0, 10.0, 10.0),
            Anim::Trace => (4.0, 4.0, 4.0),
            Anim::Ants | Anim::Rgb => (3.0, 3.0, 3.0),
            Anim::Electric => (7.0, 7.0, 7.0),
            Anim::Snow => (0.0, 8.0, 6.0),
            Anim::Hearts => (0.0, 20.0, 0.0),
            Anim::EmojiRain => (0.0, 10.0, 8.0),
            Anim::Cat | Anim::Invader => (0.0, 11.0, 0.0),
            Anim::Confetti => (0.0, 8.0, 8.0),
            Anim::Disco => (0.0, 12.0, 0.0),
            Anim::Shades => (0.0, 4.0, 0.0),
            Anim::Orbit => (6.0, 6.0, 6.0),
            Anim::Aura => (6.0, 14.0, 3.0),
            Anim::Rocket => (0.0, 3.0, 0.0),
            Anim::Party => (0.0, 6.0, 0.0),
            Anim::Money => (0.0, 4.0, 0.0),
            _ => (0.0, 0.0, 0.0),
        }
    }
}

/// Allowed `size` multipliers, in hundredths (`?size=0.5` .. `?size=4`).
pub const SIZE_RANGE: (u16, u16) = (50, 400);
/// Allowed `speed` multipliers, in hundredths (`?speed=0.25` .. `?speed=4`).
pub const SPEED_RANGE: (u16, u16) = (25, 400);

/// `"1.5"` (or `"1.5x"`) -> `Some(150)`, clamped to `range`. `None` for 1× and
/// for anything that isn't a number, so a typo still gives a working badge.
pub fn parse_factor(s: &str, (lo, hi): (u16, u16)) -> Option<u16> {
    let v: f64 = s.trim().trim_end_matches(['x', 'X', '×']).parse().ok()?;
    if !v.is_finite() {
        return None;
    }
    let h = (v * 100.0).round().clamp(f64::from(lo), f64::from(hi)) as u16;
    (h != 100).then_some(h)
}

/// `150` -> `"1.5"`: the form used in URLs.
pub fn factor_to_param(hundredths: u16) -> String {
    num(f64::from(hundredths) / 100.0)
}

/// A number rounded to 2 decimals, without trailing zeros (`2`, `1.5`, `0.83`).
pub(crate) fn num(v: f64) -> String {
    format!("{}", (v * 100.0).round() / 100.0)
}

/// Parse `shine,blink`, `shine blink` or `shine+blink` into the canonical list:
/// known names only, no duplicates, in [`Anim::ALL`] order (so equal badges get
/// equal links and share a cache entry). Unknown names are ignored, so a typo
/// still gives a working badge.
pub fn parse_anims(s: &str) -> Vec<Anim> {
    let wanted: Vec<Anim> = s
        .split([',', ' ', '+'])
        .filter_map(Anim::from_name)
        .collect();
    Anim::ALL
        .into_iter()
        .filter(|a| wanted.contains(a))
        .collect()
}

/// `shine,blink`: the form used in URLs.
pub fn anims_to_param(anims: &[Anim]) -> String {
    Anim::ALL
        .into_iter()
        .filter(|a| anims.contains(a))
        .map(Anim::name)
        .collect::<Vec<_>>()
        .join(",")
}

const NAMED: &[(&str, &str)] = &[
    ("brightgreen", "#44cc11"),
    ("green", "#97ca00"),
    ("yellowgreen", "#a4a61d"),
    ("yellow", "#dfb317"),
    ("orange", "#fe7d37"),
    ("red", "#e05d44"),
    ("blue", "#007ec6"),
    ("lightgrey", "#9f9f9f"),
    ("lightgray", "#9f9f9f"),
    ("grey", "#555555"),
    ("gray", "#555555"),
    ("success", "#44cc11"),
    ("important", "#fe7d37"),
    ("critical", "#e05d44"),
    ("informational", "#007ec6"),
    ("inactive", "#9f9f9f"),
    ("purple", "#8250df"),
    ("pink", "#ec4899"),
    ("teal", "#14b8a6"),
    ("cyan", "#06b6d4"),
    ("indigo", "#6366f1"),
    ("black", "#111111"),
    ("white", "#ffffff"),
];

/// What a caller can ask for. Everything is optional; `message` is the only
/// field that makes a useful badge.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BadgeOpts {
    pub label: Option<String>,
    pub message: Option<String>,
    pub color: Option<String>,
    pub label_color: Option<String>,
    pub style: Option<String>,
    pub emoji: Option<String>,
    /// Empty = a still badge (the default).
    pub animations: Vec<Anim>,
    /// Size multiplier in hundredths (`150` = 1.5×, see [`SIZE_RANGE`]). `None` = normal size.
    pub size: Option<u16>,
    /// Animation speed in hundredths (`200` = twice as fast, see [`SPEED_RANGE`]). `None` = normal.
    pub speed: Option<u16>,
    /// Keep the image the size of the badge itself: whatever an animation draws
    /// outside it (flames, a glow, room to move) is cut off. Only matters when animated.
    pub compact: bool,
    /// The version in the link (`/badge/v1/...`). `None` means the newest.
    pub version: Option<u16>,
    /// A brand logo before the text (`?logo=rust`, see [`crate::logos`]).
    pub logo: Option<String>,
    /// The logo's color: hex, a color name, or `brand`. Default: the text color.
    pub logo_color: Option<String>,
}

impl BadgeOpts {
    /// The version to draw this badge with: the link's own, or the newest this
    /// renderer knows when the link has none or is from a newer one (better than a
    /// broken image).
    pub fn render_version(&self) -> u16 {
        self.version.map_or(VERSION, |v| v.clamp(1, VERSION))
    }
}

/// Hex (`#abc`, `abc`, `#aabbcc`) or a named color -> `#rrggbb`; otherwise `fallback`.
pub fn normalize_color(input: Option<&str>, fallback: &str) -> String {
    let Some(input) = input else {
        return fallback.to_string();
    };
    let c = input.trim().to_lowercase();
    if let Some((_, v)) = NAMED.iter().find(|(k, _)| *k == c) {
        return (*v).to_string();
    }
    let hex = c.strip_prefix('#').unwrap_or(&c);
    if (hex.len() == 3 || hex.len() == 6) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        let full: String = if hex.len() == 3 {
            hex.chars().flat_map(|ch| [ch, ch]).collect()
        } else {
            hex.to_string()
        };
        return format!("#{full}");
    }
    fallback.to_string()
}

/// True for anything `normalize_color` accepts (a hex color or a known name).
pub fn is_valid_color(input: &str) -> bool {
    !normalize_color(Some(input), "").is_empty()
}

/// Named colors offered as one-click presets in the builder.
pub const SWATCHES: [&str; 12] = [
    "brightgreen",
    "green",
    "yellow",
    "orange",
    "red",
    "blue",
    "purple",
    "pink",
    "teal",
    "indigo",
    "black",
    "lightgrey",
];

fn luminance(hex: &str) -> f64 {
    let n = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
    let lin = |v: u32| {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin((n >> 16) & 255) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255)
}

fn text_color_for(bg: &str) -> &'static str {
    if luminance(bg) > 0.4 {
        "#1b1f24"
    } else {
        "#ffffff"
    }
}

pub fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Approximate Verdana-ish glyph widths at 11px.
pub(crate) fn char_width(ch: char) -> f64 {
    if (ch as u32) > 0x2000 {
        return 11.0; // emoji / CJK: roughly one em
    }
    if "iljI.,:;'|!".contains(ch) {
        return 4.2;
    }
    if "ft()[]{}/\\-\"` ".contains(ch) {
        return if ch == ' ' { 3.8 } else { 5.4 };
    }
    if "mwMW@%&".contains(ch) {
        return 10.4;
    }
    if ch.is_ascii_uppercase() {
        return 7.6;
    }
    if ch.is_ascii_digit() {
        return 6.9;
    }
    6.5
}

fn text_width(s: &str, font: f64, bold: bool, letter_spacing: f64) -> f64 {
    let mut w = 0.0;
    for ch in s.chars() {
        w += char_width(ch) * (font / 11.0) * (if bold { 1.08 } else { 1.0 }) + letter_spacing;
    }
    w
}

/// djb2 over UTF-16 code units (what JS `charCodeAt` sees), in base 36.
fn hash(s: &str) -> String {
    let mut h: u32 = 5381;
    for unit in s.encode_utf16() {
        h = h
            .wrapping_shl(5)
            .wrapping_add(h)
            .wrapping_add(u32::from(unit));
    }
    if h == 0 {
        return "0".to_string();
    }
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut buf = Vec::new();
    while h > 0 {
        buf.push(digits[(h % 36) as usize]);
        h /= 36;
    }
    buf.reverse();
    String::from_utf8(buf).expect("base36 digits are ascii")
}

struct Cfg {
    h: f64,
    font: f64,
    pad: f64,
    rx: f64,
    shadow: bool,
    gradient: bool,
    upper: bool,
    bold: bool,
    ls: f64,
    y: f64,
}

fn cfg_for(style: &str) -> (&'static str, Cfg) {
    match style {
        "flat-square" => (
            "flat-square",
            Cfg {
                h: 20.0,
                font: 11.0,
                pad: 6.0,
                rx: 0.0,
                shadow: false,
                gradient: false,
                upper: false,
                bold: false,
                ls: 0.0,
                y: 14.0,
            },
        ),
        "pill" => (
            "pill",
            Cfg {
                h: 22.0,
                font: 11.0,
                pad: 10.0,
                rx: 11.0,
                shadow: true,
                gradient: true,
                upper: false,
                bold: false,
                ls: 0.0,
                y: 15.0,
            },
        ),
        "for-the-badge" => (
            "for-the-badge",
            Cfg {
                h: 28.0,
                font: 10.0,
                pad: 12.0,
                rx: 0.0,
                shadow: false,
                gradient: false,
                upper: true,
                bold: true,
                ls: 1.0,
                y: 18.0,
            },
        ),
        _ => (
            "flat",
            Cfg {
                h: 20.0,
                font: 11.0,
                pad: 6.0,
                rx: 3.0,
                shadow: true,
                gradient: true,
                upper: false,
                bold: false,
                ls: 0.0,
                y: 14.0,
            },
        ),
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

/// Render a badge to an SVG string.
pub fn render(opts: &BadgeOpts) -> String {
    let (style, cfg) = cfg_for(opts.style.as_deref().unwrap_or("flat"));

    let emoji = truncate(opts.emoji.as_deref().unwrap_or(""), 8);
    let mut label = truncate(opts.label.as_deref().unwrap_or(""), 60);
    let mut message = truncate(opts.message.as_deref().unwrap_or(""), 100);
    if !emoji.is_empty() {
        if !label.is_empty() {
            label = format!("{emoji} {label}");
        } else {
            message = format!("{emoji} {message}");
        }
    }
    if cfg.upper {
        label = label.to_uppercase();
        message = message.to_uppercase();
    }
    let color = normalize_color(opts.color.as_deref(), "#007ec6");
    let label_color = normalize_color(opts.label_color.as_deref(), "#555555");

    // canonical order, no duplicates, whatever the caller passed
    let anims: Vec<Anim> = Anim::ALL
        .into_iter()
        .filter(|a| opts.animations.contains(a))
        .collect();
    let has = |a: Anim| anims.contains(&a);
    // the blinking dot needs room before the message
    let dot = if has(Anim::Blink) { DOT_SPACE } else { 0.0 };
    // some animations take a slot of their own: at the very start of the badge (in the
    // label, or the message without one), before the message text, or after it
    let slots_in = |list: &[Anim]| -> f64 {
        list.iter()
            .filter(|a| has(**a))
            .map(|a| a.slot_width())
            .sum()
    };
    let lead = slots_in(&LEAD_SLOTS);
    let msg_lead = slots_in(&MSG_SLOTS);
    let tail = slots_in(&TAIL_SLOTS);

    let has_label = !label.is_empty();
    // a brand logo goes first in the label, or at the start of the message without one
    let logo = opts.logo.as_deref().and_then(logos::find);
    let logo_w = if logo.is_some() { LOGO_SPACE } else { 0.0 };
    let lw = if has_label {
        (text_width(&label, cfg.font, cfg.bold, cfg.ls) + cfg.pad * 2.0).round() + lead + logo_w
    } else {
        0.0
    };
    // where the message side's content (blinking dot, then text) starts
    let msg_x0 = if has_label { lw } else { lead + logo_w };
    let text_w = text_width(&message, cfg.font, cfg.bold, cfg.ls);
    let mw = (text_w + cfg.pad * 2.0).round() + dot + (msg_x0 - lw) + msg_lead + tail;
    let w = lw + mw;
    let h = cfg.h;

    let aria = escape_xml(&if has_label {
        format!("{label}: {message}")
    } else {
        message.clone()
    });
    let mut id_source = format!("{label}|{message}|{color}|{label_color}|{style}");
    if !anims.is_empty() {
        id_source.push('|');
        id_source.push_str(&anims_to_param(&anims));
    }
    // speed changes the CSS, so badges inlined on one page need their own ids for it
    let speed = opts
        .speed
        .map_or(100, |s| s.clamp(SPEED_RANGE.0, SPEED_RANGE.1));
    if !anims.is_empty() && speed != 100 {
        id_source.push_str(&format!("|speed={speed}"));
    }
    if !anims.is_empty() && opts.compact {
        id_source.push_str("|compact");
    }
    let id = hash(&id_source);
    // the rainbow is drawn over both sides, and white reads best on it
    // neon tubes in the message colour, unless it's too dark to glow
    let neon_color = if luminance(&color) < 0.15 {
        "#ff5ad8".to_string()
    } else {
        color.clone()
    };
    let (label_text, msg_text): (&str, &str) = if has(Anim::Rainbow) {
        ("#ffffff", "#ffffff")
    } else if has(Anim::Neon) {
        ("#5ff2ff", &neon_color)
    } else if has(Anim::Gold) {
        (text_color_for(&label_color), "#3b2400")
    } else if has(Anim::Matrix) {
        (text_color_for(&label_color), "#d9ffe0")
    } else if has(Anim::Lava) || has(Anim::Night) || has(Anim::Aurora) {
        // these cover the message side with something dark or fiery
        (text_color_for(&label_color), "#ffffff")
    } else {
        (text_color_for(&label_color), text_color_for(&color))
    };
    // `size` scales the whole drawing through a viewBox; without it the header is unchanged
    let size = opts
        .size
        .map(|s| s.clamp(SIZE_RANGE.0, SIZE_RANGE.1))
        .filter(|&s| s != 100);
    let dims = |w: f64, h: f64| match size {
        None => format!("width=\"{w}\" height=\"{h}\""),
        Some(s) => {
            let k = f64::from(s) / 100.0;
            format!(
                "width=\"{}\" height=\"{}\" viewBox=\"0 0 {w} {h}\"",
                num(w * k),
                num(h * k)
            )
        }
    };
    // durations for animations, adjusted for `speed`
    let dur = |base: f64| {
        if speed == 100 {
            format!("{base}s")
        } else {
            format!("{}s", num(base * 100.0 / f64::from(speed)))
        }
    };
    let weight = if cfg.bold {
        " font-weight=\"bold\""
    } else {
        ""
    };
    let spacing = if cfg.ls != 0.0 {
        format!(" letter-spacing=\"{}\"", cfg.ls)
    } else {
        String::new()
    };

    let shadow_for = |fill: &str| {
        if fill == "#ffffff" {
            "#010101"
        } else {
            "#ffffff"
        }
    };
    let text = |x: f64, s: &str, fill: &str, shadow_fill: &str| {
        let s = escape_xml(s);
        let shadow = if cfg.shadow {
            format!(
                "<text x=\"{x}\" y=\"{}\" fill=\"{shadow_fill}\" fill-opacity=\".25\">{s}</text>",
                cfg.y + 1.0
            )
        } else {
            String::new()
        };
        format!(
            "{shadow}<text x=\"{x}\" y=\"{}\" fill=\"{fill}\">{s}</text>",
            cfg.y
        )
    };

    let label_texts = if has_label {
        text(
            (lw + lead + logo_w) / 2.0,
            &label,
            label_text,
            shadow_for(label_text),
        )
    } else {
        String::new()
    };
    // the logo: 14px, centred vertically, in the text color unless asked otherwise
    let logo_el = logo.map_or(String::new(), |l| {
        let auto = if has_label { label_text } else { msg_text };
        let fill = match opts.logo_color.as_deref().map(str::trim) {
            Some(c) if c.eq_ignore_ascii_case("brand") => l.color.to_string(),
            c => normalize_color(c, auto),
        };
        format!(
            "<svg x=\"{}\" y=\"{}\" width=\"14\" height=\"14\" viewBox=\"0 0 24 24\"><path fill=\"{fill}\" d=\"{}\"/></svg>",
            lead + 5.0,
            (h - 14.0) / 2.0,
            l.path
        )
    });
    let msg_x = msg_x0 + msg_lead + dot;
    let msg_w = mw - (msg_x - lw) - tail;
    let msg_cx = msg_x + msg_w / 2.0;
    let message_texts = text(msg_cx, &message, msg_text, shadow_for(msg_text));

    let gradient = if cfg.gradient {
        format!("<linearGradient id=\"g{id}\" x2=\"0\" y2=\"100%\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\".18\"/><stop offset=\"1\" stop-opacity=\".12\"/></linearGradient>")
    } else {
        String::new()
    };
    let overlay = if cfg.gradient {
        format!("<rect width=\"{w}\" height=\"{h}\" fill=\"url(#g{id})\"/>")
    } else {
        String::new()
    };
    let label_rect = |fill: &str| {
        if has_label {
            format!("<rect width=\"{lw}\" height=\"{h}\" fill=\"{fill}\"/>")
        } else {
            String::new()
        }
    };
    let rx = cfg.rx;
    let font = cfg.font;
    let text_attrs = format!(
        "text-anchor=\"middle\" font-family=\"Verdana,Geneva,DejaVu Sans,sans-serif\" font-size=\"{font}\"{weight}{spacing} text-rendering=\"geometricPrecision\""
    );

    if anims.is_empty() {
        // The original, still badge. Do not change a byte of this: see tests/golden.json.
        return format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" {dims} role=\"img\" aria-label=\"{aria}\">\
<title>{aria}</title>{gradient}\
<clipPath id=\"c{id}\"><rect width=\"{w}\" height=\"{h}\" rx=\"{rx}\" fill=\"#fff\"/></clipPath>\
<g clip-path=\"url(#c{id})\">{}<rect x=\"{lw}\" width=\"{mw}\" height=\"{h}\" fill=\"{color}\"/>{overlay}</g>\
<g {text_attrs}>{label_texts}{message_texts}</g>{logo_el}\
</svg>",
            label_rect(&label_color),
            dims = dims(w, h),
        );
    }

    // ---- animated badge: every animation owns its own element, so all combinations stack
    let mut css = String::new();
    let mut animated = Vec::new(); // classes to freeze for prefers-reduced-motion
    let mut defs = String::new();

    let class = |name: &str| format!("{name}{id}");
    let attr = |on: bool, name: &str| {
        if on {
            format!(" class=\"{name}{id}\"")
        } else {
            String::new()
        }
    };

    // room around the badge for things that reach past its edges (none when compact:
    // the image is then exactly the badge, and anything outside it is cut off)
    let (side, top, bottom) = if opts.compact {
        (0.0, 0.0, 0.0)
    } else {
        anims
            .iter()
            .fold((0.0_f64, 0.0_f64, 0.0_f64), |(s, t, b), a| {
                let (s2, t2, b2) = a.room();
                (s.max(s2), t.max(t2), b.max(b2))
            })
    };
    // the whole drawing area, in badge coordinates
    let (area_x, area_y) = (-side, -top);
    let (area_w, area_h) = (w + 2.0 * side, h + top + bottom);

    // scattered things (flames, embers) come from a fixed sequence, so a link always draws the same badge
    let rng = std::cell::RefCell::new(Scatter(0x5eed));
    let rand = |lo: f64, hi: f64| rng.borrow_mut().range(lo, hi);
    let delay = |base: f64| format!("animation-delay:-{}", dur(base * rand(0.0, 1.0)));
    let ember_css = |e: &str| {
        format!(
            "@keyframes {e}{{0%{{transform:translate(0,0);opacity:0}}15%{{opacity:1}}100%{{transform:translate(var(--dx),var(--dy));opacity:0}}}}\
.{e}{{animation:{e} {} ease-out infinite}}",
            dur(1.8)
        )
    };
    let embers = |e: &str, n: usize, x0: f64, x1: f64, y: f64, rise: f64, color: &str| -> String {
        (0..n)
            .map(|_| {
                format!(
                    "<circle class=\"{e}\" cx=\"{}\" cy=\"{y}\" r=\"{}\" fill=\"{color}\" style=\"--dx:{}px;--dy:-{}px;{}\"/>",
                    num(rand(x0, x1)),
                    num(rand(0.8, 1.4)),
                    num(rand(-4.0, 4.0)),
                    num(rise * rand(0.7, 1.0)),
                    delay(1.8)
                )
            })
            .collect()
    };
    let flicker_css = |c: &str, base: f64| {
        format!(
            "@keyframes {c}{{0%{{transform:scale(1,1)}}33%{{transform:scale(.88,1.18)}}66%{{transform:scale(1.06,.86)}}100%{{transform:scale(.94,1.1)}}}}\
.{c}{{transform-box:fill-box;transform-origin:50% 100%;animation:{c} {} ease-in-out infinite alternate}}",
            dur(base)
        )
    };
    let blob_css = |c: &str| {
        format!(
            "@keyframes {c}{{0%{{transform:translateY(0) scale(1.1);opacity:0}}10%{{opacity:1}}100%{{transform:translateY(var(--rise)) scale(.25);opacity:0}}}}\
.{c}{{transform-box:fill-box;transform-origin:50% 100%;animation:{c} {} ease-in infinite}}",
            dur(1.4)
        )
    };
    // glowing blobs that rise through a turbulence filter tear into flame shapes
    let blobs = |c: &str, fill: &str, pts: &[(f64, f64)], size: (f64, f64), rise: f64| -> String {
        pts.iter()
            .map(|&(x, y)| {
                let r = rand(size.0, size.1);
                format!(
                    "<ellipse class=\"{c}\" cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"url(#{fill})\" style=\"--rise:-{}px;{}\"/>",
                    num(x),
                    num(y),
                    num(r),
                    num(r * 1.3),
                    num(rise * rand(0.75, 1.1)),
                    delay(1.4)
                )
            })
            .collect()
    };
    let turbulence = |fid: &str,
                      freq: &str,
                      scale: f64,
                      extra: &str,
                      (x, y, fw, fh): (f64, f64, f64, f64)| {
        format!(
            "<filter id=\"{fid}\" filterUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\">\
<feTurbulence type=\"fractalNoise\" baseFrequency=\"{freq}\" numOctaves=\"2\" seed=\"7\" result=\"n\">{extra}</feTurbulence>\
<feDisplacementMap in=\"SourceGraphic\" in2=\"n\" scale=\"{scale}\" xChannelSelector=\"R\" yChannelSelector=\"G\"/></filter>",
            num(x),
            num(y),
            num(fw),
            num(fh)
        )
    };
    let blur = |fid: &str, sd: f64| {
        format!(
            "<filter id=\"{fid}\" x=\"-50%\" y=\"-200%\" width=\"200%\" height=\"500%\"><feGaussianBlur stdDeviation=\"{sd}\"/></filter>"
        )
    };
    let area = (area_x - 8.0, area_y - 8.0, area_w + 16.0, area_h + 16.0);

    // extra layers: behind the badge, inside its clip (the message background), and on top
    let mut behind = String::new();
    let mut inside = String::new();
    let mut on_top = String::new();

    if has(Anim::Shine) {
        let sw = (w * 0.35).round().max(24.0);
        let c = class("s");
        css.push_str(&format!(
            "@keyframes {c}{{0%{{transform:translateX(0)}}55%,100%{{transform:translateX({}px)}}}}\
.{c}{{animation:{c} {} ease-in-out infinite}}",
            w + sw,
            dur(3.0)
        ));
        defs.push_str(&format!(
            "<linearGradient id=\"sg{id}\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\"0\"/><stop offset=\".5\" stop-color=\"#fff\" stop-opacity=\".55\"/><stop offset=\"1\" stop-color=\"#fff\" stop-opacity=\"0\"/></linearGradient>"
        ));
        animated.push(c);
    }
    if has(Anim::Pulse) {
        let c = class("p");
        css.push_str(&format!(
            "@keyframes {c}{{0%,100%{{opacity:0}}50%{{opacity:.3}}}}.{c}{{animation:{c} {} ease-in-out infinite}}",
            dur(2.0)
        ));
        animated.push(c);
    }
    if has(Anim::Gradient) {
        let c = class("gr");
        let other = shifted_color(&color);
        css.push_str(&format!(
            "@keyframes {c}{{from{{fill:{color}}}to{{fill:{other}}}}}.{c}{{animation:{c} {} ease-in-out infinite alternate}}",
            dur(2.5)
        ));
        animated.push(c);
    }
    if has(Anim::Blink) {
        let c = class("d");
        css.push_str(&format!(
            "@keyframes {c}{{0%,49%{{opacity:1}}50%,100%{{opacity:.15}}}}.{c}{{animation:{c} {} infinite}}",
            dur(1.2)
        ));
        animated.push(c);
    }
    if has(Anim::Typing) {
        let c = class("t");
        // one step per character, each as wide as that character really is, so no
        // letter is ever cut in half; then the whole message stays up for a while
        let chars: Vec<char> = message.chars().collect();
        let n = chars.len().max(1) as f64;
        let mut shown = msg_cx - text_w / 2.0 - lw;
        let mut frames = String::new();
        for (k, ch) in chars.iter().enumerate() {
            frames.push_str(&format!(
                "{}%{{transform:scaleX({})}}",
                num(55.0 * k as f64 / n),
                (shown / mw * 10_000.0).round() / 10_000.0
            ));
            shown +=
                char_width(*ch) * (cfg.font / 11.0) * if cfg.bold { 1.08 } else { 1.0 } + cfg.ls;
        }
        // start with the message fully typed, so a still frame (a thumbnail) isn't blank
        css.push_str(&format!(
            "@keyframes {c}{{{frames}55%,100%{{transform:scaleX(1)}}}}\
.{c}{{transform-box:fill-box;transform-origin:left;animation:{c} {} step-end -{} infinite}}",
            dur(4.0),
            dur(2.6)
        ));
        defs.push_str(&format!(
            "<clipPath id=\"tc{id}\"><rect class=\"{c}\" x=\"{lw}\" width=\"{mw}\" height=\"{h}\"/></clipPath>"
        ));
        animated.push(c);
    }
    if has(Anim::Bounce) {
        let c = class("b");
        css.push_str(&format!(
            "@keyframes {c}{{0%,70%,100%{{transform:scale(1)}}78%{{transform:scale(.9)}}86%{{transform:scale(1.02)}}93%{{transform:scale(.98)}}}}\
.{c}{{transform-box:fill-box;transform-origin:center;animation:{c} {} ease-in-out infinite}}",
            dur(2.5)
        ));
        animated.push(c);
    }
    if has(Anim::Rainbow) {
        let c = class("rb");
        css.push_str(&format!(
            "@keyframes {c}{{from{{transform:translateX(0)}}to{{transform:translateX(-{w}px)}}}}.{c}{{animation:{c} {} linear infinite}}",
            dur(4.0)
        ));
        // two turns of the color wheel over twice the badge width, so sliding by one width loops seamlessly
        let stops: String = (0..=12)
            .map(|k| {
                let hue = f64::from(k % 6) * 60.0;
                format!(
                    "<stop offset=\"{}\" stop-color=\"{}\"/>",
                    num(f64::from(k) / 12.0),
                    rgb_to_hex(from_hsl((hue, 0.85, 0.45)))
                )
            })
            .collect();
        defs.push_str(&format!(
            "<linearGradient id=\"rg{id}\">{stops}</linearGradient>"
        ));
        animated.push(c);
    }
    if has(Anim::Fire) {
        let c = class("f");
        let e = class("fe");
        css.push_str(&flicker_css(&c, 0.8));
        css.push_str(&ember_css(&e));
        // red at the base, yellow at the tips
        defs.push_str(&format!(
            "<linearGradient id=\"fg{id}\" x2=\"0\" y1=\"1\"><stop offset=\"0\" stop-color=\"#ff2a00\"/><stop offset=\".6\" stop-color=\"#ff7a00\"/><stop offset=\"1\" stop-color=\"#ffd000\"/></linearGradient>"
        ));
        // tall dark-red tongues behind, short bright ones in front; their bases tuck behind the badge
        let inset = rx.max(4.0);
        let row = |start: f64, tips: (f64, f64), half: f64, fill: &str| {
            let mut out = String::new();
            let mut x = inset + start;
            while x < w - inset + 1.0 {
                out.push_str(&format!(
                    "<g transform=\"translate({} 0)\"><path class=\"{c}\" style=\"{}\" d=\"{}\" fill=\"{fill}\"/></g>",
                    num(x),
                    delay(0.8),
                    flame_path(rand(tips.0, tips.1), half)
                ));
                x += 6.0;
            }
            out
        };
        behind.push_str(&row(0.0, (10.0, 15.0), 5.0, "#c81a00"));
        behind.push_str(&row(3.0, (6.0, 10.0), 4.5, &format!("url(#fg{id})")));
        on_top.push_str(&embers(
            &e,
            (w / 15.0).clamp(3.0, 12.0) as usize,
            4.0,
            w - 4.0,
            0.0,
            top,
            "#ffc233",
        ));
        animated.push(c);
        animated.push(e);
    }
    if has(Anim::Sparkle) {
        let c = class("sp");
        css.push_str(&format!(
            "@keyframes {c}{{0%,100%{{transform:scale(0) rotate(0);opacity:0}}50%{{transform:scale(1) rotate(90deg);opacity:1}}}}\
.{c}{{transform-box:fill-box;transform-origin:center;animation:{c} {} ease-in-out infinite}}",
            dur(1.6)
        ));
        animated.push(c);
    }
    if has(Anim::Glow) {
        let c = class("gl");
        css.push_str(&format!(
            "@keyframes {c}{{from{{opacity:.35}}to{{opacity:.9}}}}.{c}{{animation:{c} {} ease-in-out infinite alternate}}",
            dur(1.6)
        ));
        defs.push_str(&format!(
            "<filter id=\"gf{id}\" x=\"-50%\" y=\"-100%\" width=\"200%\" height=\"300%\"><feGaussianBlur stdDeviation=\"3\"/></filter>"
        ));
        animated.push(c);
    }
    if has(Anim::Float) {
        let c = class("fl");
        css.push_str(&format!(
            "@keyframes {c}{{0%,100%{{transform:translateY(2px)}}50%{{transform:translateY(-2px)}}}}.{c}{{animation:{c} {} ease-in-out infinite}}",
            dur(3.0)
        ));
        animated.push(c);
    }
    if has(Anim::Shake) {
        let c = class("sh");
        css.push_str(&format!(
            "@keyframes {c}{{0%,76%,100%{{transform:none}}80%,88%{{transform:translateX(-2px) rotate(-1deg)}}84%{{transform:translateX(2px) rotate(1deg)}}92%{{transform:translateX(1px) rotate(.5deg)}}96%{{transform:translateX(-1px)}}}}\
.{c}{{transform-box:fill-box;transform-origin:center;animation:{c} {} ease-in-out infinite}}",
            dur(2.5)
        ));
        animated.push(c);
    }
    if has(Anim::Marquee) {
        let c = class("mq");
        let tw = text_width(&message, cfg.font, cfg.bold, cfg.ls);
        let cx = msg_x + msg_w / 2.0;
        // enter fully from the right edge, leave fully past the left one, at ~35px a second
        let from = msg_x + msg_w - (cx - tw / 2.0);
        let to = msg_x - (cx + tw / 2.0);
        let secs = (((from - to) / 3.5).round() / 10.0).max(2.0);
        css.push_str(&format!(
            "@keyframes {c}{{from{{transform:translateX({}px)}}to{{transform:translateX({}px)}}}}.{c}{{animation:{c} {} linear -{} infinite}}",
            num(from),
            num(to),
            dur(secs),
            // start halfway, with the message in place, so the first frame (and a thumbnail) reads
            dur(secs / 2.0)
        ));
        defs.push_str(&format!(
            "<clipPath id=\"mc{id}\"><rect x=\"{msg_x}\" width=\"{msg_w}\" height=\"{h}\"/></clipPath>"
        ));
        animated.push(c);
    }
    if has(Anim::Engulf) {
        let c = class("en");
        css.push_str(&blob_css(&c));
        defs.push_str(&format!(
            "<radialGradient id=\"eb{id}\">{FIRE_BLOB}</radialGradient>"
        ));
        defs.push_str(&turbulence(&format!("ed{id}"), "0.07 0.14", 8.0, "", area));
        // from under the badge and up both sides; what passes behind it shows at the edges
        let mut pts = Vec::new();
        for _ in 0..(w / 5.0).clamp(8.0, 60.0) as usize {
            pts.push((rand(-3.0, w + 3.0), h - 2.0));
        }
        for i in 0..12 {
            let x = if i % 2 == 0 { -3.0 } else { w + 3.0 };
            pts.push((x + rand(-2.0, 2.0), rand(4.0, h)));
        }
        for _ in 0..(w / 9.0).clamp(4.0, 40.0) as usize {
            pts.push((rand(0.0, w), 4.0));
        }
        let fill = format!("eb{id}");
        behind.push_str(&format!(
            "<g filter=\"url(#ed{id})\">{}</g>",
            blobs(&c, &fill, &pts, (4.0, 7.0), h + 16.0)
        ));
        animated.push(c);
    }
    if has(Anim::Burning) {
        let c = class("bt");
        let g = class("bg");
        let e = class("be");
        css.push_str(&format!(
            "@keyframes {c}{{from{{transform:translateY(0)}}to{{transform:translateY(-{h}px)}}}}.{c}{{animation:{c} {} linear infinite}}\
@keyframes {g}{{from{{opacity:.55}}to{{opacity:1}}}}.{g}{{animation:{g} {} steps(2) infinite alternate}}",
            dur(1.2),
            dur(0.25)
        ));
        css.push_str(&ember_css(&e));
        // the letters are a window onto rising bands of fire
        defs.push_str(&format!(
            "<linearGradient id=\"bf{id}\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#fff07a\"/><stop offset=\".15\" stop-color=\"#ff9a00\"/><stop offset=\".3\" stop-color=\"#ff2a00\"/><stop offset=\".4\" stop-color=\"#ff9a00\"/><stop offset=\".5\" stop-color=\"#fff07a\"/><stop offset=\".65\" stop-color=\"#ff9a00\"/><stop offset=\".8\" stop-color=\"#ff2a00\"/><stop offset=\".9\" stop-color=\"#ff9a00\"/><stop offset=\"1\" stop-color=\"#fff07a\"/></linearGradient>\
<clipPath id=\"bc{id}\"><text x=\"{msg_cx}\" y=\"{}\" {text_attrs}>{}</text></clipPath>{}",
            cfg.y,
            escape_xml(&message),
            blur(&format!("bb{id}"), 1.6)
        ));
        on_top.push_str(&embers(
            &e,
            5,
            msg_x + 4.0,
            w - 4.0,
            cfg.y - font * 0.8,
            top + 4.0,
            "#ffc233",
        ));
        animated.push(c);
        animated.push(g);
        animated.push(e);
    }
    if has(Anim::Haze) {
        let c = class("hz");
        let u = class("hu");
        // the wobble is a moving noise field, which needs SMIL; reduced motion switches the filter off instead
        css.push_str(&format!(
            ".{c}{{filter:url(#hf{id})}}@keyframes {u}{{from{{opacity:.45}}to{{opacity:.9}}}}.{u}{{animation:{u} {} ease-in-out infinite alternate}}\
@media (prefers-reduced-motion:reduce){{.{c}{{filter:none}}}}",
            dur(0.9)
        ));
        let anim = format!(
            "<animate attributeName=\"baseFrequency\" values=\"0.02 0.09;0.03 0.13;0.02 0.09\" dur=\"{}\" repeatCount=\"indefinite\"/>",
            dur(1.6)
        );
        defs.push_str(&turbulence(
            &format!("hf{id}"),
            "0.02 0.09",
            3.0,
            &anim,
            area,
        ));
        defs.push_str(&blur(&format!("hb{id}"), 3.0));
        behind.push_str(&format!(
            "<ellipse class=\"{u}\" cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"4\" fill=\"#ff5a00\" filter=\"url(#hb{id})\"/>",
            w / 2.0,
            h + 1.0,
            w / 2.0
        ));
        animated.push(c);
        animated.push(u);
    }
    if has(Anim::PixelFire) {
        let c = class("px");
        let q = class("pq");
        css.push_str(&format!(
            "@keyframes {c}{{0%{{transform:scaleY(.33)}}20%{{transform:scaleY(.67)}}40%{{transform:scaleY(.5)}}60%{{transform:scaleY(1)}}80%{{transform:scaleY(.67)}}100%{{transform:scaleY(.33)}}}}\
.{c}{{transform-box:fill-box;transform-origin:50% 100%;animation:{c} {} infinite;animation-timing-function:steps(1,end)}}\
@keyframes {q}{{from{{transform:translateY(0);opacity:1}}to{{transform:translateY(-16px);opacity:0}}}}\
.{q}{{animation:{q} {} infinite;animation-timing-function:steps(4,end)}}",
            dur(0.9),
            dur(1.2)
        ));
        // hard colour bands, like a palette from the 80s
        defs.push_str(&format!(
            "<linearGradient id=\"pg{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"4\" x2=\"0\" y2=\"-14\">\
<stop offset=\"0\" stop-color=\"#fff3a0\"/><stop offset=\".25\" stop-color=\"#fff3a0\"/><stop offset=\".25\" stop-color=\"#ffb000\"/><stop offset=\".5\" stop-color=\"#ffb000\"/>\
<stop offset=\".5\" stop-color=\"#ff5a00\"/><stop offset=\".75\" stop-color=\"#ff5a00\"/><stop offset=\".75\" stop-color=\"#c41e00\"/><stop offset=\"1\" stop-color=\"#c41e00\"/></linearGradient>"
        ));
        let mut cols = String::new();
        let mut x = 0.0;
        while x < w {
            cols.push_str(&format!(
                "<rect class=\"{c}\" x=\"{x}\" y=\"-14\" width=\"3\" height=\"18\" fill=\"url(#pg{id})\" style=\"{}\"/>",
                delay(0.9)
            ));
            x += 3.0;
        }
        behind.push_str(&format!("<g shape-rendering=\"crispEdges\">{cols}</g>"));
        let sparks: String = (0..(w / 15.0).clamp(3.0, 12.0) as usize)
            .map(|_| {
                format!(
                    "<rect class=\"{q}\" x=\"{}\" y=\"-4\" width=\"2\" height=\"2\" fill=\"#ffd000\" style=\"{}\"/>",
                    (rand(0.0, w - 3.0) / 3.0).floor() * 3.0,
                    delay(1.2)
                )
            })
            .collect();
        on_top.push_str(&format!("<g shape-rendering=\"crispEdges\">{sparks}</g>"));
        animated.push(c);
        animated.push(q);
    }
    if has(Anim::FireLine) {
        let c = class("ol");
        let k = class("ok");
        css.push_str(&format!(
            "@keyframes {c}{{to{{stroke-dashoffset:-52}}}}.{c}{{animation:{c} {} linear infinite}}\
@keyframes {k}{{to{{stroke-dashoffset:48}}}}.{k}{{animation:{k} {} linear infinite}}",
            dur(1.2),
            dur(1.9)
        ));
        defs.push_str(&format!(
            "<linearGradient id=\"og{id}\"><stop offset=\"0\" stop-color=\"#ff2a00\"/><stop offset=\".3\" stop-color=\"#ff9a00\"/><stop offset=\".5\" stop-color=\"#ffe14d\"/><stop offset=\".7\" stop-color=\"#ff9a00\"/><stop offset=\"1\" stop-color=\"#ff2a00\"/></linearGradient>{}",
            blur(&format!("ow{id}"), 2.0)
        ));
        let ring = format!(
            "<rect x=\"-1.5\" y=\"-1.5\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\"",
            w + 3.0,
            h + 3.0,
            rx + 1.5
        );
        let dashes = format!("stroke=\"url(#og{id})\" stroke-width=\"2.5\" stroke-linecap=\"round\" stroke-dasharray=\"10 6 4 6\"");
        behind.push_str(&format!(
            "{ring} {dashes} class=\"{c}\" filter=\"url(#ow{id})\"/>"
        ));
        on_top.push_str(&format!(
            "{ring} {dashes} class=\"{c}\"/>{ring} stroke=\"#fff3b0\" stroke-width=\".8\" stroke-dasharray=\"3 21\" class=\"{k}\"/>"
        ));
        animated.push(c);
        animated.push(k);
    }
    if has(Anim::Torch) {
        let c = class("tf");
        let g = class("th");
        css.push_str(&flicker_css(&c, 0.55));
        css.push_str(&format!(
            "@keyframes {g}{{from{{opacity:.5}}to{{opacity:1}}}}.{g}{{animation:{g} {} ease-in-out infinite alternate}}",
            dur(0.3)
        ));
        let k = h / 20.0;
        // the torch always comes first, so its slot starts at 0
        let (x, base) = (num(TORCH_SPACE * 0.62), num(h * 0.6));
        on_top.push_str(&format!(
            "<circle class=\"{g}\" cx=\"{x}\" cy=\"{}\" r=\"{}\" fill=\"url(#tl{id})\"/>",
            h / 2.0,
            h / 2.0
        ));
        for (tip, half, fill) in [
            (12.0, 4.6, "#e81e00"),
            (8.5, 3.2, "#ff8a00"),
            (5.0, 1.8, "#ffe680"),
        ] {
            on_top.push_str(&format!(
                "<g transform=\"translate({x} {base})\"><path class=\"{c}\" style=\"{}\" d=\"{}\" fill=\"{fill}\"/></g>",
                delay(0.55),
                flame_path(tip * k, half * k)
            ));
        }
        defs.push_str(&format!(
            "<radialGradient id=\"tl{id}\"><stop offset=\"0\" stop-color=\"#ffb000\" stop-opacity=\".7\"/><stop offset=\"1\" stop-color=\"#ff5a00\" stop-opacity=\"0\"/></radialGradient>"
        ));
        animated.push(c);
        animated.push(g);
    }
    if has(Anim::Burnout) {
        let k = class("bk");
        let f = class("bf");
        let l = class("bl");
        // a white mask whose ragged lower edge climbs the badge; a glowing line rides on that edge
        let travel = area_h + 14.0;
        // start the loop a little in, where the badge is fully shown, so the first frame (a thumbnail) isn't empty
        let (len, start) = (dur(5.0), dur(0.5));
        css.push_str(&format!(
            "@keyframes {k}{{0%,15%{{transform:translateY(0)}}80%,100%{{transform:translateY(-{travel}px)}}}}.{k}{{animation:{k} {len} linear -{start} infinite}}\
@keyframes {f}{{0%{{opacity:0}}8%,100%{{opacity:1}}}}.{f}{{animation:{f} {len} linear -{start} infinite}}\
@keyframes {l}{{0%,14%{{opacity:0}}18%,76%{{opacity:1}}80%,100%{{opacity:0}}}}.{l}{{animation:{k} {len} linear -{start} infinite,{l} {len} linear -{start} infinite}}"
        ));
        let (mx, my) = (area_x - 8.0, area_y - 12.0);
        let (mw2, mh) = (area_w + 16.0, area_h + 22.0);
        let region = (mx, my - travel, mw2, mh + travel + 8.0);
        defs.push_str(&turbulence(
            &format!("bd{id}"),
            "0.09 0.09",
            6.0,
            "",
            region,
        ));
        defs.push_str(&format!(
            "<mask id=\"bm{id}\" maskUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\">\
<g filter=\"url(#bd{id})\"><rect class=\"{k}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#fff\"/></g></mask>{}",
            num(region.0),
            num(region.1),
            num(region.2),
            num(region.3),
            num(mx),
            num(my),
            num(mw2),
            num(mh),
            blur(&format!("be{id}"), 1.2)
        ));
        animated.push(k);
        animated.push(f);
        animated.push(l);
    }
    if has(Anim::Lava) {
        let c = class("lv");
        // one band period; the rect is two periods tall and slides up by one, so it loops seamlessly
        let period = h + 4.0;
        css.push_str(&format!(
            "@keyframes {c}{{from{{transform:translateY(0)}}to{{transform:translateY(-{period}px)}}}}.{c}{{animation:{c} {} linear infinite}}",
            dur(1.3)
        ));
        defs.push_str(&format!(
            "<linearGradient id=\"lg{id}\" x2=\"0\" y1=\"1\"><stop offset=\"0\" stop-color=\"#ffc23f\"/><stop offset=\".16\" stop-color=\"#ff7a00\"/><stop offset=\".33\" stop-color=\"#d81e00\"/><stop offset=\".5\" stop-color=\"#ffc23f\"/><stop offset=\".66\" stop-color=\"#ff7a00\"/><stop offset=\".83\" stop-color=\"#d81e00\"/><stop offset=\"1\" stop-color=\"#ffc23f\"/></linearGradient>{}",
            turbulence(&format!("lf{id}"), "0.08 0.18", 7.0, "", (msg_x0 - 4.0, -4.0, mw + 8.0, h + 8.0))
        ));
        inside.push_str(&format!(
            "<g filter=\"url(#lf{id})\"><rect class=\"{c}\" x=\"{}\" y=\"-4\" width=\"{}\" height=\"{}\" fill=\"url(#lg{id})\"/></g>",
            msg_x0 - 2.0,
            mw + 4.0,
            period * 2.0
        ));
        animated.push(c);
    }
    if has(Anim::SoulFire) {
        let c = class("so");
        let e = class("se");
        css.push_str(&blob_css(&c));
        css.push_str(&ember_css(&e));
        defs.push_str(&format!(
            "<radialGradient id=\"sb{id}\">{SOUL_BLOB}</radialGradient>"
        ));
        defs.push_str(&turbulence(&format!("sd{id}"), "0.07 0.14", 9.0, "", area));
        let pts: Vec<(f64, f64)> = (0..(w / 4.0).clamp(8.0, 60.0) as usize)
            .map(|_| (rand(-2.0, w + 2.0), 6.0))
            .collect();
        let fill = format!("sb{id}");
        behind.push_str(&format!(
            "<g filter=\"url(#sd{id})\">{}<ellipse cx=\"{}\" cy=\"4\" rx=\"{}\" ry=\"6\" fill=\"#19d3a2\"/></g>",
            blobs(&c, &fill, &pts, (5.0, 8.0), 24.0),
            w / 2.0,
            w / 2.0 + 3.0
        ));
        on_top.push_str(&embers(
            &e,
            (w / 18.0).clamp(3.0, 10.0) as usize,
            4.0,
            w - 4.0,
            0.0,
            top,
            "#aaffe0",
        ));
        animated.push(c);
        animated.push(e);
    }
    // the bigger set lives in effects.rs; it only adds layers to this badge
    let slots: Vec<(Anim, f64)> = {
        let mut out = Vec::new();
        let mut place = |list: &[Anim], mut x: f64| {
            for a in list.iter().filter(|a| has(**a)) {
                out.push((*a, x));
                x += a.slot_width();
            }
        };
        place(&LEAD_SLOTS, 0.0);
        place(&MSG_SLOTS, msg_x0);
        place(&TAIL_SLOTS, msg_cx + text_w / 2.0);
        out
    };
    let geo = effects::Geo {
        id: &id,
        w,
        h,
        lw,
        mw,
        rx,
        msg_x,
        msg_w,
        msg_cx,
        text_w,
        text_y: cfg.y,
        font,
        bold: cfg.bold,
        ls: cfg.ls,
        message: &message,
        color: &color,
        msg_text,
        shadow: cfg.shadow.then(|| shadow_for(msg_text)),
        emoji: &emoji,
        slots: &slots,
    };
    let tools = effects::Tools {
        dur: &dur,
        rand: &rand,
    };
    let mut fx = effects::Layers::default();
    for a in &anims {
        effects::add(*a, &geo, &tools, &mut fx);
    }
    css.push_str(&fx.css);
    defs.push_str(&fx.defs);
    animated.extend(fx.animated);
    behind.push_str(&fx.behind);
    inside.push_str(&fx.inside);
    on_top.push_str(&fx.on_top);

    // people who asked their system for less motion get a still badge
    let frozen: Vec<String> = animated.iter().map(|c| format!(".{c}")).collect();
    css.push_str(&format!(
        "@media (prefers-reduced-motion:reduce){{{}{{animation:none}}}}",
        frozen.join(",")
    ));

    // some looks need their own background behind the message (burning letters glow best on char)
    let message_fill = [
        (Anim::Burning, "#2a0c05"),
        (Anim::Neon, "#1a0b22"),
        (Anim::Matrix, "#020d04"),
        (Anim::Aurora, "#061626"),
        (Anim::Night, "#101a4a"),
    ]
    .into_iter()
    .find(|(a, _)| has(*a))
    .map_or(color.as_str(), |(_, fill)| fill);
    let label_fill = if has(Anim::Neon) {
        "#0b1a22"
    } else {
        &label_color
    };
    let message_rect = format!(
        "<rect{} x=\"{lw}\" width=\"{mw}\" height=\"{h}\" fill=\"{message_fill}\"/>",
        attr(has(Anim::Gradient), "gr")
    );
    let rainbow = if has(Anim::Rainbow) {
        format!(
            "<rect class=\"rb{id}\" width=\"{}\" height=\"{h}\" fill=\"url(#rg{id})\"/>",
            w * 2.0
        )
    } else {
        String::new()
    };
    let pulse = if has(Anim::Pulse) {
        format!(
            "<rect class=\"p{id}\" x=\"{lw}\" width=\"{mw}\" height=\"{h}\" fill=\"{msg_text}\" opacity=\"0\"/>"
        )
    } else {
        String::new()
    };
    let blink = if has(Anim::Blink) {
        format!(
            "<circle class=\"d{id}\" cx=\"{}\" cy=\"{}\" r=\"{DOT_R}\" fill=\"{msg_text}\"/>",
            msg_x0 + msg_lead + cfg.pad + DOT_R,
            h / 2.0
        )
    } else {
        String::new()
    };
    let mut message_group = if has(Anim::Burning) {
        format!(
            "<text class=\"bg{id}\" x=\"{msg_cx}\" y=\"{}\" fill=\"#ff6a00\" filter=\"url(#bb{id})\">{}</text>\
<g clip-path=\"url(#bc{id})\"><rect class=\"bt{id}\" x=\"{msg_x}\" width=\"{msg_w}\" height=\"{}\" fill=\"url(#bf{id})\"/></g>",
            cfg.y,
            escape_xml(&message),
            h * 2.0
        )
    } else if let Some(letters) = fx.message_base {
        letters
    } else {
        message_texts
    };
    for open in &fx.text_wraps {
        message_group = format!("{open}{message_group}</g>");
    }
    message_group.insert_str(0, &fx.text_extra);
    if has(Anim::Marquee) {
        message_group =
            format!("<g clip-path=\"url(#mc{id})\"><g class=\"mq{id}\">{message_group}</g></g>");
    }
    if has(Anim::Typing) {
        message_group = format!("<g clip-path=\"url(#tc{id})\">{message_group}</g>");
    }
    let shine = if has(Anim::Shine) {
        let sw = (w * 0.35).round().max(24.0);
        format!(
            "<g clip-path=\"url(#c{id})\"><rect class=\"s{id}\" x=\"-{sw}\" width=\"{sw}\" height=\"{h}\" fill=\"url(#sg{id})\"/></g>"
        )
    } else {
        String::new()
    };
    // behind the badge, so it only shows around the edges
    let glow = if has(Anim::Glow) {
        format!(
            "<rect class=\"gl{id}\" width=\"{w}\" height=\"{h}\" rx=\"{}\" fill=\"{color}\" filter=\"url(#gf{id})\"/>",
            rx.max(3.0)
        )
    } else {
        String::new()
    };
    let sparkle = if has(Anim::Sparkle) {
        let n = (w / 35.0).round().clamp(2.0, 8.0) as usize;
        (0..n)
            .map(|i| {
                let x = num(w * (i as f64 + 0.5) / n as f64);
                let y = if i % 2 == 0 { 5.0 } else { h - 5.0 };
                let delay = dur(1.6 * ((i as f64 * 0.45) % 1.0));
                format!(
                    "<g transform=\"translate({x} {y})\"><path class=\"sp{id}\" style=\"animation-delay:-{delay}\" d=\"M0,-3.5L.8,-.8L3.5,0L.8,.8L0,3.5L-.8,.8L-3.5,0L-.8,-.8Z\" fill=\"#fff\"/></g>"
                )
            })
            .collect()
    } else {
        String::new()
    };

    // outer wrappers, only when needed (so a badge without them keeps its exact output)
    let mut outer_open = String::new();
    let mut outer_close = String::new();
    let offset = side != 0.0 || top != 0.0;
    if offset {
        outer_open.push_str(&format!("<g transform=\"translate({side} {top})\">"));
    }
    if has(Anim::Burnout) {
        outer_open.push_str(&format!("<g mask=\"url(#bm{id})\"><g class=\"bf{id}\">"));
        // the glowing edge sits outside the mask, but inside the offset
        let y = area_y - 12.0 + area_h + 22.0;
        outer_close.push_str(&format!(
            "</g></g><g filter=\"url(#bd{id})\"><g class=\"bl{id}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"3\" fill=\"#ff7a00\" filter=\"url(#be{id})\"/>\
<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"1.2\" fill=\"#ffe680\"/></g></g>",
            num(area_x - 8.0),
            num(y - 1.5),
            num(area_w + 16.0),
            num(area_x - 8.0),
            num(y - 0.6),
            num(area_w + 16.0)
        ));
    }
    if offset {
        outer_close.push_str("</g>");
    }
    // a shadow on the ground stays put while the badge moves
    outer_open.push_str(&fx.ground);

    let mut inner_open = String::new();
    let mut inner_close = String::new();
    for (a, name) in [(Anim::Float, "fl"), (Anim::Shake, "sh"), (Anim::Haze, "hz")] {
        if has(a) {
            inner_open.push_str(&format!("<g class=\"{name}{id}\">"));
            inner_close.push_str("</g>");
        }
    }
    for open in &fx.wraps {
        inner_open.push_str(open);
        inner_close.push_str("</g>");
    }
    let text_filter = fx
        .text_filter
        .map_or(String::new(), |f| format!(" filter=\"{f}\""));
    let mut content = format!(
        "{inner_open}<g{bounce}>{glow}{behind}\
<g clip-path=\"url(#c{id})\">{}{message_rect}{inside}{rainbow}{pulse}{overlay}</g>\
{blink}<g {text_attrs}{text_filter}>{label_texts}{message_group}</g>{logo_el}{shine}{sparkle}{on_top}\
</g>{inner_close}",
        label_rect(label_fill),
        bounce = attr(has(Anim::Bounce), "b"),
    );
    // echo draws the finished badge four times: three fading copies trail the real one
    if let Some(c) = fx.echo {
        defs.push_str(&format!("<g id=\"eo{id}\">{content}</g>"));
        content = [(0.24, ".18"), (0.16, ".3"), (0.08, ".5")]
            .into_iter()
            .map(|(lag, opacity)| {
                format!(
                    "<use href=\"#eo{id}\" class=\"{c}\" opacity=\"{opacity}\" style=\"animation-delay:-{}\"/>",
                    dur(lag)
                )
            })
            .collect::<String>()
            + &format!("<use href=\"#eo{id}\" class=\"{c}\"/>");
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" {dims} role=\"img\" aria-label=\"{aria}\">\
<title>{aria}</title><style>{css}</style>{gradient}{defs}\
<clipPath id=\"c{id}\"><rect width=\"{w}\" height=\"{h}\" rx=\"{rx}\" fill=\"#fff\"/></clipPath>\
{outer_open}{content}{outer_close}</svg>",
        dims = dims(area_w, area_h),
    )
}

/// Room the blinking dot takes before the message text.
const DOT_SPACE: f64 = 10.0;
const DOT_R: f64 = 3.0;
/// Room around the badge for glow, float and shake.
const MARGIN: f64 = 6.0;
/// Room a brand logo takes before the text (a 14px icon, then a little gap).
const LOGO_SPACE: f64 = 16.0;
/// Room the torch takes at the start of the badge.
const TORCH_SPACE: f64 = 14.0;
/// Animations with a slot at the start of the badge, before the message text, and after it, in order.
// new ones go after the old, so a badge that already has a torch keeps it in place
const LEAD_SLOTS: [Anim; 10] = [
    Anim::Torch,
    Anim::Hello,
    Anim::Rocket,
    Anim::Heart,
    Anim::Party,
    Anim::Eyes,
    Anim::Skull,
    Anim::Twinkle,
    Anim::Zap,
    Anim::Money,
];
const MSG_SLOTS: [Anim; 3] = [Anim::Equalizer, Anim::Spinner, Anim::Radar];
const TAIL_SLOTS: [Anim; 2] = [Anim::Caret, Anim::Dots];

/// Radial gradients for the rising blobs of `engulf` and `soulfire`.
const FIRE_BLOB: &str = "<stop offset=\"0\" stop-color=\"#fffbe0\"/><stop offset=\".3\" stop-color=\"#ffd23f\"/><stop offset=\".6\" stop-color=\"#ff6a00\"/><stop offset=\".85\" stop-color=\"#e01e00\" stop-opacity=\".7\"/><stop offset=\"1\" stop-color=\"#c00000\" stop-opacity=\"0\"/>";
const SOUL_BLOB: &str = "<stop offset=\"0\" stop-color=\"#effff8\"/><stop offset=\".3\" stop-color=\"#7dffcf\"/><stop offset=\".6\" stop-color=\"#19d3a2\"/><stop offset=\".85\" stop-color=\"#0b7a6a\" stop-opacity=\".7\"/><stop offset=\"1\" stop-color=\"#064d44\" stop-opacity=\"0\"/>";

/// A flame standing on (0, 4), `tip` high and `half` wide each way.
fn flame_path(tip: f64, half: f64) -> String {
    let bend = tip * 0.45;
    format!(
        "M{},4C{},-1 {},-{} 0,-{}C{},-{} {},-1 {},4Z",
        num(-half),
        num(-half - 1.0),
        num(-half * 0.36),
        num(bend),
        num(tip),
        num(half * 0.36),
        num(bend),
        num(half + 1.0),
        num(half)
    )
}

/// A tiny deterministic random sequence (an LCG): flames look scattered, but a link
/// always draws exactly the same badge.
struct Scatter(u32);

impl Scatter {
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        lo + (hi - lo) * f64::from(self.0 >> 8) / f64::from(1u32 << 24)
    }
}

fn hex_to_rgb(hex: &str) -> (f64, f64, f64) {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    (
        f64::from((n >> 16) & 255) / 255.0,
        f64::from((n >> 8) & 255) / 255.0,
        f64::from(n & 255) / 255.0,
    )
}

fn rgb_to_hex((r, g, b): (f64, f64, f64)) -> String {
    let c = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", c(r), c(g), c(b))
}

fn to_hsl((r, g, b): (f64, f64, f64)) -> (f64, f64, f64) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if max == min {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s, l)
}

fn from_hsl((h, s, l): (f64, f64, f64)) -> (f64, f64, f64) {
    if s == 0.0 {
        return (l, l, l);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue = |mut t: f64| {
        t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    let h = h / 360.0;
    (hue(h + 1.0 / 3.0), hue(h), hue(h - 1.0 / 3.0))
}

/// The second color for `gradient`: a neighbouring hue (or a lighter/darker
/// shade for greys) that keeps the same text color, so the message stays readable.
fn shifted_color(color: &str) -> String {
    let (h, s, l) = to_hsl(hex_to_rgb(color));
    let mut candidates = Vec::new();
    if s > 0.12 {
        for dh in [50.0, -50.0, 30.0, -30.0] {
            candidates.push((h + dh, s, l));
        }
    }
    for dl in [0.14, -0.14, 0.08, -0.08] {
        candidates.push((h, s, (l + dl).clamp(0.0, 1.0)));
    }
    let text = text_color_for(color);
    candidates
        .into_iter()
        .map(|c| rgb_to_hex(from_hsl(c)))
        .find(|c| c != color && text_color_for(c) == text)
        .unwrap_or_else(|| color.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(label: &str, message: &str, color: &str) -> BadgeOpts {
        BadgeOpts {
            label: Some(label.into()),
            message: Some(message.into()),
            color: Some(color.into()),
            ..Default::default()
        }
    }

    #[test]
    fn colors_normalize() {
        assert_eq!(normalize_color(Some("brightgreen"), "#000000"), "#44cc11");
        assert_eq!(normalize_color(Some("#abc"), "#000000"), "#aabbcc");
        assert_eq!(normalize_color(Some("FF00ff"), "#000000"), "#ff00ff");
        assert_eq!(
            normalize_color(Some("javascript:alert(1)"), "#000000"),
            "#000000"
        );
        assert_eq!(normalize_color(Some("\"><script>"), "#123456"), "#123456");
        assert_eq!(normalize_color(None, "#123456"), "#123456");
    }

    #[test]
    fn xml_is_escaped() {
        let svg = render(&opts("<script>alert(1)</script>", "\"&'", "red"));
        assert!(!svg.contains("<script>"));
        assert_eq!(escape_xml("<&>"), "&lt;&amp;&gt;");
    }

    #[test]
    fn every_style_renders() {
        for style in STYLES {
            let svg = render(&BadgeOpts {
                style: Some(style.into()),
                ..opts("hello", "world", "#ec4899")
            });
            assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
            assert!(svg.ends_with("</svg>"));
        }
    }

    #[test]
    fn unknown_style_is_flat() {
        let a = render(&BadgeOpts {
            style: Some("nope".into()),
            message: Some("x".into()),
            ..Default::default()
        });
        let b = render(&BadgeOpts {
            style: Some("flat".into()),
            message: Some("x".into()),
            ..Default::default()
        });
        assert_eq!(a, b);
    }

    #[test]
    fn labelless_badge_has_one_segment() {
        let svg = render(&BadgeOpts {
            message: Some("solo".into()),
            color: Some("blue".into()),
            ..Default::default()
        });
        assert!(!svg.contains("#555555"));
    }

    #[test]
    fn hash_matches_js_djb2_base36() {
        // value taken from `badge/build-passing-brightgreen.svg` rendered by src/render.mjs
        assert_eq!(hash("build|passing|#44cc11|#555555|flat"), "15q51dh");
    }

    #[test]
    fn logos_go_first_and_make_room() {
        let width = |svg: &str| -> f64 {
            svg.split("width=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap()
                .parse()
                .unwrap()
        };
        let base = opts("built with", "Rust", "black");
        let plain = render(&base);
        let logo = BadgeOpts {
            logo: Some("rust".into()),
            ..base.clone()
        };
        let with = render(&logo);
        assert_eq!(width(&with), width(&plain) + 16.0);
        // in the label, at its start, in the label's text color
        assert!(with.contains("<svg x=\"5\" y=\"3\" width=\"14\" height=\"14\" viewBox=\"0 0 24 24\"><path fill=\"#ffffff\""));
        // or in the brand's own color
        let brand = render(&BadgeOpts {
            logo_color: Some("brand".into()),
            ..logo.clone()
        });
        assert!(brand.contains("<path fill=\"#000000\""));
        // an unknown logo is simply left out
        let unknown = render(&BadgeOpts {
            logo: Some("not-a-brand".into()),
            ..base.clone()
        });
        assert_eq!(unknown, plain);
        // one field: the logo starts the message, and the text is centred after it
        let mono = render(&BadgeOpts {
            label: Some(String::new()),
            logo: Some("python".into()),
            ..opts("", "Python", "#3776ab")
        });
        assert!(mono.contains("<svg x=\"5\""));
        assert!(!mono.contains("#555555"));
    }

    #[test]
    fn long_input_is_capped() {
        let svg = render(&BadgeOpts {
            message: Some("x".repeat(50_000)),
            ..Default::default()
        });
        assert!(svg.len() < 4_000, "{} bytes", svg.len());
    }
}
