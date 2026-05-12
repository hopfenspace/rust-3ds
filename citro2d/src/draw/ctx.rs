use citro2d_sys::*;

use crate::color::Rgba;
use crate::draw;
use crate::draw::Drawable;
use crate::draw::check;

pub struct Ctx {
    _private: (),
}

impl Ctx {
    pub(crate) fn new() -> Self {
        Self { _private: () }
    }

    /// Draws a [`Drawable`] shape.
    ///
    /// The following primitives are built-in:
    /// - [`Triangle`](draw::Triangle)
    /// - [`Line`](draw::Line)
    /// - [`Rectangle`](draw::Rectangle)
    /// - [`Ellipse`](draw::Ellipse)
    /// - [`Image`](draw::Image)
    pub fn draw(&mut self, drawable: impl Drawable) -> draw::Result {
        drawable.draw(self)
    }

    /// Draws a straight line.
    ///
    /// For more control call [`Ctx::draw`] with [`Line`](draw::Line).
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

    /// Draws a filled, axis-aligned rectangle.
    ///
    /// For more control call [`Ctx::draw`] with [`Rectangle`](draw::Rectangle).
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgba) -> draw::Result {
        unsafe { check(C2D_DrawRectSolid(x, y, 0., w, h, color.to_raw())) }
    }

    /// Draws a filled, axis-aligned rectangle.
    ///
    /// For more control call [`Ctx::draw`] with [`Ellipse`](draw::Ellipse).
    pub fn circle(&mut self, x: f32, y: f32, radius: f32, color: Rgba) -> draw::Result {
        unsafe { check(C2D_DrawCircleSolid(x, y, 0., radius, color.to_raw())) }
    }
}
