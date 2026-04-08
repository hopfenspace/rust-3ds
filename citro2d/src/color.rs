#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
impl Rgb {
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
    };

    pub const RED: Self = Self { r: 255, g: 0, b: 0 };

    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };

    pub const fn with_alpha(self, a: u8) -> Rgba {
        Rgba {
            r: self.r,
            g: self.g,
            b: self.b,
            a,
        }
    }

    pub const fn to_rgba(self) -> Rgba {
        self.with_alpha(255)
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
impl Rgba {
    pub const WHITE: Self = Rgb::WHITE.to_rgba();

    pub const RED: Self = Rgb::RED.to_rgba();

    pub const BLACK: Self = Rgb::BLACK.to_rgba();

    pub fn to_raw(self) -> u32 {
        u32::from_ne_bytes([self.r, self.g, self.b, self.a])
    }
}
