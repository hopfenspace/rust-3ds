use citro2d_core::texture::TexFormat;
use citro2d_core::texture::TexSize;
use citro2d_sys::*;

use crate::texture::Texture;

pub struct Image {
    pub(crate) texture: Texture,
    pub(crate) sub_tex: Tex3DS_SubTexture,
}

impl Image {
    /// Creates a new image containing an entire `Texture`
    pub fn new(texture: Texture) -> Self {
        Self {
            sub_tex: Tex3DS_SubTexture {
                width: texture.width(),
                height: texture.height(),
                // Section in UV coordinates
                left: 0.0,
                top: 1.0,
                right: 1.0,
                bottom: 0.0,
            },
            texture,
        }
    }

    /// Converts an image loaded with the [`image`] crate
    #[cfg(feature = "image")]
    pub fn from_image(image: image::DynamicImage) -> Self {
        assert!(image.width() <= 1024);
        assert!(image.height() <= 1024);

        use citro2d_core::texture::image::copy_image_to_buffer;
        use image::DynamicImage;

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

        Self {
            texture,
            sub_tex: Tex3DS_SubTexture {
                width: actual_width,
                height: actual_height,
                left: 0.,
                top: 1.,
                right: actual_width as f32 / tex_width.get() as f32,
                bottom: 1. - actual_height as f32 / tex_height.get() as f32,
            },
        }
    }

    /// # Safety
    /// The returned `C2D_Image` must not life longer than `&mut self`
    pub(crate) unsafe fn as_raw(&mut self) -> C2D_Image {
        C2D_Image {
            tex: self.texture.as_raw(),
            subtex: &self.sub_tex as *const _,
        }
    }
}
