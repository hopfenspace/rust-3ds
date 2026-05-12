use citro3d_sys::Tex3DS_SubTexture;

use crate::texture::Texture;

/// Rectangular section of a [`Texture`]
///
/// This type does not carry a reference to its [`Texture`].
/// It's more like a 2-dimensional index.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct TextureSection {
    /// X-Coordinate of the section's top left corner in the texture's pixel coordinates
    pub x: u16,

    /// Y-Coordinate of the section's top left corner in the texture's pixel coordinates
    pub y: u16,

    /// Width of the section in pixels
    pub width: u16,

    /// Width of the section in pixels
    pub height: u16,

    /// Should the section be rotated a 1/4 revolution counter-clockwise?
    ///
    /// This feature is slightly more advanced and can be used to pack a sprite atlas more compactly.
    pub rotate: bool,
}

impl TextureSection {
    /// Creates an empty `TextureSection`
    pub fn empty() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            rotate: false,
        }
    }

    /// Creates a `TextureSection` covering the entire `Texture`
    pub fn entire(tex: &Texture) -> Self {
        Self {
            x: 0,
            y: 0,
            width: tex.width(),
            height: tex.height(),
            rotate: false,
        }
    }

    /// Converts the `TextureSection` to the `Tex3DS_SubTexture` expected by the C API.
    ///
    /// The section's `Texture` is required to calculate the uv coordinates.
    ///
    /// # Panics
    /// If the section does not fit into the texture.
    pub fn convert_to_raw(&self, tex: &Texture) -> Tex3DS_SubTexture {
        assert!(self.y < tex.height());
        assert!(self.x < tex.width());
        assert!(self.x + self.width <= tex.width());
        assert!(self.y + self.height <= tex.height());

        // Coordinates of section in xy measure in pixel
        let left = self.x;
        let right = self.x + self.width;
        let top = self.y;
        let bottom = self.y + self.height;

        // Coordinates of section in xy measure as fraction
        let left = left as f32 / tex.width() as f32;
        let right = right as f32 / tex.width() as f32;
        let top = top as f32 / tex.height() as f32;
        let bottom = bottom as f32 / tex.height() as f32;

        // Coordinates of section in uv measure as fraction
        let left = left;
        let right = right;
        let top = 1. - top;
        let bottom = 1. - bottom;

        if self.rotate {
            todo!();
        }

        Tex3DS_SubTexture {
            width: self.width,
            height: self.height,
            left,
            top,
            right,
            bottom,
        }
    }
}
