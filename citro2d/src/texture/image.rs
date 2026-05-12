//! Additional functionality depending on the `image` feature

use citro2d_core::texture::TexFormat;
use citro2d_core::texture::TexSize;
use citro2d_core::texture::image::copy_image_to_buffer;
use image::DynamicImage;

use crate::texture::Texture;
use crate::texture::section::TextureSection;

impl Texture {
    /// Converts an image loaded with the [`image`] crate into a `Texture`.
    ///
    /// The `Texture` is padded to fulfill the [`TexSize`] constraints.
    /// The returned `TextureSection` describes the actual image within the padded `Texture`.
    ///
    /// # Panics
    /// If the image is exceeding the maximum [`TexSize`].
    pub fn from_image(image: DynamicImage) -> (Self, TextureSection) {
        assert!(image.width() <= 1024);
        assert!(image.height() <= 1024);

        let actual_width = u16::try_from(image.width()).unwrap();
        let actual_height = u16::try_from(image.height()).unwrap();
        let tex_width = TexSize::new_ceil(actual_width).unwrap();
        let tex_height = TexSize::new_ceil(actual_height).unwrap();

        let mut texture;
        match image {
            DynamicImage::ImageRgba8(image) => {
                texture = Texture::new(tex_width, tex_height, TexFormat::Rgba8).unwrap();
                texture.write_buffer(|buf| copy_image_to_buffer(image, buf, tex_width));
            }
            DynamicImage::ImageRgb8(image) => {
                texture = Texture::new(tex_width, tex_height, TexFormat::Rgb8).unwrap();
                texture.write_buffer(|buf| copy_image_to_buffer(image, buf, tex_width));
            }
            _ => todo!(),
        }

        (
            texture,
            TextureSection {
                x: 0,
                y: 0,
                width: actual_width,
                height: actual_height,
                rotate: false,
            },
        )
    }
}
