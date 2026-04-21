use std::fmt;
use std::num::NonZeroU16;

/// The size of a 3ds texture
///
/// It must be a power of two between 8 and 1024 (inclusive).
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct TexSize(NonZeroU16);

impl fmt::Debug for TexSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0.get(), f)
    }
}

impl TexSize {
    /// The smallest possible texture size
    pub const MIN: Self = Self::new(8).unwrap();

    /// The largest possible texture size
    pub const MAX: Self = Self::new(1024).unwrap();

    /// Checks a `u16` to be a valid `TexSize`
    pub const fn new(size: u16) -> Option<Self> {
        if !matches!(size, 8 | 16 | 32 | 64 | 128 | 256 | 512 | 1024) {
            return None;
        }
        Some(Self(
            NonZeroU16::new(size).expect("size has already been checked to be non zero"),
        ))
    }

    /// Checks a `u16` to be a valid `TexSize`
    /// rounding up to the next valid one if possible.
    pub const fn new_ceil(mut size: u16) -> Option<Self> {
        if size < 8 || size > 1024 {
            return None;
        }

        size -= 1;
        size |= size >> 1;
        size |= size >> 2;
        size |= size >> 4;
        size |= size >> 8;
        size += 1;

        Some(Self::new(size).unwrap())
    }

    /// Accesses the size
    pub fn get(&self) -> u16 {
        self.0.get()
    }
}
