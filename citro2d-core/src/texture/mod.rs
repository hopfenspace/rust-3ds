//! Types and function for working with 3ds textures and their buffers.

pub use crate::texture::buffer::buffer_index;
pub use crate::texture::format::TexFormat;
pub use crate::texture::size::TexSize;

mod buffer;
mod format;
#[cfg(feature = "image")]
pub mod image;
mod size;
