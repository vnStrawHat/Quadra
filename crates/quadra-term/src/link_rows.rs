//! An OSC 8 link over rows that do not wrap (specs/18, "Links"): a program that places each
//! row of a pane itself (a multiplexer) writes one link as a run of cells a row.

use std::ops::Range;

use oneterm_vt::{Hyperlink, HyperlinkId, SnapshotContent, SnapshotRow};

use crate::link::Cells;

/// Adds what a cell shows to `text`.
pub(crate) fn push_cell(text: &mut String, line: &SnapshotRow, col: usize) {
    match line.cells[col].content {
        SnapshotContent::Scalar(ch) => text.push(ch),
        SnapshotContent::Cluster { start, len } => text.extend(line.cluster(start, len)),
    }
}

/// The runs of cells of the link `id` in a row.
fn runs(line: &SnapshotRow, id: HyperlinkId) -> impl Iterator<Item = Range<usize>> {
    line.cells
        .chunk_by(|a, b| a.hyperlink == b.hyperlink)
        .scan(0, |at, run| {
            let start = std::mem::replace(at, *at + run.len());
            Some((run[0].hyperlink, start..start + run.len()))
        })
        .filter(move |it| it.0 == Some(id))
        .map(|it| it.1)
}

/// The run of the link in a row next to the one `by` is in: the nearest, as a pane beside this
/// one may show the same link.
fn beside(line: &SnapshotRow, id: HyperlinkId, by: &Range<usize>) -> Option<Range<usize>> {
    runs(line, id).min_by_key(|it| it.start.saturating_sub(by.end).max(by.start.saturating_sub(it.end)))
}

/// What the cells of a row show, without the space around it.
pub(crate) fn text_of(line: &SnapshotRow, run: &Range<usize>) -> String {
    let mut text = String::new();
    for col in run.clone().filter(|&c| !line.cells[c].width.is_spacer()) {
        push_cell(&mut text, line, col);
    }
    text.trim().to_string()
}

/// The link at a cell over the rows above and below it: its cells, and its text when the rows
/// read together are the target from its start. Only that text is told: rows read together that
/// are anything else could hide that the one pressed names another place. Rows of a link with
/// no id are one link only by that text, as links to one target share theirs.
pub(crate) fn over_rows(
    rows: &[SnapshotRow],
    (id, link): (HyperlinkId, &Hyperlink),
    (row, col): (usize, usize),
) -> Option<(Cells, Option<String>)> {
    let pressed = runs(&rows[row], id).find(|it| it.contains(&col))?;
    let mut all = vec![(row, pressed.clone())];
    let mut by = pressed.clone();
    for r in (0..row).rev() {
        let Some(run) = beside(&rows[r], id, &by) else { break };
        by = run.clone();
        all.insert(0, (r, run));
    }
    let at = all.len() - 1;
    by = pressed;
    for (r, line) in rows.iter().enumerate().skip(row + 1) {
        let Some(run) = beside(line, id, &by) else { break };
        by = run.clone();
        all.push((r, run));
    }
    let texts: Vec<String> = all.iter().map(|(r, run)| text_of(&rows[*r], run)).collect();
    // The longest start of the target that reads over the pressed row.
    let reads = |from: usize| {
        let (mut text, mut to) = (String::new(), from);
        while let Some(next) = texts.get(to)
            && link.uri[text.len()..].starts_with(next.as_str())
        {
            text.push_str(next);
            to += 1;
        }
        (to > at).then_some((from..to, text))
    };
    let read = (0..=at).filter_map(reads).max_by_key(|it| it.1.len());
    let (of, text) = match read {
        Some((of, text)) if link.implicit => (of, Some(text)),
        None if link.implicit => return None,
        read => (0..all.len(), read.map(|it| it.1)),
    };
    let cells = all[of].iter().map(|(r, run)| (rows[*r].id, run.start as u16..run.end as u16));
    Some((cells.collect(), text))
}
