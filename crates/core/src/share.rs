//! The text people copy: Markdown / HTML / URL snippets, and catalog rows.

use crate::render::{escape_xml, BadgeOpts};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    #[default]
    Markdown,
    Html,
    Url,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Markdown, Format::Html, Format::Url];

    /// The `<option value>` used in the page.
    pub fn value(self) -> &'static str {
        match self {
            Format::Markdown => "markdown",
            Format::Html => "html",
            Format::Url => "url",
        }
    }

    pub fn from_value(v: &str) -> Format {
        Format::ALL
            .into_iter()
            .find(|f| f.value() == v)
            .unwrap_or_default()
    }
}

/// `label: message`, or just the message when there is no label.
pub fn alt_text(label: &str, message: &str) -> String {
    if label.is_empty() {
        message.to_string()
    } else {
        format!("{label}: {message}")
    }
}

/// The snippet to paste for a badge URL.
pub fn snippet(format: Format, url: &str, alt: &str) -> String {
    match format {
        Format::Url => url.to_string(),
        Format::Html => format!(
            "<img src=\"{}\" alt=\"{}\">",
            escape_xml(url),
            escape_xml(alt)
        ),
        Format::Markdown => {
            let alt = alt
                .replace('\\', "\\\\")
                .replace('[', "\\[")
                .replace(']', "\\]");
            // brackets in a URL would end the Markdown link early, or open one that never
            // ends (GitHub pairs them up), so both are written encoded
            format!("![{alt}]({})", url.replace('(', "%28").replace(')', "%29"))
        }
    }
}

/// One line for `data/community.txt`: `label|message|color|emoji|author`.
/// Trailing empty fields are dropped. `|` is the separator, so it can't appear in the text.
pub fn catalog_row(o: &BadgeOpts, author: &str) -> Result<String, String> {
    let get = |v: &Option<String>| v.as_deref().unwrap_or("").trim().to_string();

    // hex colors are written with a leading #, names (red, brightgreen...) as they are
    let color = get(&o.color);
    let digits = color.trim_start_matches('#');
    let is_hex =
        (digits.len() == 3 || digits.len() == 6) && digits.bytes().all(|b| b.is_ascii_hexdigit());
    let color = if is_hex { format!("#{digits}") } else { color };

    let mut fields = vec![
        get(&o.label),
        get(&o.message),
        color,
        // a brand logo is written `@name` in the emoji field
        match get(&o.logo) {
            l if !l.is_empty() => format!("@{l}"),
            _ => get(&o.emoji),
        },
        author.trim().to_string(),
    ];
    if fields.iter().any(|f| f.contains('|')) {
        return Err(
            "The catalog format uses \"|\" as a separator, so it can't be in the text".into(),
        );
    }
    if fields[1].is_empty() {
        return Err("A badge needs a message".into());
    }
    while fields.last().is_some_and(|f| f.is_empty()) {
        fields.pop();
    }
    Ok(fields.join("|"))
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
    fn snippets() {
        let url = "https://x.test/badge/a-b-red.svg";
        assert_eq!(snippet(Format::Url, url, "a: b"), url);
        assert_eq!(
            snippet(Format::Markdown, url, "a: b"),
            format!("![a: b]({url})")
        );
        assert_eq!(
            snippet(Format::Html, url, "a: b"),
            format!("<img src=\"{url}\" alt=\"a: b\">")
        );
    }

    #[test]
    fn snippets_are_escaped() {
        assert_eq!(
            snippet(Format::Html, "https://x/b.svg?a=1&b=2", "say \"hi\" <b>"),
            "<img src=\"https://x/b.svg?a=1&amp;b=2\" alt=\"say &quot;hi&quot; &lt;b&gt;\">"
        );
        assert_eq!(
            snippet(Format::Markdown, "https://x/(a).svg", "[x] \\ y"),
            "![\\[x\\] \\\\ y](https://x/%28a%29.svg)"
        );
    }

    #[test]
    fn formats_round_trip_through_their_option_value() {
        for f in Format::ALL {
            assert_eq!(Format::from_value(f.value()), f);
        }
        assert_eq!(Format::from_value("nonsense"), Format::Markdown);
    }

    #[test]
    fn alt_text_with_and_without_label() {
        assert_eq!(alt_text("build", "passing"), "build: passing");
        assert_eq!(alt_text("", "solo"), "solo");
    }

    #[test]
    fn catalog_rows() {
        assert_eq!(
            catalog_row(&opts("vibes", "immaculate", "#ec4899"), "me").unwrap(),
            "vibes|immaculate|#ec4899||me"
        );
        assert_eq!(
            catalog_row(&opts("", "solo", "blue"), "").unwrap(),
            "|solo|blue"
        );
        let with_emoji = BadgeOpts {
            emoji: Some("✨".into()),
            ..opts("a", "b", "red")
        };
        assert_eq!(catalog_row(&with_emoji, "").unwrap(), "a|b|red|✨");
        assert!(catalog_row(&opts("a|b", "c", "red"), "").is_err());
        assert!(catalog_row(&opts("a", "", "red"), "").is_err());
    }

    #[test]
    fn catalog_rows_parse_back_into_the_catalog() {
        use crate::catalog::Catalog;
        let row = catalog_row(&opts("vibes", "immaculate", "ec4899"), "me").unwrap();
        let c = Catalog::parse("", &row).unwrap();
        assert_eq!(c.badges[0].color, "#ec4899");
        assert_eq!(c.badges[0].author, "me");
    }
}
