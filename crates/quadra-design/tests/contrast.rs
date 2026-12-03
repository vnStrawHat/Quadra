//! The contrast of the bundled themes (specs/design/color.md, rule 6; issue #56): words on
//! every plane they stand on, the marks and the borders that carry a state, by the relative
//! luminance of WCAG. What is let off is named here, with the least it must still reach.

use quadra_design::{KitTheme, dark, light, token};
use quadra_prim::Color;
use quadra_tree::Token;

/// The planes words stand on: the content, a panel, what floats, the window's frame.
const PLANES: [Token; 4] = [token::CANVAS, token::PANEL, token::OVERLAY_BG, token::CHROME];
/// Colours that are the colour of words: feedback, a status's word, a kind's.
const WORDS: [Token; 18] = [
    token::OK,
    token::WARN,
    token::ERROR,
    token::INFO,
    token::ACCENT_TEXT,
    token::RUNNING,
    token::PENDING,
    token::FAILED,
    token::SUCCEEDED,
    token::TERMINATING,
    token::UNKNOWN,
    token::HUE_RED,
    token::HUE_ORANGE,
    token::HUE_YELLOW,
    token::HUE_GREEN,
    token::HUE_CYAN,
    token::HUE_BLUE,
    token::HUE_PURPLE,
];

/// A role's name in a theme file.
fn key(role: Token) -> &'static str {
    token::NAMES[role.0 as usize]
}

/// `top` laid over `under`, which is opaque.
fn over(top: Color, under: Color) -> Color {
    let mix = |t: f32, u: f32| t * top.a + u * (1.0 - top.a);
    Color { r: mix(top.r, under.r), g: mix(top.g, under.g), b: mix(top.b, under.b), a: 1.0 }
}

fn luminance(c: Color) -> f32 {
    let linear = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

/// The contrast of a colour on a ground, the colour laid over it first.
fn contrast(color: Color, ground: Color) -> f32 {
    let (a, b) = (luminance(over(color, ground)), luminance(ground));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// What is under `least` among `colors` on `grounds`, said as lines.
fn under(
    theme: &KitTheme,
    colors: &[Token],
    grounds: &[(String, Color)],
    least: f32,
    said: &mut Vec<String>,
) {
    for &color in colors {
        for (name, ground) in grounds {
            let is = contrast(theme.color(color), *ground);
            // A hundredth is let go: the colours are rounded to 8 bits.
            if is < least - 0.01 {
                said.push(format!("{} on {name} is {is:.2}, under {least}", key(color)));
            }
        }
    }
}

#[test]
fn the_words_of_the_bundled_themes_can_be_read_on_their_planes() {
    for (name, theme) in [("One Dark Pro", dark()), ("One Light", light())] {
        let canvas = theme.color(token::CANVAS);
        let plane = |token: Token| (key(token).to_string(), over(theme.color(token), canvas));
        let planes: Vec<(String, Color)> = PLANES.iter().map(|&token| plane(token)).collect();
        let panel = planes[1].1;
        let mut said = Vec::new();
        // Words: 4.5 on every plane. The quietest text is 3: it is never the only carrier.
        under(&theme, &[token::TEXT, token::TEXT_2], &planes, 4.5, &mut said);
        under(&theme, &WORDS, &planes, 4.5, &mut said);
        under(&theme, &[token::TEXT_3], &planes, 3.0, &mut said);
        // The border of the focus carries a state: 3 against its plane. So does the accent
        // where it marks what is chosen or on, which is not on the window's frame.
        under(&theme, &[token::BORDER_FOCUSED], &planes, 3.0, &mut said);
        under(&theme, &[token::ACCENT], &planes[..3], 3.0, &mut said);
        // On what is chosen (the accent's tint over a panel) plain words keep their 4.5. A
        // coloured word there, and on the tint of its own colour (a badge, a banner), is let
        // off at 3, the least of a mark: it stands by a shape or is one word of a kind.
        let chosen = vec![("a chosen row".to_string(), over(theme.color(token::ACCENT_TINT), panel))];
        under(&theme, &[token::TEXT, token::TEXT_2], &chosen, 4.5, &mut said);
        under(&theme, &WORDS, &chosen, 3.0, &mut said);
        for &color in &WORDS {
            let tint = over(theme.color(color).alpha(0.16), panel);
            under(&theme, &[color], &[(format!("its own tint, {}", key(color)), tint)], 3.0, &mut said);
        }
        // The words of the primary button: let off at 3 (color.md, "Accent and feedback").
        let accent = vec![("the accent".to_string(), over(theme.color(token::ACCENT), canvas))];
        under(&theme, &[token::TEXT_ON_ACCENT], &accent, 3.0, &mut said);
        // Not asked: a field's hairline (decisions.md), and what is disabled.
        assert!(said.is_empty(), "{name}:\n{}", said.join("\n"));
    }
}

#[test]
fn what_informs_is_not_drawn_as_what_is_chosen() {
    // Issue #57: `info` has a colour of its own, not the accent's.
    for theme in [dark(), light()] {
        assert_ne!(theme.color(token::INFO), theme.color(token::ACCENT));
        assert_ne!(theme.color(token::INFO), theme.color(token::ACCENT_TEXT));
    }
}
