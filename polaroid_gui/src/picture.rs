//! A picture in bytes as the window shows it: a PNG or an SVG, and how tall it is for its width.

use iced::widget::{image, svg};
use iced::{Element, Size, Widget};
use polaroid_iced::theme::opacity::FADED;

/// The signature that a PNG starts with.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// A picture to show, with how tall it is for its width: of pixels, or of shapes, which stay
/// sharp at any size.
#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Pixels(image::Handle, f32),
    Shapes(svg::Handle, f32),
}

impl Picture {
    /// Returns the picture that `bytes` are, read once: a PNG, or an SVG that says how large
    /// it is; or why they are neither.
    pub fn of(bytes: &[u8]) -> Result<Picture, String> {
        if bytes.starts_with(PNG) {
            let pixels = ::image::load_from_memory_with_format(bytes, ::image::ImageFormat::Png)
                .map_err(|e| format!("the PNG does not read: {e}"))?
                .into_rgba8();
            let (wide, tall) = pixels.dimensions();
            let handle = image::Handle::from_rgba(wide, tall, pixels.into_raw());
            return Ok(Picture::Pixels(handle, tall as f32 / wide as f32));
        }
        let (wide, tall) = size(bytes).ok_or("these bytes are no PNG, and no SVG with a size")?;
        let handle = svg::Handle::from_memory(bytes.to_vec());
        Ok(Picture::Shapes(handle, tall / wide))
    }

    /// Returns what its bytes are, as the extension of a file of them.
    pub fn kind(&self) -> &'static str {
        match self {
            Picture::Pixels(..) => "png",
            Picture::Shapes(..) => "svg",
        }
    }

    /// Returns how tall it is for its width.
    pub fn tall(&self) -> f32 {
        let (Picture::Pixels(_, tall) | Picture::Shapes(_, tall)) = self;
        *tall
    }

    /// Returns how large it is shown in `room`: as large as fits.
    pub fn size(
        &self,
        room: Size,
    ) -> Size {
        let wide = room
            .width
            .min(room.height / self.tall());
        Size::new(wide, wide * self.tall())
    }

    /// Returns it as large as fits into `room`, faded where it `is_old`.
    pub fn view<'a, Message: 'a>(
        &self,
        room: Size,
        is_old: bool,
    ) -> Element<'a, Message> {
        let size = self.size(room);
        let opacity = match is_old {
            true => FADED,
            false => 1.0,
        };
        match self {
            Picture::Pixels(handle, _) => image(handle)
                .width(size.width)
                .height(size.height)
                .opacity(opacity)
                .boxed(),
            Picture::Shapes(handle, _) => svg(handle.clone())
                .width(size.width)
                .height(size.height)
                .opacity(opacity)
                .boxed(),
        }
    }
}

/// Returns how wide and tall the SVG that `bytes` are says it is, in the first of its text.
fn size(bytes: &[u8]) -> Option<(f32, f32)> {
    let head = String::from_utf8_lossy(bytes.get(..bytes.len().min(512))?);
    let side = |name: &str| {
        // past the name, the equals sign and the quote
        let from = head.find(&format!(" {name}="))? + name.len() + 3;
        let value = head.get(from..)?;
        value
            .get(..value.find(['\'', '"'])?)?
            .parse()
            .ok()
    };
    head.contains("<svg")
        .then(|| side("width").zip(side("height")))?
}
