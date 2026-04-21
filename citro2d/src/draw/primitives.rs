use citro2d_sys::*;

use crate::color::Rgba;
use crate::draw::Ctx;
use crate::draw::Drawable;
use crate::draw::check;

/// A filled triangle
pub struct Triangle {
    /// X-coordinate of 1st corner
    pub x0: f32,

    /// Y-coordinate of 1st corner
    pub y0: f32,

    /// Color of 1st corner
    pub c0: Rgba,

    /// X-coordinate of 2nd corner
    pub x1: f32,

    /// Y-coordinate of 2nd corner
    pub y1: f32,

    /// Color of 2nd corner
    pub c1: Rgba,

    /// X-coordinate of 3rd corner
    pub x2: f32,

    /// Y-coordinate of 3rd corner
    pub y2: f32,

    /// Color of 3rd corner
    pub c2: Rgba,

    /// Depth to draw at
    pub d: f32,
}

/// A straight line
pub struct Line {
    /// X-coordinate of 1st point
    pub x0: f32,

    /// Y-coordinate of 1st point
    pub y0: f32,

    /// Color of 1st point
    pub c0: Rgba,

    /// X-coordinate of 2nd point
    pub x1: f32,

    /// Y-coordinate of 2nd point
    pub y1: f32,

    /// Color of 2nd point
    pub c1: Rgba,

    /// Thickness
    pub t: f32,

    /// Depth to draw at
    pub d: f32,
}

/// A filled, axis-aligned rectangle
pub struct Rectangle {
    /// X-coordinate of the top-left corner
    pub x: f32,

    /// Y-coordinate of the top-left corner
    pub y: f32,

    /// Width of the rectangle
    pub w: f32,

    /// Height of the rectangle
    pub h: f32,

    /// Depth to draw at
    pub d: f32,

    /// Color of the top-left corner
    pub c_tl: Rgba,

    /// Color of the top-right corner
    pub c_tr: Rgba,

    /// Color of the bottom-left corner
    pub c_bl: Rgba,

    /// Color of the bottom-right corner
    pub c_br: Rgba,
}

/// A filled, axis-aligned ellipse
pub struct Ellipse {
    pub x: f32,
    pub y: f32,

    /// Width of the ellipse
    pub w: f32,

    /// Height of the ellipse
    pub h: f32,

    /// Depth to draw at
    pub d: f32,

    /// Color of the top-left "corner"
    pub c_tl: Rgba,

    /// Color of the top-right "corner"
    pub c_tr: Rgba,

    /// Color of the bottom-left "corner"
    pub c_bl: Rgba,

    /// Color of the bottom-right "corner"
    pub c_br: Rgba,
}

impl Drawable for Triangle {
    fn draw(self, _ctx: &mut Ctx) -> crate::draw::Result {
        unsafe {
            check(C2D_DrawTriangle(
                self.x0,
                self.y0,
                self.c0.to_raw(),
                self.x1,
                self.y1,
                self.c1.to_raw(),
                self.x2,
                self.y2,
                self.c2.to_raw(),
                self.d,
            ))
        }
    }
}

impl Drawable for Line {
    fn draw(self, _ctx: &mut Ctx) -> crate::draw::Result {
        unsafe {
            check(C2D_DrawLine(
                self.x0,
                self.y0,
                self.c0.to_raw(),
                self.x1,
                self.y1,
                self.c1.to_raw(),
                self.t,
                self.d,
            ))
        }
    }
}

impl Drawable for Rectangle {
    fn draw(self, _ctx: &mut Ctx) -> crate::draw::Result {
        unsafe {
            check(C2D_DrawRectangle(
                self.x,
                self.y,
                self.d,
                self.w,
                self.h,
                self.c_tl.to_raw(),
                self.c_tr.to_raw(),
                self.c_bl.to_raw(),
                self.c_br.to_raw(),
            ))
        }
    }
}

impl Drawable for Ellipse {
    fn draw(self, _ctx: &mut Ctx) -> crate::draw::Result {
        unsafe {
            check(C2D_DrawEllipse(
                self.x,
                self.y,
                self.d,
                self.w,
                self.h,
                self.c_tl.to_raw(),
                self.c_tr.to_raw(),
                self.c_bl.to_raw(),
                self.c_br.to_raw(),
            ))
        }
    }
}
