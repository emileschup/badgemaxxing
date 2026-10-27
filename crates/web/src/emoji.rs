//! The builder's emoji picker: a hand-picked set that suits badges, in tabs, with
//! words to search by. It's a plain list in the app, so nothing is downloaded and
//! nothing is asked of anyone else (the OS picker covers everything else).
//!
//! The first tab is different: its emoji move. Each is an animation of its own
//! (`?anim=rocket`), drawn at the start of the badge, so picking one ticks that
//! animation instead of filling the emoji field.

use badgemaxxing_core::render::Anim;

/// The tab of animated emoji.
pub const ANIMATED_TAB: &str = "⚡ Maxxing";

/// The animated emoji: (what it looks like, its animation, the words that find it).
pub const ANIMATED: [(&str, Anim, &str); 10] = [
    ("🚀", Anim::Rocket, "rocket launch ship deploy"),
    ("🔥", Anim::Torch, "fire torch flame lit hot"),
    ("✨", Anim::Twinkle, "sparkles twinkle magic shiny"),
    ("❤️", Anim::Heart, "heart love beat"),
    ("🎉", Anim::Party, "party popper celebrate tada"),
    ("👋", Anim::Hello, "wave hello hi"),
    ("👀", Anim::Eyes, "eyes looking shifty"),
    ("💀", Anim::Skull, "skull dead lol laugh"),
    ("⚡", Anim::Zap, "lightning zap bolt fast"),
    ("💸", Anim::Money, "money cash flying rich"),
];

/// Whether every word of the query starts one of `names`.
fn matches(names: &str, words: &[&str]) -> bool {
    words
        .iter()
        .all(|w| names.split(' ').any(|n| n.starts_with(w)))
}

/// Animated emoji the query finds (by word, or by the emoji itself).
pub fn search_animated(query: &str) -> Vec<Anim> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    ANIMATED
        .iter()
        .filter(|(e, _, names)| *e == q || matches(names, &words))
        .map(|(_, a, _)| *a)
        .collect()
}

