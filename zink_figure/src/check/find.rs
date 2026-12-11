//! [`Figure::check`]: layout, text and marks searched for issues.

use std::cell::RefCell;

use zink_text::Key;

use crate::axis;
use crate::check::{Direction, Element, Issue};
use crate::figure::{Figure, Resolved};
use crate::layout::{INSET, PAD};
use crate::legend::Block;
use crate::mark::Ctx;

impl Figure<'_> {
    /// The issues found when the figure is resolved for `size` and vector
    /// output, with a fresh cache over the bundled fonts and nothing drawn.
    /// They come in this order:
    ///
    /// - layout's, in panel order: grid axes with no room left for plot
    ///   areas, axes left with fewer than two of their tick labels, legends
    ///   drawn over each other, and text longer than what it labels (axis
    ///   and panel titles, the figure title, legends);
    /// - text's, by label: labels with glyphs the fonts lack or markup
    ///   typst rejects;
    /// - the marks', in panel and mark order, as each mark reports them
    ///   ([`Mark::issues`](crate::mark::Mark::issues)): marks that draw
    ///   nothing ([`Issue::Mark`](crate::check::Issue::Mark)), collected
    ///   data over 100,000 points, palette keys outside their palette, and
    ///   band and point keys outside their domain. The keys outside one
    ///   handle's domain are counted in one issue, where its first mark
    ///   reported them;
    /// - panels outside the grid, handles of other figures, and windowed
    ///   categorical handles;
    /// - last, what the helper that built the figure found (a series name
    ///   given twice).
    ///
    /// ```
    /// use zink_figure::check::Issue;
    /// use zink_list::kurbo::Size;
    /// use zink_figure::Figure;
    ///
    /// let mut fig = Figure::new();
    /// fig.title("漢字").panel(0, 0);
    /// let issues = fig.check(Size::new(640.0, 480.0));
    /// assert!(matches!(issues[..], [Issue::MissingGlyphs { count: 2, .. }]));
    /// ```
    #[must_use]
    pub fn check(
        &self,
        size: kurbo::Size,
    ) -> Vec<Issue> {
        let mut cache = crate::cache::Cache::default();
        let held = crate::Held::default();
        let resolved = self.resolve(size, &mut cache, &held, crate::Target::Vector);
        let mut issues = room(&resolved);
        issues.extend(few(&resolved));
        issues.extend(overlaps(&resolved));
        issues.extend(overflow(self, &resolved, cache.text()));
        issues.extend(labels(cache.text()));
        let (text, frame) = cache.start();
        let frame = RefCell::new(frame);
        let mut marks = Vec::new();
        for (i, (panel, area)) in self
            .panels()
            .iter()
            .zip(resolved.get_plot_areas())
            .enumerate()
        {
            let taken = RefCell::new(Vec::new());
            let ctx = Ctx::new(&resolved, self.get_theme(), *area, text, &frame, &taken);
            for (j, mark) in panel
                .marks()
                .iter()
                .enumerate()
            {
                mark.issues(&ctx.at(i, j), &mut marks);
            }
        }
        cache.end(frame.into_inner());
        issues.extend(per_handle(marks));
        issues.extend(
            self.outside()
                .iter()
                .map(|cell| Issue::OutsideGrid {
                    row: cell.rows().start,
                    col: cell.cols().start,
                }),
        );
        issues.extend(foreign(self, &resolved));
        issues.extend(
            self.categorical()
                .iter()
                .map(|&handle| Issue::CategoricalWindow { handle }),
        );
        issues.extend(
            self.noted()
                .iter()
                .cloned(),
        );
        issues
    }
}

/// `issues` with the counts of every handle's `OutsideDomain` issues
/// summed into its first one.
fn per_handle(issues: Vec<Issue>) -> Vec<Issue> {
    let mut merged: Vec<Issue> = Vec::with_capacity(issues.len());
    for issue in issues {
        if let Issue::OutsideDomain { handle, count } = issue {
            let earlier = merged
                .iter_mut()
                .find_map(|i| {
                    if let Issue::OutsideDomain { handle: h, count } = i
                        && *h == handle
                    {
                        Some(count)
                    } else {
                        None
                    }
                });
            if let Some(total) = earlier {
                *total += count;
                continue;
            }
        }
        merged.push(issue);
    }
    merged
}

