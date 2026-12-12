//! What GitHub reads of a document beside the plainest Markdown (specs/13, "Markdown"):
//! each written the way READMEs write it, read as github.com shows it.

use quadra_md::{Alert, Block, Kind, Span, emoji_named, outline, parse, plain_spans};

fn spans(block: &Block) -> &[Span] {
    block.spans().unwrap_or_else(|| panic!("{:?} has no words", block.kind))
}

fn text(block: &Block) -> String {
    plain_spans(spans(block))
}

fn link<'a>(block: &'a Block, said: &str) -> Option<&'a str> {
    spans(block).iter().find(|span| span.text == said)?.link.as_deref()
}

#[test]
fn headings_are_underlined_closed_and_keep_what_ends_them() {
    let b = parse("Title\n=====\n\nSub\n---\n\n# C#\n## x ##\n#tag");
    let levels: Vec<_> =
        b.iter().map(|block| matches!(block.kind, Kind::Heading { level, .. } if level > 0)).collect();
    assert_eq!(levels, [true, true, true, true, false]);
    assert_eq!(b.iter().map(text).collect::<Vec<_>>(), ["Title", "Sub", "C#", "x", "#tag"]);
    // Two headings of one name: the second's anchor is numbered.
    let anchors: Vec<_> = outline(&parse("# A\n# A\n# A")).into_iter().map(|h| h.anchor).collect();
    assert_eq!(anchors, ["a", "a-1", "a-2"]);
}

#[test]
fn code_is_indented_or_fenced_and_a_longer_fence_holds_a_shorter() {
    let b = parse("    indented\n\n````md\n```\ninner\n```\n````");
    assert_eq!(b[0].kind, Kind::Code { lang: String::new(), text: "indented".into() });
    assert_eq!(b[1].kind, Kind::Code { lang: "md".into(), text: "```\ninner\n```".into() });
}

#[test]
fn quotes_and_items_hold_blocks() {
    let b = parse(
        "> quote\nlazy\n> - a\n>\n> ```rs\n> code\n> ```\n\n- a\n\n  second\n\n  > in an item\n- b\n  - nested",
    );
    assert_eq!(text(&b[0]), "quote lazy");
    assert!(b[..3].iter().all(|block| block.nest.quotes == 1));
    assert!(matches!(&b[2].kind, Kind::Code { lang, .. } if lang == "rs"));
    assert_eq!((text(&b[4]), b[4].nest.items), ("second".into(), 1));
    assert_eq!((b[5].nest.items, b[5].nest.quotes), (1, 1));
    assert_eq!((text(&b[7]), b[7].nest.items), ("nested".into(), 1));
}

#[test]
fn alerts_have_their_kind_and_their_title() {
    let b = parse("> [!NOTE]\n> Be *careful*.\n\n> [!caution]\n> - one\n\n> [!NOPE]\n> plain");
    assert_eq!(b[0].kind, Kind::Alert { kind: Alert::Note });
    assert_eq!((text(&b[1]), b[1].nest.alert), ("Be careful.".into(), Some(Alert::Note)));
    assert!(spans(&b[1])[1].italic);
    assert_eq!(b[2].kind, Kind::Alert { kind: Alert::Caution });
    assert_eq!(b[3].nest.alert, Some(Alert::Caution));
    // What is no alert is a quote.
    assert_eq!((text(&b[4]), b[4].nest.alert), ("[!NOPE] plain".into(), None));
}

#[test]
fn lists_count_from_their_first_number() {
    let numbers = |source: &str| -> Vec<Option<u64>> {
        parse(source)
            .iter()
            .filter_map(|block| match block.kind {
                Kind::Item { number, .. } => Some(number),
                _ => None,
            })
            .collect()
    };
    assert_eq!(numbers("1. a\n1. b\n1. c"), [Some(1), Some(2), Some(3)]);
    assert_eq!(numbers("3) a\n7) b"), [Some(3), Some(4)]);
    assert_eq!(numbers("- [ ] a\n* b\n"), [None, None]);
    // An item that starts with no words is still one.
    assert!(matches!(&parse("- ```\n  x\n  ```")[0].kind, Kind::Item { spans, .. } if spans.is_empty()));
}

#[test]
fn emphasis_needs_both_ends_and_code_spans_any_backticks() {
    let s = parse("2 ** 3 ** 4 a__b__c **bold** *it* ~one~ ~~two~~ ``a ` b`` **open");
    let styled: Vec<_> =
        spans(&s[0]).iter().map(|s| (s.text.as_str(), s.bold, s.italic, s.strike, s.code)).collect();
    assert_eq!(styled[0], ("2 ** 3 ** 4 a__b__c ", false, false, false, false));
    assert!(
        styled.contains(&("bold", true, false, false, false))
            && styled.contains(&("it", false, true, false, false))
    );
    assert!(
        styled.contains(&("one", false, false, true, false))
            && styled.contains(&("two", false, false, true, false))
    );
    assert!(styled.contains(&("a ` b", false, false, false, true)));
    assert!(styled.last().is_some_and(|last| last.0.ends_with("**open") && !last.1));
}

