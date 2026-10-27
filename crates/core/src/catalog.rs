//! The built-in and community badge lists.
//!
//! Both live in plain text files (`data/catalog.txt`, `data/community.txt`) that
//! are compiled into the binary, so adding a badge is a one-line pull request.
//! The files are parsed lazily and validated by the tests, so a malformed row
//! can't reach a release.

use std::sync::OnceLock;

use crate::render::{is_valid_color, BadgeOpts};

const BUILTIN: &str = include_str!("../data/catalog.txt");
const COMMUNITY: &str = include_str!("../data/community.txt");

pub const COMMUNITY_ID: &str = "community";
const COMMUNITY_TITLE: &str = "Community-made";
const COMMUNITY_COLOR: &str = "#ec4899";

pub const MAX_LABEL: usize = 60;
pub const MAX_MESSAGE: usize = 100;
pub const MAX_EMOJI: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub title: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    pub label: String,
    pub message: String,
    /// As written in the data file: a name (`brightgreen`) or hex (`#ec4899`).
    pub color: String,
    /// An emoji, or `@name` for a brand logo (see [`crate::logos`]).
    pub emoji: String,
    /// Category id.
    pub category: String,
    /// Only community badges have one.
    pub author: String,
    /// For a unique badge (see [`crate::unique`]): its slug. It's drawn by hand, so it
    /// can't be opened in the editor.
    pub unique: String,
}

impl Badge {
    pub fn opts(&self, style: &str) -> BadgeOpts {
        let (emoji, logo) = match self.logo() {
            Some(l) => (String::new(), Some(l.to_string())),
            None => (self.emoji.clone(), None),
        };
        BadgeOpts {
            label: Some(self.label.clone()),
            message: Some(self.message.clone()),
            color: Some(self.color.clone()),
            label_color: None,
            style: Some(style.to_string()),
            emoji: Some(emoji),
            logo,
            ..Default::default()
        }
    }

    /// The brand logo, when the emoji field is `@name`.
    pub fn logo(&self) -> Option<&str> {
        self.emoji.strip_prefix('@')
    }

    /// Screen-reader / alt text: `label: message`, or just the message.
    pub fn alt(&self) -> String {
        crate::share::alt_text(&self.label, &self.message)
    }
}

#[derive(Debug, Clone)]
pub struct Catalog {
    pub categories: Vec<Category>,
    pub badges: Vec<Badge>,
}

fn too_long(s: &str, max: usize) -> bool {
    s.chars().count() > max
}

fn check_row(line_no: usize, file: &str, b: &Badge) -> Result<(), String> {
    let at = format!("{file}:{line_no}");
    if b.message.is_empty() {
        return Err(format!("{at}: message is required"));
    }
    if too_long(&b.message, MAX_MESSAGE) {
        return Err(format!("{at}: message is over {MAX_MESSAGE} characters"));
    }
    if too_long(&b.label, MAX_LABEL) {
        return Err(format!("{at}: label is over {MAX_LABEL} characters"));
    }
    match b.logo() {
        Some(name) if crate::logos::find(name).is_none() => {
            return Err(format!(
                "{at}: '@{name}' is not a known logo (see data/logos.txt)"
            ));
        }
        Some(_) => {}
        None if too_long(&b.emoji, MAX_EMOJI) => {
            return Err(format!("{at}: emoji is over {MAX_EMOJI} characters"));
        }
        None => {}
    }
    if !is_valid_color(&b.color) {
        return Err(format!(
            "{at}: '{}' is not a color (use hex like #ec4899 or a name like brightgreen)",
            b.color
        ));
    }
    Ok(())
}

