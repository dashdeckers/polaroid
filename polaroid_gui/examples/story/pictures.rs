//! The pictures of a script: the window as it is drawn, with the cursor, a held button and each
//! field that has the focus marked.

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use iced::{Point, Rectangle, Size, Vector};

use super::gui::window::Window;

/// The pictures of a script: the folder they are written into, and how many there are.
pub struct Pictures {
    folder: PathBuf,
    taken: usize,
}

impl Pictures {
    /// Returns no pictures yet, to be written into `folder`.
    pub fn new(folder: &Path) -> Pictures {
        Pictures {
            folder: folder.to_path_buf(),
            taken: 0,
        }
    }

    /// Pictures `window`, or the part `bounds` of it, as the next step `title`, drawn `scale`
    /// pixels to a point, with the cursor, a held button and each field that has the focus
    /// marked. Returns the name of the picture.
    pub fn snap(
        &mut self,
        window: &mut Window,
        title: &str,
        bounds: Option<Rectangle>,
        scale: f32,
    ) -> String {
        self.taken += 1;
        let (mut rgba, size) = window.shot(scale);
        let focused = window
            .look()
            .into_iter()
            .filter(|seen| seen.is_focused && seen.is_shown);
        for field in focused {
            ring(
                &mut rgba,
                size.width as usize,
                scale,
                field
                    .bounds
                    .expand(4.0),
                [230, 30, 30, 255],
            );
        }
        // a held button is a square about the cursor
        if window.is_pressed() {
            let held = Rectangle::new(
                window.cursor() - Vector::new(9.0, 9.0),
                Size::new(18.0, 18.0),
            );
            ring(
                &mut rgba,
                size.width as usize,
                scale,
                held,
                [40, 110, 240, 255],
            );
        }
        pointer(&mut rgba, size.width as usize, scale, window.cursor());
        let bounds = bounds.unwrap_or(Rectangle::with_size(window.size()));
        let (left, top) = (
            ((bounds.x * scale).max(0.0) as usize).min(size.width as usize),
            ((bounds.y * scale).max(0.0) as usize).min(size.height as usize),
        );
        let wide = ((bounds.width * scale) as usize).min(size.width as usize - left);
        let tall = ((bounds.height * scale) as usize).min(size.height as usize - top);
        let mut part = Vec::with_capacity(4 * wide * tall);
        for row in top..top + tall {
            let from = 4 * (row * size.width as usize + left);
            part.extend_from_slice(&rgba[from..from + 4 * wide]);
        }
        let name = format!("{:02}-{}.png", self.taken, slug(title));
        write(
            &self
                .folder
                .join(&name),
            &part,
            Size::new(wide as u32, tall as u32),
        );
        name
    }
}

fn write(
    path: &Path,
    rgba: &[u8],
    size: Size<u32>,
) {
    let file = File::create(path).expect("the picture is made");
    let mut encoder = png::Encoder::new(BufWriter::new(file), size.width, size.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(rgba))
        .expect("the picture is written");
}

/// Returns `title` as a part of a file's name.
fn slug(title: &str) -> String {
    title
        .chars()
        .map(|c| match c.is_ascii_alphanumeric() {
            true => c.to_ascii_lowercase(),
            false => '-',
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Paints the pixel at `x`, `y` of a picture `width` wide.
fn paint(
    rgba: &mut [u8],
    width: usize,
    (x, y): (i64, i64),
    colour: [u8; 4],
) {
    let height = rgba.len() / 4 / width;
    if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
        let at = 4 * (y as usize * width + x as usize);
        rgba[at..at + 4].copy_from_slice(&colour);
    }
}

/// Draws a ring around `bounds`, given in points of the window.
fn ring(
    rgba: &mut [u8],
    width: usize,
    scale: f32,
    bounds: Rectangle,
    colour: [u8; 4],
) {
    let scaled = |point: f32| (point * scale) as i64;
    let (left, top) = (scaled(bounds.x), scaled(bounds.y));
    let (right, bottom) = (
        scaled(bounds.x + bounds.width),
        scaled(bounds.y + bounds.height),
    );
    for thick in 0..3 {
        for x in left..=right {
            paint(rgba, width, (x, top + thick), colour);
            paint(rgba, width, (x, bottom - thick), colour);
        }
        for y in top..=bottom {
            paint(rgba, width, (left + thick, y), colour);
            paint(rgba, width, (right - thick, y), colour);
        }
    }
}

/// Draws the cursor at `at`: an arrow, black in a white edge.
fn pointer(
    rgba: &mut [u8],
    width: usize,
    scale: f32,
    at: Point,
) {
    let (left, top) = ((at.x * scale) as i64, (at.y * scale) as i64);
    for row in 0..28i64 {
        let wide = match row {
            0..=19 => row * 7 / 10 + 1,
            _ => 5,
        };
        let from = match row {
            0..=19 => 0,
            _ => (row - 20) / 2 + 5,
        };
        for column in from - 1..=from + wide {
            let is_edge = column < from || column >= from + wide - 1 || row == 0 || row == 19;
            let colour = match is_edge {
                true => [255, 255, 255, 255],
                false => [0, 0, 0, 255],
            };
            paint(rgba, width, (left + column, top + row), colour);
        }
    }
}
