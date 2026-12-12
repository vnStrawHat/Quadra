//! The part of HTML a README uses (specs/13, "Markdown"): its tags read once, left to right,
//! its attributes and its entities; `block` reads a block of it.

mod block;

use std::borrow::Cow;

pub(crate) use block::{Html, blocks};

/// A piece of a text of HTML.
pub(crate) enum Piece<'a> {
    Text(&'a str),
    /// A tag: its name in lower case, whether it closes, and what follows the name.
    Tag {
        name: String,
        close: bool,
        attrs: &'a str,
    },
    /// A comment, a declaration: nothing shows.
    Nothing,
}

/// The pieces of `s`, in order. A `<` that opens no tag is text; one with no `>` after it
/// is text, and so is every `<` after it: the text is read once.
pub(crate) fn pieces(s: &str) -> Vec<Piece<'_>> {
    let (b, mut out, mut i, mut text, mut no_close) = (s.as_bytes(), Vec::new(), 0, 0, false);
    while i < b.len() {
        let Some(at) = s[i..].find('<').map(|at| i + at) else { break };
        let rest = &s[at..];
        let (close, name_at) = if rest.starts_with("</") { (true, at + 2) } else { (false, at + 1) };
        let named = b.get(name_at).is_some_and(u8::is_ascii_alphabetic);
        let end = if rest.starts_with("<!--") {
            Some(s[at + 4..].find("-->").map_or(s.len(), |end| at + 4 + end + 3))
        } else if (named || rest.starts_with("<!") || rest.starts_with("<?")) && !no_close {
            let end = s[at..].find('>').map(|end| at + end + 1);
            no_close = end.is_none();
            end
        } else {
            None
        };
        let Some(end) = end else {
            i = at + 1;
            continue;
        };
        out.extend((text < at).then(|| Piece::Text(&s[text..at])));
        out.push(if named {
            let len = b[name_at..end].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'-').count();
            let attrs = s[name_at + len..end - 1].trim_end_matches('/');
            Piece::Tag { name: s[name_at..name_at + len].to_ascii_lowercase(), close, attrs }
        } else {
            Piece::Nothing
        });
        (i, text) = (end, end);
    }
    out.extend((text < s.len()).then(|| Piece::Text(&s[text..])));
    out
}

/// The value of an attribute, quoted or not, with its entities.
pub(crate) fn attr(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(name).map(|at| from + at) {
        from = at + name.len();
        let before_ok = at == 0 || lower.as_bytes()[at - 1].is_ascii_whitespace();
        let rest = lower[from..].trim_start();
        if !before_ok || !rest.starts_with('=') {
            continue;
        }
        let value = attrs[attrs.len() - rest.len() + 1..].trim_start();
        let value = match value.chars().next() {
            Some(q @ ('"' | '\'')) => value[1..].split(q).next().unwrap_or(""),
            _ => value.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or(""),
        };
        return Some(entities(value).into_owned());
    }
    None
}

/// The characters of the entities GitHub's READMEs use, and of every number.
pub(crate) fn entities(s: &str) -> Cow<'_, str> {
    if !s.contains('&') {
        return Cow::Borrowed(s);
    }
    let (mut out, mut rest) = (String::new(), s);
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest[1..].find(';').map(|end| end + 1).filter(|&end| end <= 32);
        let said = end.and_then(|end| entity(&rest[1..end]));
        match (said, end) {
            (Some(c), Some(end)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn entity(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        return Some(char::from_u32(code).filter(|c| *c != '\0').unwrap_or('\u{FFFD}'));
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{A0}',
        "copy" => '©',
        "reg" => '®',
        "trade" => '™',
        "hellip" => '…',
        "mdash" => '—',
        "ndash" => '–',
        "laquo" => '«',
        "raquo" => '»',
        "middot" => '·',
        "bull" => '•',
        "deg" => '°',
        "plusmn" => '±',
        "times" => '×',
        "divide" => '÷',
        "euro" => '€',
        "pound" => '£',
        "yen" => '¥',
        "cent" => '¢',
        "sect" => '§',
        "para" => '¶',
        "larr" => '←',
        "rarr" => '→',
        "uarr" => '↑',
        "darr" => '↓',
        "harr" => '↔',
        "ensp" => '\u{2002}',
        "emsp" => '\u{2003}',
        "thinsp" => '\u{2009}',
        "zwj" => '\u{200D}',
        "zwnj" => '\u{200C}',
        _ => return None,
    })
}
