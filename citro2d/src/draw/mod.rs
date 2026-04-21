use thiserror::Error;

pub use self::ctx::*;
pub use self::drawable::*;
pub use self::primitives::*;

mod ctx;
mod drawable;
mod primitives;

pub type Result = std::result::Result<(), Error>;

/// A draw command failed.
///
/// A buffer is probably full.
///
/// The wrapped C library's API does not actually tell the reason.
///
/// From looking at the source code, there are two checks which might yield an error:
/// 1. The c2d context is not initialized / active
/// 2. The context's vertex or index buffer does not have enough space
///
/// Option 1 should be prevented by this crate's public API.
/// This only leaves option two.
#[derive(Debug, Error)]
#[error("Failed to draw. A buffer is probably full.")]
pub struct Error(());

fn check(success: bool) -> Result {
    if success { Ok(()) } else { Err(Error(())) }
}
