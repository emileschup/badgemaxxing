//! Achievements: what a visitor has unlocked, kept in their own browser.
//!
//! Plain logic, no DOM (`app.rs` reads and writes `localStorage`), so it's tested
//! natively. The saved text is signed, and a second, disguised copy of the last
//! good state is kept next to it, so an edited save is noticed, rolled back, and
//! answered with an achievement of its own.

use std::collections::BTreeMap;

use badgemaxxing_core::{levels, trophies};

/// What each achievement gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reward {
    /// A README check level's secret badge (1 to 6).
    Level(usize),
    /// Its own hand-built trophy (`badgemaxxing_core::trophies`, by achievement id).
    Trophy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Achievement {
    pub id: &'static str,
    pub title: &'static str,
    pub reward: Reward,
    /// How it was earned, in a few words, shown under it once it is ("Clicked the logo").
    pub done: &'static str,
    /// Not counted in the total (it rewards something you shouldn't do).
    pub secret: bool,
}

const fn level(id: &'static str, title: &'static str, n: usize) -> Achievement {
    Achievement {
        id,
        title,
        reward: Reward::Level(n),
        done: "Reached in the README check",
        secret: false,
    }
}

const fn trophy(id: &'static str, title: &'static str, done: &'static str) -> Achievement {
    Achievement {
        id,
        title,
        reward: Reward::Trophy,
        done,
        secret: false,
    }
}

pub const HACKER: &str = "hacker";

/// Every achievement, in the order the shelf shows them. None of them is shown, or
/// hinted at, until it's earned.
pub const ALL: [Achievement; 14] = [
    level("level1", "Barely trying", 1),
    level("level2", "Mid", 2),
    level("level3", "Maxxing", 3),
    level("level4", "Turbo Maxxing", 4),
    level("level5", "Maxxed out", 5),
    level("level6", "Ascended", 6),
    trophy("copy", "First copy", "Copied a badge"),
    trophy("stack", "Stacker", "Stacked 5 animations"),
    trophy("logo", "Brand new", "Put a logo on a badge"),
    trophy("checks", "README inspector", "Checked 4 READMEs"),
    trophy("trick", "Found the trick", "Clicked the logo"),
    trophy("taste", "Person of taste", "Copied a Maxxing badge"),
    trophy("meta", "Went meta", "Checked badgemaxxing itself"),
    Achievement {
        id: HACKER,
        title: "Nice try",
        reward: Reward::Trophy,
        done: "Edited the save",
        secret: true,
    },
];

/// READMEs to check for the `checks` achievement.
pub const CHECKS_NEEDED: u32 = 4;

impl Achievement {
    /// The line under an earned achievement: how it was earned (levels name their repo).
    pub fn how_earned(&self, earned: &Earned) -> String {
        match self.reward {
            Reward::Level(_) if !earned.repo.is_empty() => format!("Reached with {}", earned.repo),
            _ => self.done.to_string(),
        }
    }
}

pub fn find(id: &str) -> Option<&'static Achievement> {
    ALL.iter().find(|a| a.id == id)
}

/// Where an earned achievement's badge lives, relative to the site.
pub fn badge_path(a: &Achievement) -> Option<String> {
    match a.reward {
        Reward::Level(n) => levels::badge_path(n),
        Reward::Trophy => trophies::badge_path(a.id),
    }
}

/// Its badge, drawn here.
pub fn render_badge(a: &Achievement, size: Option<u16>) -> Option<String> {
    match a.reward {
        Reward::Level(n) => levels::render_level(n, size),
        Reward::Trophy => trophies::render_trophy(a.id, size),
    }
}

/// When and how an achievement was earned.
#[derive(Debug, Clone, PartialEq)]
pub struct Earned {
    /// Milliseconds since 1970 (`Date.now()`).
    pub at: f64,
    /// The repo that earned it, for README check levels.
    pub repo: String,
}

/// Everything a visitor has unlocked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Achievements {
    pub earned: BTreeMap<String, Earned>,
    /// READMEs checked so far.
    pub checks: u32,
}

impl Achievements {
    pub fn has(&self, id: &str) -> bool {
        self.earned.contains_key(id)
    }

    /// Unlock `id`; `true` if it's new.
    pub fn unlock(&mut self, id: &str, at: f64, repo: &str) -> bool {
        if self.has(id) || find(id).is_none() {
            return false;
        }
        self.earned.insert(
            id.into(),
            Earned {
                at,
                repo: repo.into(),
            },
        );
        true
    }

