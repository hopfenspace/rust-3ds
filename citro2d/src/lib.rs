//! Not compatible with citro3d-rs!

pub mod color;
pub mod draw;
pub mod image;
pub mod texture;

use std::cell::RefMut;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use citro2d_sys::*;
use ctru::services::gfx::Screen;
use thiserror::Error;

use crate::color::Rgba;

pub struct C2d {
    _private: (),
}

/// Global "lock" to ensure only one instance of [`C2d`] exists at a time.
static INITIALIZED: AtomicBool = AtomicBool::new(false);

impl C2d {
    /// Initializes c2d
    pub fn init() -> Result<C2d, C2dInitError> {
        if INITIALIZED
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            return Err(C2dInitError::AlreadyInitialized);
        }

        let success = unsafe { C3D_Init(C3D_DEFAULT_CMDBUF_SIZE as _) };
        if !success {
            return Err(C2dInitError::C3dFailed);
        }

        let success = unsafe { C2D_Init(C2D_DEFAULT_MAX_OBJECTS as _) };
        if !success {
            return Err(C2dInitError::C2dFailed);
        }

        unsafe {
            C2D_Prepare();
        }

        Ok(C2d { _private: () })
    }
    #[doc(alias = "C2D_CreateScreenTarget")]
    pub fn create_screen_target<'screen>(
        &mut self,
        screen: RefMut<'screen, dyn Screen>,
    ) -> Option<ScreenTarget<'screen>> {
        let ptr = unsafe { C2D_CreateScreenTarget(screen.as_raw(), screen.side() as _) };
        if ptr.is_null() {
            None
        } else {
            Some(ScreenTarget { ptr, screen })
        }
    }

    pub fn draw(
        &mut self,
        target: &ScreenTarget<'_>,
        draw_fn: impl FnOnce(&mut draw::Ctx) -> draw::Result,
    ) -> draw::Result {
        self.draw_with_clear(Rgba::BLACK, target, draw_fn)
    }

    pub fn draw_with_clear(
        &mut self,
        clear: Rgba,
        target: &ScreenTarget<'_>,
        draw_fn: impl FnOnce(&mut draw::Ctx) -> draw::Result,
    ) -> draw::Result {
        unsafe {
            C3D_FrameBegin(C3D_FRAME_SYNCDRAW);
            C2D_SceneBegin(target.ptr);
            C2D_TargetClear(target.ptr, clear.to_raw());
        }

        let result = draw_fn(&mut draw::Ctx::new());

        unsafe {
            C2D_Flush();
            C3D_FrameEnd(0);
        }

        result
    }
}

pub struct ScreenTarget<'screen> {
    pub ptr: *mut C3D_RenderTarget,
    screen: RefMut<'screen, dyn Screen>,
}
impl Drop for ScreenTarget<'_> {
    fn drop(&mut self) {
        unsafe {
            C3D_RenderTargetDelete(self.ptr);
        }
    }
}

impl Drop for C2d {
    fn drop(&mut self) {
        unsafe {
            C2D_Fini();
            C3D_Fini();
        }
        if INITIALIZED
            .compare_exchange_weak(true, false, Ordering::Release, Ordering::Relaxed)
            .is_err()
        {
            unreachable!();
        }
    }
}

/// Error produced by [`C2d::init`]
#[derive(Debug, Error)]
pub enum C2dInitError {
    /// The c2d context has already been initialized.
    ///
    /// You can't initialize a second one until it is dropped.
    #[error("The c2d context has already been initialized")]
    AlreadyInitialized,

    /// Failed to initialize c3d context.
    ///
    /// Sadly the wrapped C lib does not expose more details.
    #[error("Failed to initialize the c3d context")] // The lib does not give more
    C3dFailed,

    /// Failed to initialize c2d context.
    ///
    /// Sadly the wrapped C lib does not expose more details.
    #[error("Failed to initialize the c2d context")] // The lib does not give more
    C2dFailed,
}
