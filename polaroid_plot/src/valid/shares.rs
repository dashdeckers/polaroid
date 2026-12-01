//! The sharing of a scale where a facet splits a column or a row of `panels`.

use polaroid_core::Refusal;

use crate::spec::{Panel, Placed, Plot, Share, shared_by};

/// Refuses sharing in a panel without facets, and a scale joining another panel to split facets.
pub(super) fn valid_shares(
    plot: &Plot,
    grid: &[Placed],
) -> Result<(), Refusal> {
    let splits = |panel: &Panel| {
        [
            &panel.facet,
            &panel.facet_rows,
        ]
        .map(Option::is_some)
        .map(|split| {
            split
                || panel
                    .col_wrap
                    .is_some()
        })
    };
    let panels = !plot
        .panels
        .is_empty();
    for (at, (r, c), panel) in grid {
        let [split_x, split_y] = splits(panel);
        let fields = [
            ("sharex", plot.sharex, panel.sharex),
            ("sharey", plot.sharey, panel.sharey),
        ];
        for (name, _, own) in fields {
            if panels && !split_x && !split_y && own.is_some() {
                let why =
                    format!("`{name}` in a panel speaks of its facets, and this panel has none");
                return Err(Refusal::at(&format!("{at}/{name}"), why));
            }
        }
        for (other, (r2, c2), beside) in grid
            .iter()
            .filter(|(other, ..)| other != at)
        {
            let [beside_x, beside_y] = splits(beside);
            let across = [
                split_x && !beside_x && c == c2,
                split_y && !beside_y && r == r2,
            ];
            for ((name, share, own), across) in fields
                .into_iter()
                .zip(across)
            {
                let joined =
                    shared_by(share, false, (*r, *c)) == shared_by(share, false, (*r2, *c2));
                if joined && across {
                    let why = format!(
                        "this joins {other}, drawn across the facets of {at}: `\"row\"` in \
                         `sharex`, `\"col\"` in `sharey` or `false` keeps them apart"
                    );
                    return Err(Refusal::at(&format!("/{name}"), why));
                }
                if joined && !matches!(own, None | Some(Share::All(true))) {
                    let why = format!("facets of their own scale share it with no panel: {other}");
                    return Err(Refusal::at(&format!("{at}/{name}"), why));
                }
            }
        }
    }
    Ok(())
}
