//! The HTML of READMEs and the rest of what GitHub's renderer was found to do otherwise
//! (specs/13, "Markdown"): each case was compared with what github.com makes of it.

use quadra_md::{Block, Kind, parse, plain_spans};

fn cells(block: &Block) -> (Vec<Vec<String>>, bool) {
    match &block.kind {
        Kind::Table { rows, head, .. } => {
            (rows.iter().map(|row| row.iter().map(|cell| plain_spans(cell)).collect()).collect(), *head)
        }
        other => panic!("{other:?} is no table"),
    }
}

#[test]
fn a_table_of_html_is_a_table() {
    let b = parse("<table>\n<tr><th>A</th><th>B</th></tr>\n<tr><td>1</td><td><b>2</b></td></tr>\n</table>");
    assert_eq!(cells(&b[0]), (vec![vec!["A".into(), "B".into()], vec!["1".into(), "2".into()]], true));
    // Without `<th>` it has no head; an image and a break in a cell are in it.
    let b = parse(
        "<table><tr><td align=\"center\"><img src=\"a.png\" width=\"50\"><br>name</td><td>x</td></tr></table>",
    );
    let Kind::Table { rows, head: false, align } = &b[0].kind else { panic!("{:?}", b[0].kind) };
    assert!(rows[0][0][0].image.as_deref() == Some("a.png") && rows[0][0][0].width == Some(50));
    assert_eq!((plain_spans(&rows[0][0]).trim(), align[0]), ("name", quadra_md::Align::Center));
}

#[test]
fn markdown_in_a_cell_of_html_is_in_the_cell() {
    let source = "<table>\n<tr>\n<td>\n\n**Bold** words\n\n- one\n\n</td>\n<td>\n\n```\ncode\n```\n\n</td>\n</tr>\n</table>\n\nAfter.";
    let b = parse(source);
    assert_eq!(b.len(), 2, "{b:?}");
    let (rows, _) = cells(&b[0]);
    assert_eq!(rows, [vec!["Bold words\n• one".to_string(), "code".into()]]);
    assert_eq!(plain_spans(b[1].spans().unwrap()), "After.");
    // One the document leaves open ends with it.
    assert_eq!(cells(&parse("<table><tr><td>a")[0]).0, [vec!["a".to_string()]]);
}

#[test]
fn a_task_of_no_words_is_its_box_as_written() {
    let b = parse("- [ ]\n- [x] \n- [ ]not\n- [ ] real");
    let items: Vec<_> = b
        .iter()
        .map(|block| match &block.kind {
            Kind::Item { task, spans, .. } => (*task, plain_spans(spans)),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        items,
        [(None, "[ ]".into()), (None, "[x]".into()), (None, "[ ]not".into()), (Some(false), "real".into())]
    );
}

#[test]
fn sup_sub_and_mark() {
    let b = parse(
        "a<sup>2</sup> H<sub>2</sub>O x<sup>n+1</sup> <mark>seen</mark> <sup>word</sup> <ins>new</ins>",
    );
    let spans = b[0].spans().unwrap();
    assert_eq!(plain_spans(spans), "a² H₂O xⁿ⁺¹ seen word new");
    assert!(spans.iter().any(|span| span.mark && span.text == "seen"));
    assert!(spans.iter().any(|span| span.underline && span.text == "new"));
}

#[test]
fn a_loose_list_is_spaced_as_paragraphs() {
    let loose = |source: &str| -> Vec<bool> {
        parse(source)
            .iter()
            .filter_map(|block| match block.kind {
                Kind::Item { loose, .. } => Some(loose),
                _ => None,
            })
            .collect()
    };
    assert_eq!(loose("- a\n- b\n\n- c"), [true, true, true]);
    assert_eq!(loose("- a\n- b\n- c"), [false, false, false]);
}

#[test]
fn a_picture_in_a_link_leads_there() {
    let b = parse("[![badge](b.svg)](https://x.com) [![b2](c.svg)](https://y.com)");
    let links: Vec<_> = b[0]
        .spans()
        .unwrap()
        .iter()
        .filter(|span| span.image.is_some())
        .map(|span| span.link.as_deref())
        .collect();
    assert_eq!(links, [Some("https://x.com"), Some("https://y.com")]);
}

#[test]
fn lists_of_html_are_lists() {
    let items = |source: &str| -> Vec<(Option<u64>, u8, String)> {
        parse(source)
            .iter()
            .filter_map(|block| match &block.kind {
                Kind::Item { number, spans, .. } => Some((*number, block.nest.items, plain_spans(spans))),
                _ => None,
            })
            .collect()
    };
    assert_eq!(items("<ul><li>a</li><li>b</li></ul>"), [(None, 0, "a".into()), (None, 0, "b".into())]);
    assert_eq!(
        items("<ol start=\"3\"><li>a<ul><li>in</li></ul></li><li>b</li></ol>"),
        [(Some(3), 0, "a".into()), (None, 1, "in".into()), (Some(4), 0, "b".into())]
    );
    // In a cell of a table, an item is a line with its mark.
    let b = parse("<table><tr><td><ul><li>a</li><li>b</li></ul></td></tr></table>");
    let Kind::Table { rows, .. } = &b[0].kind else { panic!("{:?}", b[0].kind) };
    assert_eq!(plain_spans(&rows[0][0]), "• a\n• b");
}
