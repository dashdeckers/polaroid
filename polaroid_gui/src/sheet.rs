//! The sheet of a note: its Typst set as a picture, and the sheets that were set so far.

use std::collections::HashMap;

use polaroid_iced::theme::{LIGHT, Scheme, spacing};
use zink_text::{Error, Fonts};

use crate::Picture;

/// The room around the text on a sheet.
pub const PAD: f32 = 2.0 * spacing::M;

/// What the Typst of a note starts with after its colours and its width: calm defaults, which
/// its own rules override. A long word is a box, which goes to the next line whole, and may be
/// broken after each character in it, as Typst would let it run over the edge.
const CALM: &str = r#"#set text(
  size: 13pt, fill: ink, top-edge: "cap-height", bottom-edge: "baseline",
)
#set par(leading: 0.65em, spacing: 1.1em)
#show heading: set block(above: 1.3em, below: 0.75em)
#show heading.where(level: 1): set text(size: 1.35em)
#show heading.where(level: 1): set block(above: 0.8em)
#show heading.where(level: 2): set text(size: 1.15em)
#show heading.where(level: 3): set text(size: 1em, fill: grey)
#show raw: set text(size: 0.9em)
#show raw.where(block: false): box.with(
  stroke: 0.5pt + rule, inset: (x: 2.5pt), outset: (y: 4pt), radius: 2pt,
)
#show regex("[^\s/]{10,}"): it => box(it.text.clusters().join(sym.zws)) + sym.zws
#show link: set text(fill: accent)
#set list(marker: text(fill: grey)[•], indent: 0.2em)
#set enum(indent: 0.2em)
#set table(stroke: 0.5pt + rule, inset: (x: 6pt, y: 4pt))
"#;

/// The sheets that were set so far, each by the Typst it was set of, which says its text, its
/// width and its colours: none of one that is on its way.
pub type Sheets = HashMap<String, Option<Result<Picture, String>>>;

/// Returns the Typst that the sheet of a note is set of: `typst` on a page `width` points
/// wide, in the colours of `scheme`.
pub fn markup(
    typst: &str,
    width: f32,
    scheme: &Scheme,
) -> String {
    let tones = [
        ("ink", scheme.on_surface),
        ("grey", scheme.on_surface_variant),
        ("rule", scheme.outline_variant),
        ("accent", scheme.primary.color),
    ];
    let tones: String = tones
        .iter()
        .map(|(name, tone)| {
            let [r, g, b, _] = tone.into_rgba8();
            format!("#let {name} = rgb({r}, {g}, {b})\n")
        })
        .collect();
    // room above and below for the accents, descenders and code boxes that line edges leave out
    format!("{tones}#set page(width: {width}pt, margin: (y: 5pt))\n{CALM}{typst}")
}

/// Sets `markup` as one page and returns its picture, or why Typst refuses it. It is slow, so
/// the program calls it off the window's thread.
pub fn set(markup: &str) -> Result<Picture, String> {
    let list = zink_text::draw(markup, &Fonts::bundled()).map_err(|e| match e {
        // what it holds as the markup is the colours and the defaults too, line for line
        Error::Markup { message, at, .. } => {
            let own = self::markup("", 1.0, &LIGHT);
            let own = own.lines().count();
            match at {
                Some((line, column)) if line > own => {
                    format!("line {}, column {column}: {message}", line - own)
                }
                _ => message,
            }
        }
        Error::Pages { pages, .. } => format!("it lays out as {pages} pages, not one"),
        e => e.to_string(),
    })?;
    let drawn = zink_svg::write(&list, &zink_svg::Options::default()).map_err(|e| e.to_string())?;
    Picture::of(drawn.as_bytes())
}
