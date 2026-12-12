//! What GitHub finds in the words of a document beside CommonMark: emoji by their names and
//! links that are not marked (a URL, `www.`, an e-mail address).

use std::borrow::Cow;
use std::sync::OnceLock;

use quadra_text::find_urls;

/// GitHub's names of emoji that are characters, one a line, by name (`md/src/emoji.txt`).
static NAMES: &str = include_str!("emoji.txt");

fn table() -> &'static [(&'static str, &'static str)] {
    static TABLE: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    TABLE.get_or_init(|| NAMES.lines().filter_map(|line| line.split_once(' ')).collect())
}

/// The emoji a name is, as GitHub names it.
pub fn emoji_named(name: &str) -> Option<&'static str> {
    let table = table();
    table.binary_search_by(|(own, _)| (*own).cmp(name)).ok().map(|at| table[at].1)
}

fn name_char(c: u8) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'+' | b'-')
}

/// `text` with each `:name:` GitHub knows as its emoji. A colon is looked at once.
pub(crate) fn emoji(text: &str) -> Cow<'_, str> {
    if !text.contains(':') {
        return Cow::Borrowed(text);
    }
    let (b, mut out, mut from, mut i) = (text.as_bytes(), String::new(), 0, 0);
    while let Some(at) = text[i..].find(':').map(|at| i + at) {
        let len = b[at + 1..].iter().take_while(|c| name_char(**c)).count();
        let end = at + 1 + len;
        match (len > 0 && b.get(end) == Some(&b':')).then(|| emoji_named(&text[at + 1..end])).flatten() {
            Some(said) => {
                out.push_str(&text[from..at]);
                out.push_str(said);
                (from, i) = (end + 1, end + 1);
            }
            None => i = at + 1,
        }
    }
    if from == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(&text[from..]);
    Cow::Owned(out)
}

fn local_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_' | b'+')
}

/// The e-mail addresses of a text, as GitHub links them: a name, `@`, and a domain with a dot.
fn addresses(text: &str) -> Vec<std::ops::Range<usize>> {
    let (b, mut out, mut i) = (text.as_bytes(), Vec::new(), 0);
    while let Some(at) = text[i..].find('@').map(|at| i + at) {
        let start = at - b[..at].iter().rev().take_while(|c| local_char(**c)).count();
        let mut end = at
            + 1
            + b[at + 1..]
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
                .count();
        while end > at + 1 && matches!(b[end - 1], b'.' | b'-' | b'_') {
            end -= 1;
        }
        let domain = &text[at + 1..end];
        let dotted = domain.contains('.') && !domain.starts_with('.') && !domain.contains("..");
        if start < at && dotted && !matches!(b.get(end), Some(b'@')) {
            out.push(start..end);
        }
        i = end.max(at + 1);
    }
    out
}

/// A text cut where its links are: each part, and where it leads when it is a link.
pub(crate) fn links(text: &str) -> Vec<(&str, Option<String>)> {
    let mut found: Vec<(std::ops::Range<usize>, String)> =
        find_urls(text).into_iter().map(|url| (url.range, url.url)).collect();
    if text.contains('@') {
        for range in addresses(text) {
            if !found.iter().any(|(url, _)| url.start < range.end && range.start < url.end) {
                found.push((range.clone(), format!("mailto:{}", &text[range])));
            }
        }
        found.sort_by_key(|(range, _)| range.start);
    }
    let (mut out, mut from) = (Vec::new(), 0);
    for (range, url) in found {
        out.extend((range.start > from).then(|| (&text[from..range.start], None)));
        out.push((&text[range.clone()], Some(url)));
        from = range.end;
    }
    out.extend((from < text.len() || out.is_empty()).then(|| (&text[from..], None)));
    out
}

/// A text raised (`<sup>`) or lowered (`<sub>`): its digits, signs and the letters Unicode has
/// small forms of in those; any other character is as it is.
pub(crate) fn raised(text: &str, up: bool) -> String {
    let (from, to) = if up {
        ("0123456789+-=()ni", "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿⁱ")
    } else {
        ("0123456789+-=()aehklmnopstx", "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₕₖₗₘₙₒₚₛₜₓ")
    };
    let small = |c: char| from.chars().position(|f| f == c).and_then(|k| to.chars().nth(k)).unwrap_or(c);
    text.chars().map(small).collect()
}