/// (tab title, its emoji with the words that find them).
pub const TABS: [(&str, &[(&str, &str)]); 6] = [
    (
        "🚀 Dev",
        &[
            ("🚀", "rocket launch ship deploy fast"),
            ("💻", "laptop computer code dev"),
            ("🖥️", "desktop computer screen"),
            ("⌨️", "keyboard type"),
            ("🐛", "bug insect issue"),
            ("🐞", "ladybug bug"),
            ("🔧", "wrench tool fix config"),
            ("🔨", "hammer build tool"),
            ("🛠️", "tools build fix"),
            ("⚙️", "gear settings config"),
            ("🧪", "test tube experiment lab"),
            ("🧩", "puzzle plugin extension"),
            ("📦", "package box release npm"),
            ("🗃️", "archive files storage"),
            ("🗄️", "cabinet database storage"),
            ("💾", "floppy save disk"),
            ("🔒", "lock secure security private"),
            ("🔑", "key auth secret"),
            ("🛡️", "shield security safe"),
            ("🔍", "search magnifier find"),
            ("📝", "memo docs notes write"),
            ("📚", "books docs learn"),
            ("📖", "book docs read"),
            ("🧠", "brain smart ai think"),
            ("🤖", "robot ai bot"),
            ("🦀", "crab rust"),
            ("🐍", "snake python"),
            ("🐳", "whale docker"),
            ("🐘", "elephant php postgres"),
            ("🐹", "hamster go"),
            ("☕", "coffee java"),
            ("🌐", "globe web internet world"),
            ("☁️", "cloud server"),
            ("📡", "satellite api signal"),
            ("🔌", "plug connect integration"),
            ("🔗", "link chain url"),
            ("🧵", "thread async"),
            ("🏗️", "construction build wip"),
            ("🚧", "construction wip work in progress"),
            ("📈", "chart up growth stats"),
            ("📊", "bar chart stats data"),
            ("🗺️", "map roadmap"),
        ],
    ),
    (
        "😎 Mood",
        &[
            ("✨", "sparkles magic shiny vibes"),
            ("🌈", "rainbow pride vibes"),
            ("💅", "nails sassy slay"),
            ("😎", "cool sunglasses"),
            ("🤌", "chef kiss perfect"),
            ("🫡", "salute respect"),
            ("🗿", "moai stone chad"),
            ("💀", "skull dead lol"),
            ("😤", "huff determined spite"),
            ("🥹", "tears touched"),
            ("😏", "smirk rizz"),
            ("🤯", "mind blown"),
            ("🫠", "melting face"),
            ("🥶", "cold freezing"),
            ("🤡", "clown"),
            ("👻", "ghost spooky"),
            ("👀", "eyes looking"),
            ("💯", "hundred perfect 100"),
            ("🔥", "fire hot lit"),
            ("💥", "boom explosion"),
            ("⚡", "lightning fast power"),
            ("💎", "gem diamond premium"),
            ("👑", "crown king queen best"),
            ("🏆", "trophy winner award"),
            ("🥇", "gold medal first"),
            ("🎯", "target goal bullseye"),
            ("🎉", "party celebrate tada"),
            ("🎊", "confetti celebrate"),
            ("🪩", "disco ball party"),
            ("🌙", "moon night"),
            ("☀️", "sun day light"),
            ("🌱", "seedling organic grow"),
        ],
    ),
    (
        "🔥 Status",
        &[
            ("✅", "check done pass yes"),
            ("❌", "cross fail no"),
            ("⚠️", "warning caution"),
            ("⛔", "stop no entry"),
            ("🛑", "stop sign"),
            ("🚨", "siren alert alarm"),
            ("🟢", "green circle online ok"),
            ("🟡", "yellow circle pending"),
            ("🔴", "red circle offline live"),
            ("🟣", "purple circle"),
            ("🔵", "blue circle"),
            ("⏳", "hourglass waiting loading"),
            ("⏰", "alarm clock time"),
            ("🕒", "clock time"),
            ("📅", "calendar date"),
            ("🔔", "bell notification"),
            ("📣", "megaphone announce"),
            ("💬", "speech chat comment"),
            ("👍", "thumbs up like ok"),
            ("👎", "thumbs down dislike"),
            ("👋", "wave hello hi"),
            ("🙏", "pray thanks please"),
            ("💪", "muscle strong"),
            ("🤝", "handshake deal contribute"),
            ("🆕", "new"),
            ("🆓", "free"),
            ("🔝", "top"),
            ("🔄", "refresh sync update"),
            ("♻️", "recycle reuse"),
            ("🧹", "broom clean lint"),
        ],
    ),
    (
        "🐱 Animals",
        &[
            ("🐱", "cat kitty"),
            ("🐈", "cat"),
            ("🐶", "dog puppy"),
            ("🦊", "fox firefox"),
            ("🐼", "panda"),
            ("🐧", "penguin linux"),
            ("🦆", "duck rubber duck"),
            ("🦉", "owl wise night"),
            ("🐝", "bee busy"),
            ("🦋", "butterfly"),
            ("🐢", "turtle slow"),
            ("🐇", "rabbit fast"),
            ("🦄", "unicorn magic startup"),
            ("🐉", "dragon"),
            ("🦖", "dinosaur trex legacy"),
            ("🐙", "octopus github"),
            ("🦈", "shark"),
            ("🐺", "wolf sigma"),
            ("🦁", "lion"),
            ("🐸", "frog"),
            ("🐐", "goat goated best"),
            ("🦥", "sloth lazy slow"),
        ],
    ),
    (
        "🍕 Food",
        &[
            ("🍕", "pizza"),
            ("🍔", "burger"),
            ("🌮", "taco"),
            ("🍜", "noodles ramen"),
            ("🍝", "spaghetti code pasta"),
            ("🍣", "sushi"),
            ("🍩", "donut"),
            ("🍪", "cookie"),
            ("🎂", "cake birthday"),
            ("🍰", "cake slice"),
            ("🍎", "apple"),
            ("🍌", "banana"),
            ("🥑", "avocado"),
            ("🌶️", "pepper spicy hot"),
            ("🍿", "popcorn"),
            ("🧋", "bubble tea boba"),
            ("🍺", "beer"),
            ("🍷", "wine"),
            ("🥤", "soda drink"),
            ("🍵", "tea"),
        ],
    ),
    (
        "❤️ Symbols",
        &[
            ("❤️", "heart love red"),
            ("🧡", "orange heart"),
            ("💛", "yellow heart"),
            ("💚", "green heart"),
            ("💙", "blue heart"),
            ("💜", "purple heart"),
            ("🖤", "black heart"),
            ("💖", "sparkling heart love"),
            ("⭐", "star favorite"),
            ("🌟", "glowing star"),
            ("💫", "dizzy star"),
            ("☄️", "comet"),
            ("🌍", "earth world global"),
            ("🎨", "palette art design"),
            ("🎵", "music note"),
            ("🎮", "game controller gaming"),
            ("📱", "phone mobile"),
            ("📷", "camera photo"),
            ("✏️", "pencil edit"),
            ("📌", "pin"),
            ("🏳️‍🌈", "rainbow flag pride"),
            ("♾️", "infinity forever"),
            ("☢️", "radioactive danger"),
            ("☠️", "skull crossbones danger"),
            ("💤", "sleep zzz"),
            ("🎁", "gift present"),
        ],
    ),
];

/// Emoji whose words start with every word of `query` (or that are the query itself).
pub fn search(query: &str) -> Vec<&'static str> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut out: Vec<&'static str> = Vec::new();
    for (_, set) in TABS {
        for (e, names) in set {
            let hit = *e == q || matches(names, &words);
            if hit && !out.contains(e) {
                out.push(e);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_emoji_fits_the_field_and_is_listed_once() {
        let mut seen = std::collections::HashSet::new();
        let mut n = 0;
        for (title, set) in TABS {
            assert!(!set.is_empty(), "{title}");
            for (e, names) in set {
                // the builder keeps at most 8 characters of emoji
                assert!(e.chars().count() <= 8, "{e}");
                assert!(!names.trim().is_empty(), "{e}");
                assert!(seen.insert(*e), "{e} is listed twice");
                n += 1;
            }
        }
        assert!(n >= 150, "only {n}");
    }

    #[test]
    fn search_finds_by_word_start() {
        assert_eq!(search("fire")[0], "🔥");
        assert!(search("ro").contains(&"🚀"));
        assert!(search("rust").contains(&"🦀"));
        assert!(search("red circle").contains(&"🔴"));
        assert_eq!(search("🦀"), vec!["🦀"]);
        assert!(search("zzzzqx").is_empty());
        assert!(search("   ").is_empty());
    }

    #[test]
    fn animated_emoji_are_slot_animations_found_by_search() {
        for (e, a, names) in ANIMATED {
            // each draws its emoji at the start of the badge
            assert_eq!(a.group(), "Emoji", "{e}");
            assert!(!names.is_empty());
        }
        assert_eq!(search_animated("rocket"), vec![Anim::Rocket]);
        assert_eq!(search_animated("🔥"), vec![Anim::Torch]);
        assert!(search_animated("").is_empty());
    }
}