#[test]
fn links_are_inline_by_reference_and_bare() {
    let b = parse(
        "[a][1] [b] [c](</x y> \"t\") [d](http://e.com/(f)g)\n\n[1]: http://one.com\n[b]: http://two.com",
    );
    let at = |said| link(&b[0], said);
    assert_eq!(
        [at("a"), at("b"), at("c"), at("d")],
        [Some("http://one.com"), Some("http://two.com"), Some("/x y"), Some("http://e.com/(f)g")]
    );
    let b = parse("www.x.com, me@x.org and https://a.b/c. <mailto:q@w.e> <x@y.z> [no www.y.com](u)");
    assert_eq!(link(&b[0], "www.x.com"), Some("https://www.x.com"));
    assert_eq!(link(&b[0], "me@x.org"), Some("mailto:me@x.org"));
    assert_eq!(link(&b[0], "https://a.b/c"), Some("https://a.b/c"));
    assert_eq!(link(&b[0], "mailto:q@w.e"), Some("mailto:q@w.e"));
    assert_eq!(link(&b[0], "x@y.z"), Some("mailto:x@y.z"));
    // A link's words hold no other.
    assert_eq!(link(&b[0], "no www.y.com"), Some("u"));
}

#[test]
fn entities_escapes_and_emoji_are_their_characters() {
    let b = parse("&copy; &#169; &#x41; &nope; \\* \\a :tada: :+1: :nope: `:tada:`");
    assert_eq!(text(&b[0]), "© © A &nope; * \\a 🎉 👍 :nope: :tada:");
    assert_eq!((emoji_named("heart"), emoji_named("smile")), (Some("❤️"), Some("😄")));
}

#[test]
fn footnotes_are_numbered_by_first_reference_and_shown_at_the_end() {
    let b = parse("A[^z] b[^a] c[^z].\n\n[^a]: Second.\n[^z]: First *note*.\n[^unused]: x\n\nEnd.");
    let refs: Vec<_> =
        spans(&b[0]).iter().filter_map(|s| s.link.as_deref().map(|l| (s.text.as_str(), l))).collect();
    assert_eq!(refs, [("[1]", "#footnote-1"), ("[2]", "#footnote-2"), ("[1]", "#footnote-1")]);
    let tail: Vec<_> = b[2..].iter().map(|block| (block.kind.clone(), block.nest)).collect();
    assert_eq!(tail[0].0, Kind::Rule);
    assert!(
        matches!(&tail[1].0, Kind::Item { number: Some(1), spans, .. } if plain_spans(spans) == "First note.")
    );
    assert!(
        matches!(&tail[2].0, Kind::Item { number: Some(2), spans, .. } if plain_spans(spans) == "Second.")
    );
    assert_eq!(b.len(), 5);
    // The lines never go back: a line finds its block.
    assert!(b.windows(2).all(|two| two[0].line <= two[1].line));
}

#[test]
fn math_is_in_dollars_backticks_and_fences() {
    let b = parse("$x^2$ and $`\\sqrt{2}`$ and $5 or $10\n\n$$\n\\frac{1}{2}\n$$\n\n```math\ny\n```");
    let math: Vec<_> = spans(&b[0]).iter().filter(|s| s.math).map(|s| s.text.as_str()).collect();
    assert_eq!(math, ["x^2", "\\sqrt{2}"]);
    assert!(text(&b[0]).ends_with("and $5 or $10"));
    assert_eq!(b[1].kind, Kind::Math { text: "\\frac{1}{2}".into() });
    assert_eq!(b[2].kind, Kind::Math { text: "y".into() });
}