/// Grid axes whose reaches and gaps leave no room for plot areas.
fn room(resolved: &Resolved) -> Vec<Issue> {
    let directions = [
        Direction::Horizontal,
        Direction::Vertical,
    ];
    directions
        .into_iter()
        .zip(resolved.room())
        .filter(|(_, [needed, available])| needed >= available)
        .map(|(axis, [needed, available])| Issue::NoRoom {
            axis,
            needed,
            available,
        })
        .collect()
}

/// The handles of other figures given to the figure. Per panel, in panel
/// order, these are the handles its axes, insets, zooms and brush were
/// given and those its marks reported; then come those of figure slots.
/// Each handle appears once per panel.
fn foreign(
    figure: &Figure<'_>,
    resolved: &Resolved,
) -> Vec<Issue> {
    let mut found: Vec<(Option<usize>, usize)> = Vec::new();
    let mut add = |at: (Option<usize>, usize)| {
        if !found.contains(&at) {
            found.push(at);
        }
    };
    for (panel, p) in figure
        .panels()
        .iter()
        .enumerate()
    {
        for &handle in p.foreign() {
            add((Some(panel), handle));
        }
        for &(_, handle) in resolved
            .foreign_marks()
            .iter()
            .filter(|(q, _)| *q == panel)
        {
            add((Some(panel), handle));
        }
    }
    for &handle in figure.foreign() {
        add((None, handle));
    }
    found
        .into_iter()
        .map(|(panel, handle)| Issue::ForeignHandle { panel, handle })
        .collect()
}

/// Labeled axes that placed two or more tick labels but kept fewer than
/// two after the collision passes, in panel and axis order.
fn few(resolved: &Resolved) -> Vec<Issue> {
    let mut issues = Vec::new();
    for (panel, laid) in resolved
        .panels()
        .iter()
        .enumerate()
    {
        for (axis, placed) in laid
            .axes
            .iter()
            .enumerate()
        {
            let placed_boxes = placed
                .boxes
                .iter()
                .flatten()
                .count();
            let kept = placed
                .boxes
                .iter()
                .zip(&placed.keep)
                .filter(|(b, k)| b.is_some() && **k)
                .count();
            if placed.plan.shown && placed_boxes >= 2 && kept < 2 {
                issues.push(Issue::FewLabels { panel, axis, kept });
            }
        }
    }
    issues
}

/// Legends whose boxes overlap (touching is not overlap). Each panel's
/// insets come first, then the legends in figure slots, each pair once in
/// the order they were added.
fn overlaps(resolved: &Resolved) -> Vec<Issue> {
    let insets = resolved
        .panels()
        .iter()
        .enumerate()
        .map(|(i, laid)| (Some(i), &laid.insets[..]));
    let slots = std::iter::once((None, resolved.legends()));
    let mut issues = Vec::new();
    for (panel, legends) in insets.chain(slots) {
        let boxes: Vec<kurbo::Rect> = legends
            .iter()
            .map(|(block, at)| {
                block
                    .size()
                    .to_rect()
                    + at.to_vec2()
            })
            .collect();
        for (i, a) in boxes
            .iter()
            .enumerate()
        {
            for (j, b) in boxes
                .iter()
                .enumerate()
                .skip(i + 1)
            {
                if a.intersect(*b)
                    .area()
                    > 0.0
                {
                    issues.push(Issue::LegendsOverlap {
                        panel,
                        legends: [i, j],
                    });
                }
            }
        }
    }
    issues
}

