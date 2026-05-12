use std::fmt;
use std::mem::MaybeUninit;
use std::ptr;
use std::slice;

use citro2d_core::texture::TexFormat;
use citro2d_core::texture::TexSize;
use citro3d_sys::C3D_Tex;
use citro3d_sys::C3D_Tex__bindgen_ty_1;
use citro3d_sys::C3D_Tex__bindgen_ty_2;
use citro3d_sys::C3D_Tex__bindgen_ty_3;
use citro3d_sys::C3D_TexDelete;
use citro3d_sys::C3D_TexFlush;
use citro3d_sys::C3D_TexInit;
use citro3d_sys::C3D_TexSetFilter;
use citro3d_sys::C3D_TexUpload;
use ctru_sys::GPU_LINEAR;
use ctru_sys::GPU_NEAREST;

/// Pixel buffer
pub struct Texture {
    /// `Some` until `Drop`
    ///
    /// Note, `tex->data` remains uninitialized after `Self::new`!
    texture: Option<C3D_Tex>,
    format: TexFormat,
    width: TexSize,
    height: TexSize,
}

impl Texture {
    /// Creates a new 2d texture
    ///
    /// This function will only allocate the pixel buffer.
    /// It won't clear / fill it, so it might contain random data.
    /// Call [`Texture::copy_from`] or [`Texture::write_buffer`] to initialize it.
    pub fn new(width: TexSize, height: TexSize, format: TexFormat) -> Option<Self> {
        let mut texture = zero_c3d_tex();

        let success = unsafe {
            // From looking at the source code:
            // This function sets some values on the struct including the pointer from a linear alloc.
            // It does not store the pointer we give it in any way.
            // So we still have full ownership over it.
            C3D_TexInit(
                &mut texture as *mut C3D_Tex,
                width.get(),
                height.get(),
                format.to_byte(),
            )
        };

        if !success {
            return None;
        }

        unsafe {
            // Copy-pasta from citro3-rs
            //
            // Similar to the unsafe block above, we still keep full ownership.
            C3D_TexSetFilter(&mut texture as *mut C3D_Tex, GPU_LINEAR, GPU_NEAREST);
        }

        Some(Self {
            texture: Some(texture),
            format,
            width,
            height,
        })
    }

    /// Width of the texture measured in pixels
    pub fn width(&self) -> u16 {
        self.width.get()
    }

    /// Height of the texture measured in pixels
    pub fn height(&self) -> u16 {
        self.height.get()
    }

    /// Size of the underlying pixel buffer measured in bytes
    pub fn size(&self) -> usize {
        self.texture.as_ref().map(C3D_Tex::size).unwrap_or(0)
    }

    /// Writes `data` to the underlying pixel buffer
    ///
    /// # Panics
    /// if `data.len() != self.size()`
    pub fn copy_from(&mut self, data: &[u8]) {
        assert_eq!(data.len(), self.size());

        unsafe {
            // From looking at the source code:
            //
            // This amount to a memcpy whose size evaluates to `tex->size` (for 2d textures!)
            // This has been checked in the assertion above.
            C3D_TexUpload(self.as_raw(), data.as_ptr() as *const _);
            C3D_TexFlush(self.as_raw());
        }
    }

    /// Writes the texture's pixel buffer using a closure.
    pub fn write_buffer<R>(
        &mut self,
        write: impl for<'b> FnOnce(&'b mut [MaybeUninit<u8>]) -> R,
    ) -> R {
        let Some(tex) = &mut self.texture else {
            return write(&mut []);
        };

        let data = unsafe {
            // SAFETY:
            // We initialized texture as a 2d texture.
            // It uses the data ptr and not the cube ptr.
            tex.__bindgen_anon_1.data
        };

        let buffer = unsafe {
            // SAFETY:
            // We initialized texture as a 2d texture.
            // `data` is a pointer to an allocation in the linear memory.
            // `size` stores the actual size of the allocation, because `maxLevel` is `0`.
            // I hope, the GPU only reads from the linear memory while the appcore is blocked.
            // It would mean we are the sole owner of this pointer and can create an exclusive borrow.
            slice::from_raw_parts_mut(data as *mut MaybeUninit<u8>, tex.size())
        };

        let ret = write(buffer);

        unsafe {
            C3D_TexFlush(tex as *mut _);
        }

        ret
    }

    /// Retrieves a raw pointer to the contained [`C3D_Tex`]
    ///
    /// Beware, you may only use the pointer while your `&mut self` borrow is life!
    pub fn as_raw(&mut self) -> *mut C3D_Tex {
        self.texture
            .as_mut()
            .map(|x| x as *mut _)
            .unwrap_or(ptr::null_mut())
    }
}

impl fmt::Debug for Texture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Texture")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("format", &self.format)
            .finish_non_exhaustive()
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        if let Some(mut texture) = self.texture.take() {
            unsafe {
                C3D_TexDelete(&mut texture as *mut C3D_Tex);
            }
        }
    }
}

fn zero_c3d_tex() -> C3D_Tex {
    C3D_Tex {
        __bindgen_anon_1: C3D_Tex__bindgen_ty_1 {
            data: ptr::null_mut(),
        },
        _bitfield_align_1: [0; _],
        _bitfield_1: Default::default(),
        __bindgen_anon_2: C3D_Tex__bindgen_ty_2 { dim: 0 },
        param: 0,
        border: 0,
        __bindgen_anon_3: C3D_Tex__bindgen_ty_3 { lodParam: 0 },
    }
}