impl Catalog {
    /// Parse the two data files. Errors name the file and line.
    pub fn parse(builtin: &str, community: &str) -> Result<Catalog, String> {
        let mut categories: Vec<Category> = Vec::new();
        let mut badges = Vec::new();

        for (i, raw) in builtin.lines().enumerate() {
            let line_no = i + 1;
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(header) = line.strip_prefix("##") {
                let f: Vec<&str> = header.split('|').map(str::trim).collect();
                let [id, title, color] = f.as_slice() else {
                    return Err(format!(
                        "catalog.txt:{line_no}: category needs 'id | Title | color'"
                    ));
                };
                if id.is_empty() || title.is_empty() || !is_valid_color(color) {
                    return Err(format!("catalog.txt:{line_no}: bad category header"));
                }
                if categories.iter().any(|c| c.id == *id) || *id == COMMUNITY_ID {
                    return Err(format!("catalog.txt:{line_no}: duplicate category '{id}'"));
                }
                categories.push(Category {
                    id: id.to_string(),
                    title: title.to_string(),
                    color: color.to_string(),
                });
                continue;
            }
            if line.starts_with('#') {
                continue; // comment
            }
            let Some(cat) = categories.last() else {
                return Err(format!("catalog.txt:{line_no}: badge before any category"));
            };
            // `!slug`: a unique badge, which says and looks like what unique.rs draws
            if let Some(slug) = line.strip_prefix('!') {
                let Some(e) = crate::unique::find(slug.trim()) else {
                    return Err(format!(
                        "catalog.txt:{line_no}: no unique badge '{}'",
                        slug.trim()
                    ));
                };
                badges.push(Badge {
                    label: e.label.to_string(),
                    message: e.message.to_string(),
                    color: e.color.to_string(),
                    emoji: String::new(),
                    category: cat.id.clone(),
                    author: String::new(),
                    unique: e.slug.to_string(),
                });
                continue;
            }
            let f: Vec<&str> = line.split('|').map(str::trim).collect();
            if f.len() < 2 || f.len() > 4 {
                return Err(format!(
                    "catalog.txt:{line_no}: expected 'label | message | color | emoji'"
                ));
            }
            let color = f
                .get(2)
                .copied()
                .filter(|c| !c.is_empty())
                .unwrap_or(&cat.color);
            let badge = Badge {
                label: f[0].to_string(),
                message: f[1].to_string(),
                color: color.to_string(),
                emoji: f.get(3).copied().unwrap_or("").to_string(),
                category: cat.id.clone(),
                author: String::new(),
                unique: String::new(),
            };
            check_row(line_no, "catalog.txt", &badge)?;
            badges.push(badge);
        }

        let mut any_community = false;
        for (i, raw) in community.lines().enumerate() {
            let line_no = i + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let f: Vec<&str> = line.split('|').map(str::trim).collect();
            if f.len() > 5 {
                return Err(format!(
                    "community.txt:{line_no}: expected 'label | message | color | emoji | author'"
                ));
            }
            let get = |n: usize| f.get(n).copied().unwrap_or("");
            let badge = Badge {
                label: get(0).to_string(),
                message: get(1).to_string(),
                color: if get(2).is_empty() {
                    COMMUNITY_COLOR
                } else {
                    get(2)
                }
                .to_string(),
                emoji: get(3).to_string(),
                category: COMMUNITY_ID.to_string(),
                author: get(4).to_string(),
                unique: String::new(),
            };
            check_row(line_no, "community.txt", &badge)?;
            badges.push(badge);
            any_community = true;
        }
        if any_community {
            categories.push(Category {
                id: COMMUNITY_ID.into(),
                title: COMMUNITY_TITLE.into(),
                color: COMMUNITY_COLOR.into(),
            });
        }
        Ok(Catalog { categories, badges })
    }