/// Text larger than its room: the figure title, then per panel its title,
/// its labeled axes' titles and its inset legends, then the legends in
/// figure slots.
fn overflow(
    figure: &Figure<'_>,
    resolved: &Resolved,
    text: &zink_text::Cache,
) -> Vec<Issue> {
    let em = figure
        .get_theme()
        .em();
    let canvas = resolved.size();
    let inside = kurbo::Size::new(
        canvas.width - 2.0 * PAD * em,
        canvas.height - 2.0 * PAD * em,
    );
    let mut issues = Vec::new();
    let mut over = |what, panel, needed: f64, available: f64| {
        if needed > available {
            issues.push(Issue::Overflow {
                what,
                panel,
                needed,
                available,
            });
        }
    };
    if let Some(width) = width(text, resolved.title()) {
        over(Element::FigureTitle, None, width, inside.width);
    }
    for (i, (laid, area)) in resolved
        .panels()
        .iter()
        .zip(resolved.get_plot_areas())
        .enumerate()
    {
        if let Some(width) = width(text, laid.title.as_ref()) {
            over(Element::PanelTitle, Some(i), width, area.width());
        }
        if let Some(width) = width(
            text,
            laid.side
                .as_ref()
                .map(|(key, _)| key),
        ) {
            over(Element::PanelTitle, Some(i), width, area.height());
        }
        for placed in laid
            .axes
            .iter()
            .filter(|a| a.plan.shown)
        {
            if let Some(width) = width(
                text,
                placed
                    .labels
                    .title(),
            ) {
                let length = match placed.span {
                    Some([a, b]) => b - a,
                    None if axis::across(
                        placed
                            .labels
                            .orient(),
                    ) =>
                    {
                        area.width()
                    }
                    None => area.height(),
                };
                over(Element::AxisTitle, Some(i), width, length);
            }
        }
        let room = kurbo::Size::new(
            area.width() - 2.0 * INSET * em,
            area.height() - 2.0 * INSET * em,
        );
        for (block, _) in &laid.insets {
            legend(&mut over, block, Some(i), room);
        }
    }
    for (block, _) in resolved.legends() {
        legend(&mut over, block, None, inside);
    }
    issues
}

/// A legend `block` overflowing `room`: by its width, else by its height.
fn legend(
    over: &mut impl FnMut(Element, Option<usize>, f64, f64),
    block: &Block,
    panel: Option<usize>,
    room: kurbo::Size,
) {
    let size = block.size();
    if size.width > room.width {
        over(Element::Legend, panel, size.width, room.width);
    } else {
        over(Element::Legend, panel, size.height, room.height);
    }
}

/// The advance width of `key`'s label, when there is one and typst shaped
/// it.
fn width(
    text: &zink_text::Cache,
    key: Option<&Key>,
) -> Option<f64> {
    Some(
        text.get(key?)?
            .ok()?
            .get_width(),
    )
}

/// Labels of `cache` (a fresh one, holding the figure's labels alone) with
/// glyphs the fonts lack or markup typst rejects, by label.
fn labels(cache: &zink_text::Cache) -> Vec<Issue> {
    let mut found: Vec<(String, Issue)> = cache
        .entries()
        .filter_map(|(key, shaped)| {
            let markup = key.markup();
            let issue = match shaped {
                Ok(shaped) if shaped.get_missing() > 0 => Issue::MissingGlyphs {
                    text: plain(markup),
                    count: shaped.get_missing(),
                },
                Ok(_) | Err(zink_text::Error::Font { .. }) => return None,
                Err(zink_text::Error::Markup { message, .. }) => Issue::Markup {
                    text: markup.to_string(),
                    message: message.clone(),
                },
                Err(error @ zink_text::Error::Pages { .. }) => Issue::Markup {
                    text: markup.to_string(),
                    message: error.to_string(),
                },
            };
            Some((markup.to_string(), issue))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
        .into_iter()
        .map(|(_, issue)| issue)
        .collect()
}

/// A label's text: one literal span's characters, any other markup as it
/// is.
fn plain(markup: &str) -> String {
    let Some(inner) = markup
        .strip_prefix("#\"")
        .and_then(|m| m.strip_suffix('"'))
    else {
        return markup.to_string();
    };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(c) => out.push(c),
                None => return markup.to_string(),
            },
            // A quote inside: more than one literal.
            '"' => return markup.to_string(),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_labels_read_as_their_text_and_markup_as_it_is() {
        assert_eq!(plain(r#"#"漢字""#), "漢字");
        assert_eq!(plain(r#"#"a \"b\" \\ c\n""#), "a \"b\" \\ c\n");
        let spans = r##"#"Wheel: "#text(fill: rgb("#c44e52"), "RL")"##;
        assert_eq!(plain(spans), spans);
        assert_eq!(plain("$x^2$"), "$x^2$");
    }
}
