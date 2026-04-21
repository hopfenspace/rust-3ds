/// Color formats supported by the 3ds
#[repr(u8)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum TexFormat {
    /// 8-bit Red + 8-bit Green + 8-bit Blue + 8-bit Alpha
    Rgba8,

    /// 8-bit Red + 8-bit Green + 8-bit Blue
    Rgb8,

    /// 5-bit Red + 5-bit Green + 5-bit Blue + 1-bit Alpha
    Rgba5551,

    /// 5-bit Red + 6-bit Green + 5-bit Blue
    Rgb565,

    /// 4-bit Red + 4-bit Green + 4-bit Blue + 4-bit Alpha
    RgbA4,

    /// 8-bit Luminance + 8-bit Alpha
    La8,

    /// 8-bit Hi + 8-bit Lo
    Hilo8,

    /// 8-bit Luminance
    L8,

    /// 8-bit Alpha
    A8,

    /// 4-bit Luminance + 4-bit Alpha
    La4,

    /// 4-bit Luminance
    L4,

    /// 4-bit Alpha
    A4,

    /// ETC1 texture compression
    Etc1,

    /// ETC1 texture compression + 4-bit Alpha
    Etc1A4,
}

impl TexFormat {
    /// Converts a `TexFormat` to a byte.
    pub const fn to_byte(self) -> u8 {
        self as u8
    }

    /// Converts a byte to a `TexFormat`
    pub const fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Rgba8,
            1 => Self::Rgb8,
            2 => Self::Rgba5551,
            3 => Self::Rgb565,
            4 => Self::RgbA4,
            5 => Self::La8,
            6 => Self::Hilo8,
            7 => Self::L8,
            8 => Self::A8,
            9 => Self::La4,
            10 => Self::L4,
            11 => Self::A4,
            12 => Self::Etc1,
            13 => Self::Etc1A4,
            _ => return None,
        })
    }

    /// Pixel size used for this `TexFormat` in number of bytes
    ///
    /// # `None`
    /// If the `TexFormat`'s pixels can't be measured in bytes.
    #[track_caller]
    pub const fn pixel_size(&self) -> Option<usize> {
        Some(match self {
            TexFormat::Rgba8 => 4,
            TexFormat::Rgb8 => 3,
            TexFormat::Rgba5551 => 2,
            TexFormat::Rgb565 => 2,
            TexFormat::RgbA4 => 2,
            TexFormat::La8 => 2,
            TexFormat::Hilo8 => 2,
            TexFormat::L8 => 1,
            TexFormat::A8 => 1,
            TexFormat::La4 => 1,
            TexFormat::L4 => return None, // panic!("pixel is half a byte"),
            TexFormat::A4 => return None, // panic!("pixel is half a byte"),
            TexFormat::Etc1 => return None, // panic!("pixels are stored in compressed chunks"),
            TexFormat::Etc1A4 => return None, // panic!("pixels are stored in compressed chunks"),
        })
    }
}

const _: () = {
    let mut b = 0;
    loop {
        if let Some(f) = TexFormat::from_byte(b) {
            assert!(f.to_byte() == b);
        }

        if b < 255 {
            b += 1;
        } else {
            break;
        }
    }
};

#[cfg(feature = "ctru-sys")]
mod ctru_comp_test {
    use ctru_sys::GPU_TEXCOLOR;

    use super::TexFormat;

    const _: () = assert!(TexFormat::Rgba8 as GPU_TEXCOLOR == ctru_sys::GPU_RGBA8);
    const _: () = assert!(TexFormat::Rgb8 as GPU_TEXCOLOR == ctru_sys::GPU_RGB8);
    const _: () = assert!(TexFormat::Rgba5551 as GPU_TEXCOLOR == ctru_sys::GPU_RGBA5551);
    const _: () = assert!(TexFormat::Rgb565 as GPU_TEXCOLOR == ctru_sys::GPU_RGB565);
    const _: () = assert!(TexFormat::RgbA4 as GPU_TEXCOLOR == ctru_sys::GPU_RGBA4);
    const _: () = assert!(TexFormat::La8 as GPU_TEXCOLOR == ctru_sys::GPU_LA8);
    const _: () = assert!(TexFormat::Hilo8 as GPU_TEXCOLOR == ctru_sys::GPU_HILO8);
    const _: () = assert!(TexFormat::L8 as GPU_TEXCOLOR == ctru_sys::GPU_L8);
    const _: () = assert!(TexFormat::A8 as GPU_TEXCOLOR == ctru_sys::GPU_A8);
    const _: () = assert!(TexFormat::La4 as GPU_TEXCOLOR == ctru_sys::GPU_LA4);
    const _: () = assert!(TexFormat::L4 as GPU_TEXCOLOR == ctru_sys::GPU_L4);
    const _: () = assert!(TexFormat::A4 as GPU_TEXCOLOR == ctru_sys::GPU_A4);
    const _: () = assert!(TexFormat::Etc1 as GPU_TEXCOLOR == ctru_sys::GPU_ETC1);
    const _: () = assert!(TexFormat::Etc1A4 as GPU_TEXCOLOR == ctru_sys::GPU_ETC1A4);
}