    /// The embedded catalog. Panics only if the data files are malformed,
    /// which `cargo test` rules out.
    pub fn get() -> &'static Catalog {
        static CATALOG: OnceLock<Catalog> = OnceLock::new();
        CATALOG.get_or_init(|| {
            Catalog::parse(BUILTIN, COMMUNITY).unwrap_or_else(|e| panic!("bad catalog data: {e}"))
        })
    }

    pub fn count_in(&self, category: &str) -> usize {
        self.badges
            .iter()
            .filter(|b| b.category == category)
            .count()
    }

    pub fn find(&self, label: &str, message: &str) -> Option<&Badge> {
        self.badges
            .iter()
            .find(|b| b.label == label && b.message == message)
    }

    /// Indices of the badges matching a category (`None` = all) and a search
    /// query (case-insensitive, matched against label, message and category).
    pub fn search(&self, category: Option<&str>, query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        self.badges
            .iter()
            .enumerate()
            .filter(|(_, b)| category.is_none_or(|c| b.category == c))
            .filter(|(_, b)| {
                q.is_empty()
                    || format!(
                        "{} {} {} {}",
                        b.label,
                        b.message,
                        b.category,
                        if b.unique.is_empty() { "" } else { "unique" }
                    )
                    .to_lowercase()
                    .contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_data_is_valid_and_big() {
        let c = Catalog::parse(BUILTIN, COMMUNITY).expect("data files must parse");
        assert!(c.badges.len() >= 300, "only {} badges", c.badges.len());
        assert_eq!(c.categories.len(), 14, "13 built-in categories + community");
        assert_eq!(c.categories.last().unwrap().id, COMMUNITY_ID);
        // every badge belongs to a declared category
        for b in &c.badges {
            assert!(c.categories.iter().any(|cat| cat.id == b.category), "{b:?}");
        }
    }

    #[test]
    fn the_original_catalog_plus_the_tech_stack() {
        let c = Catalog::get();
        // the 318 badges ported from the JS catalog, the one-field tech stack badges,
        // and the newer Maxxing ones: 14 badges and every unique badge
        assert_eq!(
            c.badges.len(),
            318 + c.count_in("techstack") + 14 + crate::unique::BADGES.len()
        );
        // every unique badge is in the gallery once
        for e in &crate::unique::BADGES {
            assert_eq!(
                c.badges.iter().filter(|b| b.unique == e.slug).count(),
                1,
                "{}",
                e.slug
            );
        }
        assert!(c.count_in("techstack") >= 60);
        assert_eq!(c.count_in("status"), 31);
        assert_eq!(c.count_in("stack"), 47);
        assert_eq!(c.count_in(COMMUNITY_ID), 1);
    }

    #[test]
    fn label_message_pairs_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for b in &Catalog::get().badges {
            assert!(
                seen.insert((b.label.clone(), b.message.clone())),
                "duplicate badge {} / {}",
                b.label,
                b.message
            );
        }
    }

    #[test]
    fn colors_default_to_the_category_color() {
        let c = Catalog::get();
        let mit = c.find("license", "MIT").unwrap();
        assert_eq!(mit.color, "#0969da");
        let passing = c.find("build", "passing").unwrap();
        assert_eq!(passing.color, "brightgreen");
    }

    #[test]
    fn search_filters_by_category_and_text() {
        let c = Catalog::get();
        assert_eq!(c.search(None, "").len(), c.badges.len());
        assert_eq!(c.search(Some("license"), "").len(), c.count_in("license"));
        let rust = c.search(None, "  RUST ");
        assert!(!rust.is_empty());
        assert!(rust.iter().all(
            |&i| format!("{} {}", c.badges[i].label, c.badges[i].message)
                .to_lowercase()
                .contains("rust")
                || c.badges[i].category.contains("rust")
        ));
        assert!(c.search(Some("license"), "rust").is_empty());
        assert!(c.search(None, "zzzz-no-such-badge").is_empty());
    }

    #[test]
    fn logos_in_the_catalog() {
        let c = Catalog::parse("## t | T | blue\n|Rust|#000000|@rust\n", "").unwrap();
        let o = c.badges[0].opts("flat");
        assert_eq!(o.logo.as_deref(), Some("rust"));
        assert_eq!(o.emoji.as_deref(), Some(""));
        let err = Catalog::parse("## t | T | blue\n|X|#000|@nope\n", "").unwrap_err();
        assert!(
            err.contains("catalog.txt:2") && err.contains("@nope"),
            "{err}"
        );
    }

    #[test]
    fn parse_reports_file_and_line() {
        let bad = |b: &str, c: &str| Catalog::parse(b, c).unwrap_err();
        assert!(bad("## a | A | red\nx|\n", "").contains("catalog.txt:2: message is required"));
        assert!(bad("## a | A | red\nx|y|not a color\n", "").contains("not a color"));
        assert!(bad("x|y\n", "").contains("before any category"));
        assert!(bad("## a | A | red\n## a | B | red\n", "").contains("duplicate"));
        assert!(bad("## a | A | red\na|b|c|d|e\n", "").contains("expected"));
        assert!(bad("", "|\n").contains("community.txt:1: message is required"));
        assert!(bad("", &format!("a|{}\n", "m".repeat(101))).contains("over 100"));
        assert!(bad("", &format!("{}|m\n", "l".repeat(61))).contains("over 60"));
    }

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        let c = Catalog::parse("# hi\n\n## a | A | red\n# c\nx|y\n", "# c\n\n|z\n").unwrap();
        assert_eq!(c.badges.len(), 2);
        assert_eq!(c.badges[1].message, "z");
        assert_eq!(c.badges[1].color, COMMUNITY_COLOR);
    }

    #[test]
    fn emoji_and_author_columns() {
        let c = Catalog::parse("## a | A | red\nx|y|blue|🔥\n", "l|m|#abc|✨|someone\n").unwrap();
        assert_eq!(c.badges[0].emoji, "🔥");
        assert_eq!(c.badges[1].author, "someone");
        assert_eq!(c.badges[1].alt(), "l: m");
    }
}
