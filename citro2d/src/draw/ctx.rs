use crate::color::Rgba;
use crate::draw;
use crate::draw::{Drawable, check};
use citro2d_sys::{C2D_DrawCircleSolid, C2D_DrawLine, C2D_DrawRectSolid};

pub struct Ctx {
    _private: (),
}

impl Ctx {
    pub(crate) fn new() -> Self {
        Self { _private: () }
    }

    pub fn draw(&mut self, drawable: impl Drawable) -> draw::Result {
        drawable.draw(self)
    }

    pub fn line(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        thickness: f32,
        color: Rgba,
    ) -> draw::Result {
        unsafe {
            check(C2D_DrawLine(
                x0,
                y0,
                color.to_raw(),
                x1,
                y1,
                color.to_raw(),
                thickness,
                0.0,
            ))
        }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgba) -> draw::Result {
        unsafe { check(C2D_DrawRectSolid(x, y, 0., w, h, color.to_raw())) }
    }

    pub fn circle(&mut self, x: f32, y: f32, radius: f32, color: Rgba) -> draw::Result {
        unsafe { check(C2D_DrawCircleSolid(x, y, 0., radius, color.to_raw())) }
    }
}