#[test]
fn html_shows_as_a_readme_means_it() {
    let source = "<p align=\"center\">\n  <img src=\"logo.png\" alt=\"Logo\" width=100>\n</p>\n\n<h1 align=\"center\">Name</h1>\n\n<details>\n<summary>More</summary>\n\nHidden *md*\n\n</details>\n\n<script>bad()</script>\n<hr>";
    let b = parse(source);
    let logo = &spans(&b[0])[0];
    assert!(matches!(b[0].kind, Kind::Paragraph { center: true, .. }));
    assert_eq!((logo.image.as_deref(), logo.text.as_str()), (Some("logo.png"), "Logo"));
    assert!(matches!(&b[1].kind, Kind::Heading { level: 1, center: true, .. }));
    assert!(spans(&b[2])[0].bold && text(&b[2]) == "More");
    assert_eq!(text(&b[3]), "Hidden md");
    assert_eq!(b[4].kind, Kind::Rule);
    assert_eq!(b.len(), 5);
    let b =
        parse("Press <kbd>Ctrl</kbd>+<b>B</b>,<br> then <a href=\"x\">go</a> <span>on</span> <!-- no -->");
    let styled: Vec<_> =
        spans(&b[0]).iter().map(|s| (s.text.as_str(), s.bold, s.code, s.link.as_deref())).collect();
    assert_eq!(styled[1], ("Ctrl", false, true, None));
    assert_eq!(styled[3], ("B", true, false, None));
    assert_eq!(styled[4].0, ",\nthen ");
    assert_eq!(styled[5], ("go", false, false, Some("x")));
    assert_eq!(text(&b[0]).trim_end(), "Press Ctrl+B,\nthen go on");
}

#[test]
fn tables_need_no_outer_pipes_and_cells_keep_their_styles() {
    let b = parse("| a | b |\n|---|--:|\n| `x\\|y` | **z** |\n\nc | d\n-- | --\n1 | 2");
    let Kind::Table { rows, .. } = &b[0].kind else { panic!("no table") };
    assert_eq!((rows[1][0][0].text.as_str(), rows[1][0][0].code, rows[1][1][0].bold), ("x|y", true, true));
    assert!(matches!(&b[1].kind, Kind::Table { rows, .. } if rows.len() == 2 && rows[1].len() == 2));
}

#[test]
fn the_front_matter_is_its_own() {
    let b = parse("---\ntitle: x\n---\n# After");
    assert_eq!(b[0].kind, Kind::Front { text: "title: x".into() });
    assert_eq!((b[1].line, text(&b[1])), (3, "After".into()));
}

#[test]
fn a_block_knows_the_quotes_that_start_at_it() {
    // One quote of two paragraphs, then another quote, then a quote in a quote.
    let opens = |source: &str| -> Vec<u8> { parse(source).iter().map(|block| block.nest.opens).collect() };
    assert_eq!(opens("> a\n>\n> b\n\n> c\n\n> > d\n> > e\n>\n> f"), [1, 0, 1, 2, 0]);
    assert_eq!(opens("- > a\n\n  > b"), [0, 1, 1]);
    // A quote in an item is in from the item; a list in a quote, behind the bar.
    let outer =
        |source: &str| -> Vec<u8> { parse(source).iter().map(|block| block.nest.outer_items).collect() };
    assert_eq!(outer("- a\n\n  > q"), [0, 1]);
    assert_eq!(outer("> - a\n>   - b"), [0, 0]);
}

#[test]
fn a_text_in_pieces_is_read_whole_and_html_ends_with_its_block() {
    let b = parse(":white_check_mark: https://a.b/repo_name/file_name.md?x=1&y=2 first_last@x.org");
    assert!(text(&b[0]).starts_with('✅'));
    assert_eq!(
        link(&b[0], "https://a.b/repo_name/file_name.md?x=1&y=2"),
        Some("https://a.b/repo_name/file_name.md?x=1&y=2")
    );
    assert_eq!(link(&b[0], "first_last@x.org"), Some("mailto:first_last@x.org"));
    // What a tag left open styled ends with its paragraph.
    for source in ["a <b>x\n\nb", "<a href=u>x\n\nb", "<code>x\n\nb", "<i>x\n\nb"] {
        assert_eq!(spans(&parse(source)[1]), [Span { text: "b".into(), ..Span::default() }], "{source:?}");
    }
    // `<a>` without `href` is in the link around it.
    let b = parse("<a href=u>one <a>two</a> three</a>");
    assert!(spans(&b[0]).iter().all(|span| span.link.as_deref() == Some("u")));
}

#[test]
fn what_html_centres_is_centred_across_the_markdown_it_holds() {
    let b = parse("<div align=\"center\">\n\n# Title\n\ntext\n\n</div>\n\nafter");
    assert!(matches!(b[0].kind, Kind::Heading { center: true, .. }));
    assert!(matches!(b[1].kind, Kind::Paragraph { center: true, .. }));
    assert!(matches!(b[2].kind, Kind::Paragraph { center: false, .. }));
    // Its images are the size it asks.
    let b = parse("<p align=\"center\"><img src=\"a.png\" width=\"120\" height=\"40px\"></p>");
    assert_eq!((spans(&b[0])[0].width, spans(&b[0])[0].height), (Some(120), Some(40)));
}
