//! Brand logos for `?logo=<name>`, from Simple Icons (`data/logos.txt`, compiled in).

use std::sync::OnceLock;

/// One brand: the name used in links, its display title, brand color, and a 24×24 path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logo {
    pub name: &'static str,
    pub title: &'static str,
    pub color: &'static str,
    pub path: &'static str,
}

const DATA: &str = include_str!("../data/logos.txt");

/// Every logo, in the order of the data file.
pub fn all() -> &'static [Logo] {
    static LOGOS: OnceLock<Vec<Logo>> = OnceLock::new();
    LOGOS.get_or_init(|| {
        DATA.lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|l| {
                let f: Vec<&'static str> = l.splitn(4, '|').collect();
                let [name, title, color, path] = f[..] else {
                    panic!("data/logos.txt: bad line {l:?}");
                };
                Logo {
                    name,
                    title,
                    color,
                    path,
                }
            })
            .collect()
    })
}

/// A logo by its link name or title, ignoring case and spaces (`rust`, `Node.js`, `nodedotjs`).
pub fn find(name: &str) -> Option<&'static Logo> {
    let key = |s: &str| {
        s.chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let wanted = key(name);
    if wanted.is_empty() {
        return None;
    }
    all()
        .iter()
        .find(|l| l.name == wanted || key(l.title) == wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_file_is_sound() {
        let logos = all();
        assert!(logos.len() >= 100, "{}", logos.len());
        for l in logos {
            assert!(
                l.name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
                "{}",
                l.name
            );
            assert!(l.color.len() == 7 && l.color.starts_with('#'), "{}", l.name);
            // only path commands and numbers, so it can't break out of the SVG
            assert!(
                l.path
                    .bytes()
                    .all(|b| b"MmLlHhVvCcSsQqTtAaZz0123456789.,- ".contains(&b)),
                "{}",
                l.name
            );
        }
        let mut names: Vec<_> = logos.iter().map(|l| l.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), logos.len(), "duplicate names");
    }

    #[test]
    fn finding_logos() {
        assert_eq!(find("rust").unwrap().title, "Rust");
        assert_eq!(find("RUST").unwrap().name, "rust");
        assert_eq!(find("Node.js").unwrap().name, "nodedotjs");
        assert_eq!(find("github actions").unwrap().name, "githubactions");
        assert!(find("not-a-brand").is_none());
        assert!(find("").is_none());
    }
}