    /// A README check reached `level` with `repo`: every level up to it, and the
    /// checks counter. Returns what's new.
    pub fn checked(&mut self, level: usize, repo: &str, at: f64) -> Vec<&'static Achievement> {
        self.checks += 1;
        let mut new = Vec::new();
        for n in 1..=level.min(levels::TOP) {
            let id = format!("level{n}");
            if self.unlock(&id, at, repo) {
                new.extend(find(&id));
            }
        }
        if self.checks >= CHECKS_NEEDED && self.unlock("checks", at, "") {
            new.extend(find("checks"));
        }
        new
    }

    /// `(unlocked, total)` of the listed achievements (the secret one isn't counted).
    pub fn progress(&self) -> (usize, usize) {
        let listed = ALL.iter().filter(|a| !a.secret);
        let total = listed.clone().count();
        (listed.filter(|a| self.has(a.id)).count(), total)
    }

    // ------------------------------------------------------------ saving

    /// The text to save: one line per achievement, the checks counter, and a signature.
    pub fn to_storage(&self) -> String {
        let body = self.body();
        format!("{body}sig={}\n", sign(&body))
    }

    fn body(&self) -> String {
        let mut out = format!("badgemaxxing achievements v1\nchecks={}\n", self.checks);
        for (id, e) in &self.earned {
            out.push_str(&format!(
                "{id}|{}|{}\n",
                e.at,
                e.repo.replace(['|', '\n'], "")
            ));
        }
        out
    }

    /// Read saved text back; `None` if it isn't exactly what this app wrote.
    pub fn from_storage(text: &str) -> Option<Achievements> {
        let (body, sig) = text.rsplit_once("sig=")?;
        if sign(body) != sig.trim_end() {
            return None;
        }
        let mut lines = body.lines();
        (lines.next()? == "badgemaxxing achievements v1").then_some(())?;
        let checks = lines.next()?.strip_prefix("checks=")?.parse().ok()?;
        let mut earned = BTreeMap::new();
        for line in lines {
            let mut f = line.splitn(3, '|');
            let (id, at, repo) = (f.next()?, f.next()?.parse().ok()?, f.next()?);
            find(id)?;
            earned.insert(
                id.to_string(),
                Earned {
                    at,
                    repo: repo.into(),
                },
            );
        }
        Some(Achievements { earned, checks })
    }
}

/// Every achievement unlocked, secret one included (the `all-trophies` dev build).
pub fn everything(at: f64) -> Achievements {
    let mut a = Achievements {
        checks: CHECKS_NEEDED,
        ..Achievements::default()
    };
    for x in &ALL {
        a.unlock(x.id, at, "");
    }
    a
}

/// The disguised second copy: the same signed text, as hex.
pub fn to_backup(a: &Achievements) -> String {
    a.to_storage().bytes().map(|b| format!("{b:02x}")).collect()
}

fn from_backup(hex: &str) -> Option<Achievements> {
    let bytes: Option<Vec<u8>> = (0..hex.len())
        .step_by(2)
        .map(|i| {
            hex.get(i..i + 2)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        })
        .collect();
    Achievements::from_storage(&String::from_utf8(bytes?).ok()?)
}

/// What loading found.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub achievements: Achievements,
    /// The save had been edited: it was rolled back to the last good state.
    pub tampered: bool,
}

/// Load from the saved text and its backup (either may be missing).
///
/// A good save wins. An edited one is rolled back to the backup (or to nothing)
/// and flagged. A missing save with a good backup (someone cleared one key) is
/// quietly restored.
pub fn load(main: Option<&str>, backup: Option<&str>, now: f64) -> Loaded {
    let restored = backup.and_then(from_backup).unwrap_or_default();
    match main {
        None => Loaded {
            achievements: restored,
            tampered: false,
        },
        Some(text) => match Achievements::from_storage(text) {
            Some(achievements) => Loaded {
                achievements,
                tampered: false,
            },
            None => {
                let mut achievements = restored;
                achievements.unlock(HACKER, now, "");
                Loaded {
                    achievements,
                    tampered: true,
                }
            }
        },
    }
}

