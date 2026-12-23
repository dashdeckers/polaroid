//! The graph of the checkpoints: a lane for each line of them, as text in the face of one width.

use iced::widget::text::{LineHeight, Wrapping};
use iced::widget::{rich_text, span};
use iced::{Color, Element, Widget};
use polaroid_history::{Checkpoint, Id};
use polaroid_iced::theme::{Scheme, font};
use renderdag::Ancestor;
use renderdag::pipeline::GraphTextRenderer;

use super::entry::HEIGHT;
use crate::tags::PALETTE;

/// The lines of text of each checkpoint: its dot, what joins its lane there, what goes on below.
pub const LINES: usize = 3;
/// How high a line is, and how high one of the face is for its size: so its bars meet.
const LINE: f32 = HEIGHT / LINES as f32;
const FACE: f32 = 1.164;
/// The lanes that are drawn, which leave the list its room: any more are left out.
const LANES: usize = 10;

/// Returns the lines of the graph of `list`, the newest first, the dot of the one `here` ringed.
pub fn lines(
    list: &[Checkpoint],
    here: Option<Id>,
) -> String {
    let mut graph =
        GraphTextRenderer::default().configure(|options| options.min_row_height = LINES);
    // the line that was there first keeps the first lane, whichever is the newest
    let trunk = list
        .iter()
        .rev()
        .fold(None, |trunk, checkpoint| match checkpoint.parent == trunk {
            true => Some(checkpoint.id),
            false => trunk,
        });
    if let Some(end) = trunk {
        graph.reserve(end);
    }
    let rows = list
        .iter()
        .map(|checkpoint| {
            let dot = match here == Some(checkpoint.id) {
                true => "◉",
                false => "●",
            };
            let parent = checkpoint
                .parent
                .map(Ancestor::Parent);
            graph.next_text(checkpoint.id, Vec::from_iter(parent), dot, "")
        });
    rows.collect()
}

/// Returns the lane of the dot in the first `line` of a checkpoint: each is two glyphs wide.
pub fn lane(line: &str) -> usize {
    let dot = line
        .chars()
        .position(|glyph| "◉●".contains(glyph));
    dot.unwrap_or(0) / 2
}

/// Returns the hue of `lane`: the primary colour, and beside it those that tags have.
pub fn hue(
    lane: usize,
    scheme: &Scheme,
) -> Color {
    let beside = lane
        .checked_sub(1)
        .and_then(|lane| PALETTE.get(lane % PALETTE.len()));
    beside.map_or(scheme.primary.color, |hue| Color::from_packed_rgb8(*hue))
}

/// Returns the graph of these `lines`, its first lanes, each in its hue.
pub fn view<'a, Message: 'a>(
    lines: &str,
    scheme: &'static Scheme,
) -> Element<'a, Message> {
    let mut spans = Vec::new();
    for line in lines.lines() {
        // what joins a lane from beside has the hue of the lane that it leaves
        let left = line
            .chars()
            .position(|glyph| glyph == '╯');
        for (at, glyph) in line
            .chars()
            .enumerate()
            .take(2 * LANES)
        {
            let from = left
                .filter(|_| glyph == '─')
                .unwrap_or(at);
            let heavy = match glyph {
                '│' => '┃',
                '─' => '━',
                '├' => '┣',
                '╯' => '┛',
                glyph => glyph,
            };
            spans.push(span::<()>(heavy.to_string()).color(hue(from / 2, scheme)));
        }
        spans.push(span("\n"));
    }
    // the end of the last line would be a line more
    spans.pop();
    rich_text::<(), Message, _>(spans)
        .font(font::MONO)
        .size(LINE / FACE)
        .line_height(LineHeight::Relative(FACE))
        .wrapping(Wrapping::None)
        .boxed()
}
