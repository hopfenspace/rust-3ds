use citro2d_sys as sys;

pub struct C2d {
    _private: (),
}

impl C2d {
    /// Initializes c2d
    pub fn init() -> Option<C2d> {
        let success = unsafe { sys::C2D_Init(sys::C2D_DEFAULT_MAX_OBJECTS.into()) };
        if success {
            Some(C2d { _private: () })
        } else {
            None
        }
    }
}

impl Drop for C2d {
    fn drop(&mut self) {
        unsafe {
            sys::C2D_Fini();
        }
    }
}