/// A keyed fingerprint of the saved text: two FNV-1a passes with different keys.
/// It isn't cryptography, just enough that an edit by hand doesn't verify.
fn sign(body: &str) -> String {
    let pass = |key: &str, seed: u64| {
        let mut h = seed;
        for b in key.bytes().chain(body.bytes()).chain(key.bytes().rev()) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h
    };
    format!(
        "{:016x}{:016x}",
        pass("maxx/achv/7c1e", 0xcbf2_9ce4_8422_2325),
        pass("asc3nd/f093", 0x84222325_cbf29ce4)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> Achievements {
        let mut a = Achievements::default();
        a.checked(3, "vitejs/vite", 1000.0);
        a.unlock("copy", 2000.0, "");
        a
    }

    #[test]
    fn checking_a_readme_unlocks_its_levels_and_counts() {
        let mut a = Achievements::default();
        let new: Vec<_> = a.checked(2, "o/r", 1.0).iter().map(|x| x.id).collect();
        assert_eq!(new, vec!["level1", "level2"]);
        assert_eq!(a.earned["level2"].repo, "o/r");
        // again: nothing new, but it counts
        assert!(a.checked(2, "o/r", 2.0).is_empty());
        assert_eq!(a.checks, 2);
        // the inspector needs exactly 4
        a.checked(0, "x/y", 3.0);
        assert!(!a.has("checks"));
        a.checked(0, "x/y", 4.0);
        assert!(a.has("checks"));
        assert_eq!(a.progress(), (3, 13));
    }

    #[test]
    fn saves_round_trip() {
        let a = some();
        assert_eq!(Achievements::from_storage(&a.to_storage()), Some(a.clone()));
        assert_eq!(
            load(Some(&a.to_storage()), Some(&to_backup(&a)), 9.0).achievements,
            a
        );
    }

    #[test]
    fn an_edited_save_is_rolled_back_and_answered() {
        let good = some();
        let backup = to_backup(&good);
        // someone adds the top level by hand
        let edited = good
            .to_storage()
            .replace("checks=1", "checks=1\nlevel6|5|me/x");
        let l = load(Some(&edited), Some(&backup), 9.0);
        assert!(l.tampered);
        assert!(!l.achievements.has("level6"));
        assert!(l.achievements.has("level3") && l.achievements.has(HACKER));
        // or writes their own text from scratch
        let forged = "badgemaxxing achievements v1\nchecks=99\nlevel6|1|x\nsig=0000\n";
        let l = load(Some(forged), Some(&backup), 9.0);
        assert!(l.tampered && !l.achievements.has("level6"));
        // and if the backup was edited too, they're back to just the hacker badge
        let l = load(Some(forged), Some("deadbeef"), 9.0);
        assert!(l.tampered);
        assert_eq!(
            l.achievements.earned.keys().collect::<Vec<_>>(),
            vec![HACKER]
        );
    }

    #[test]
    fn each_says_how_it_was_earned() {
        let mut a = Achievements::default();
        a.checked(2, "vitejs/vite", 1.0);
        a.unlock("trick", 2.0, "");
        let line = |id: &str| find(id).unwrap().how_earned(&a.earned[id]);
        assert_eq!(line("level2"), "Reached with vitejs/vite");
        assert_eq!(line("trick"), "Clicked the logo");
        for x in &ALL {
            assert!(
                !x.done.is_empty() && x.done.len() <= 32,
                "{}: keep it short",
                x.id
            );
        }
        // the inspector's line matches what it takes
        assert!(find("checks")
            .unwrap()
            .done
            .contains(&CHECKS_NEEDED.to_string()));
    }

    #[test]
    fn the_dev_build_has_everything() {
        let all = everything(1.0);
        assert!(ALL.iter().all(|x| all.has(x.id)));
        assert_eq!(all.progress(), (13, 13));
    }

    #[test]
    fn a_missing_save_is_restored_quietly() {
        let good = some();
        let l = load(None, Some(&to_backup(&good)), 9.0);
        assert!(!l.tampered);
        assert_eq!(l.achievements, good);
        assert_eq!(load(None, None, 9.0).achievements, Achievements::default());
    }

    #[test]
    fn every_achievement_has_a_badge_with_an_address() {
        assert_eq!(ALL.iter().filter(|a| a.secret).count(), 1);
        let mut paths = Vec::new();
        for a in &ALL {
            assert!(render_badge(a, None).is_some(), "{}", a.id);
            paths.push(badge_path(a).unwrap_or_else(|| panic!("{}", a.id)));
        }
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), ALL.len(), "two achievements share a badge");
    }
}
