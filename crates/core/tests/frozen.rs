//! Version 1 is frozen. `frozen_v1.txt` holds links with a fingerprint of the
//! exact SVG each one draws; if one changes, badges already in people's READMEs
//! would change. Don't edit or delete lines to make this pass: make the change
//! a new version instead (see `render::VERSION`).
//!
//! New links (say, for a new animation) are added with
//! `cargo test -p badgemaxxing-core --test frozen -- --ignored`, which only
//! appends: lines already in the file are never rewritten.

use std::{collections::BTreeMap, fs, path::PathBuf};

use badgemaxxing_core::{
    render,
    render::Anim,
    uri::{parse_request, Parsed},
    STYLES,
};

/// FNV-1a, 64 bit: a small, stable fingerprint of an SVG.
fn fingerprint(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn draw(url: &str) -> String {
    let (path, query) = url
        .split_once('?')
        .map_or((url, None), |(p, q)| (p, Some(q)));
    let Parsed::Badge(opts) = parse_request(path, query) else {
        panic!("{url} is not a badge link");
    };
    render(&opts)
}

/// The links version 1 promises to keep: every animation in every style, with
/// and without a label, with the options, next to its neighbour, and all at once.
fn links() -> Vec<String> {
    let mut out = Vec::new();
    for a in Anim::ALL {
        for style in STYLES {
            for text in ["build-passing-44cc11", "%E2%9C%A8_solo-ec4899"] {
                out.push(format!(
                    "/badge/v1/{text}.svg?style={style}&anim={}",
                    a.name()
                ));
            }
        }
        out.push(format!(
            "/badge/v1/build-passing-44cc11.svg?size=1.5&anim={}&speed=2&compact=1",
            a.name()
        ));
    }
    for pair in Anim::ALL.windows(2) {
        out.push(format!(
            "/badge/v1/vibes-immaculate-ec4899.svg?anim={},{}",
            pair[0].name(),
            pair[1].name()
        ));
    }
    // brand logos: one field and with a label, auto and brand colored, still and animated
    for style in STYLES {
        out.push(format!("/badge/v1/Rust-000000.svg?style={style}&logo=rust"));
        out.push(format!(
            "/badge/v1/built_with-Python-3776ab.svg?style={style}&logo=python&logoColor=brand"
        ));
    }
    out.push("/badge/v1/JavaScript-f7df1e.svg?logo=javascript&anim=shine".to_string());
    out.push("/badge/v1/Docker-2496ed.svg?style=for-the-badge&logo=docker&anim=torch".to_string());
    let all: Vec<_> = Anim::ALL.iter().map(|a| a.name()).collect();
    for style in STYLES {
        out.push(format!(
            "/badge/v1/all-of_them-8250df.svg?style={style}&anim={}",
            all.join(",")
        ));
    }
    out
}

fn file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/frozen_v1.txt")
}

/// `fingerprint link` per line; `#` lines are comments.
fn frozen() -> BTreeMap<String, String> {
    fs::read_to_string(file())
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (hash, url) = l.split_once(' ').expect("`fingerprint link` per line");
            (url.to_string(), hash.to_string())
        })
        .collect()
}

#[test]
fn version_1_badges_never_change() {
    let frozen = frozen();
    assert!(frozen.len() >= 600, "only {} frozen links", frozen.len());
    let changed: Vec<_> = frozen
        .iter()
        .filter(|(url, hash)| fingerprint(&draw(url)) != **hash)
        .map(|(url, _)| url.as_str())
        .collect();
    assert!(
        changed.is_empty(),
        "{} version 1 badges changed (make the change a new version instead):\n{}",
        changed.len(),
        changed
            .iter()
            .take(10)
            .copied()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn every_animation_is_frozen() {
    let frozen = frozen();
    let missing: Vec<_> = links()
        .into_iter()
        .filter(|l| !frozen.contains_key(l))
        .collect();
    assert!(
        missing.is_empty(),
        "{} links aren't frozen yet; add them with\n  cargo test -p badgemaxxing-core --test frozen -- --ignored\nfirst: {}",
        missing.len(),
        missing[0]
    );
}

#[test]
#[ignore = "writes tests/frozen_v1.txt; run on purpose when adding animations"]
fn add_new_links_to_the_frozen_file() {
    let frozen = frozen();
    let mut text = fs::read_to_string(file()).unwrap_or_else(|_| {
        "# Version 1 badges: `fingerprint link`. Append-only; see tests/frozen.rs.\n".to_string()
    });
    let mut added = 0;
    for url in links() {
        if !frozen.contains_key(&url) {
            text.push_str(&format!("{} {url}\n", fingerprint(&draw(&url))));
            added += 1;
        }
    }
    fs::write(file(), text).unwrap();
    println!("added {added} links");
}
