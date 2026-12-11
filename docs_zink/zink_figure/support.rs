//! What figure tests share: [`figures_equal`].

use zink_figure::{Figure, Held, Target};
use zink_list::kurbo::Size;

use crate::figure::cache;
#[cfg(feature = "png")]
use crate::raster::vello::{diff, whole};

/// Checks that `a` and `b` draw the same at `size` for vector output, and
/// returns the first difference otherwise. Their list dumps must be equal,
/// glyph ids included. With the `png` feature, their renders at 1× and 2×
/// (single-threaded at the baseline SIMD level) must also differ by at most
/// 1/255 in every channel.
pub fn figures_equal(
    a: &Figure<'_>,
    b: &Figure<'_>,
    size: Size,
) -> Result<(), String> {
    let draw =
        |fig: &Figure<'_>| fig.draw_with(&mut cache(), size, Target::Vector, &Held::default());
    let (a, b) = (draw(a), draw(b));
    let options = zink_list::dump::Options::default().glyphs(true);
    let (dump_a, dump_b) = (zink_list::dump(&a, options), zink_list::dump(&b, options));
    if let Some((x, y)) = dump_a
        .lines()
        .zip(dump_b.lines())
        .find(|(x, y)| x != y)
    {
        return Err(format!("dumps differ:\n{x}\n{y}"));
    }
    if dump_a
        .lines()
        .count()
        != dump_b
            .lines()
            .count()
    {
        return Err("dumps differ in length".to_string());
    }
    #[cfg(feature = "png")]
    for scale in [1.0, 2.0] {
        let d = diff(&whole(&a, scale), &whole(&b, scale));
        if d.max() > 1 {
            return Err(format!(
                "renders at {scale}× differ by {}/255 at {:?}",
                d.max(),
                d.worst_tile()
            ));
        }
    }
    Ok(())
}
