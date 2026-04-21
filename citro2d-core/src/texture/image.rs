//! Write [`image`] types to texture buffers

use std::mem::MaybeUninit;

use image::GenericImageView;
use image::Rgb;
use image::Rgba;

use crate::texture::TexFormat;
use crate::texture::TexSize;
use crate::texture::buffer_index;

/// Copies an image (of supported pixel type) to a texture buffer.
pub fn copy_image_to_buffer<I>(image: I, buffer: &mut [MaybeUninit<u8>], buffer_width: TexSize)
where
    I: GenericImageView<Pixel: PixelFormat>,
{
    assert!(image.width() < u32::from(TexSize::MAX.get()));
    assert!(image.height() < u32::from(TexSize::MAX.get()));

    let img_width = u16::try_from(image.width()).unwrap();
    let img_height = u16::try_from(image.height()).unwrap();
    let pixel_size = I::Pixel::FORMAT.pixel_size().unwrap();

    for y in 0..img_height {
        for x in 0..img_width {
            let pixel = image.get_pixel(u32::from(x), u32::from(y));
            let pixel_bytes = pixel.to_bytes();
            let pixel_bytes = pixel_bytes.as_ref();
            debug_assert_eq!(Some(pixel_bytes.len()), I::Pixel::FORMAT.pixel_size());

            let index = buffer_index(x, y, buffer_width);
            let buffer_bytes = &mut buffer[index * pixel_size..][..pixel_bytes.len()];

            for i in 0..pixel_bytes.len() {
                buffer_bytes[i].write(pixel_bytes[i]);
            }
        }
    }
}

pub trait PixelFormat {
    const FORMAT: TexFormat;

    type Bytes: AsRef<[u8]>;
    fn to_bytes(&self) -> Self::Bytes;
}
impl PixelFormat for Rgb<u8> {
    const FORMAT: TexFormat = TexFormat::Rgb8;

    type Bytes = [u8; 3];
    fn to_bytes(&self) -> Self::Bytes {
        let [r, g, b] = self.0;
        [b, g, r]
    }
}
impl PixelFormat for Rgba<u8> {
    const FORMAT: TexFormat = TexFormat::Rgba8;

    type Bytes = [u8; 4];
    fn to_bytes(&self) -> Self::Bytes {
        let [r, g, b, a] = self.0;
        [a, b, g, r]
    }
}
