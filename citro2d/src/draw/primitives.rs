use std::ptr;

use citro2d_sys::*;

use crate::color::Rgba;
use crate::draw;
use crate::draw::Drawable;
use crate::draw::check;
use crate::texture::Texture;
use crate::texture::TextureSection;

/// Union of all [`Drawable`] primitives
pub enum Primitive<'tex> {
    Triangle(Triangle),
    Line(Line),
    Rectangle(Rectangle),
    Ellipse(Ellipse),
    Image(Image<'tex>),
}

impl Primitive<'_> {
    /// Gets the depth to draw at
    pub fn d(&self) -> f32 {
        match self {
            Primitive::Triangle(x) => x.d,
            Primitive::Line(x) => x.d,
            Primitive::Rectangle(x) => x.d,
            Primitive::Ellipse(x) => x.d,
            Primitive::Image(x) => x.d,
        }
    }
}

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

/// A rectangle of pixels
pub struct Image<'tex> {
    /// Pixel buffer to load from
    pub texture: &'tex mut Texture,

    /// Buffer section to draw
    pub section: TextureSection,

    /// X-coordinate of the top-left corner
    pub x: f32,

    /// Y-coordinate of the top-left corner
    pub y: f32,

    /// Depth to draw at
    pub d: f32,
}

impl Drawable for Primitive<'_> {
    fn draw(self, ctx: &mut draw::Ctx) -> draw::Result {
        match self {
            Primitive::Triangle(x) => x.draw(ctx),
            Primitive::Line(x) => x.draw(ctx),
            Primitive::Rectangle(x) => x.draw(ctx),
            Primitive::Ellipse(x) => x.draw(ctx),
            Primitive::Image(x) => x.draw(ctx),
        }
    }
}

impl Drawable for Triangle {
    fn draw(self, _ctx: &mut draw::Ctx) -> draw::Result {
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
    fn draw(self, _ctx: &mut draw::Ctx) -> draw::Result {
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
    fn draw(self, _ctx: &mut draw::Ctx) -> draw::Result {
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
    fn draw(self, _ctx: &mut draw::Ctx) -> draw::Result {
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

impl Drawable for Image<'_> {
    fn draw(self, _ctx: &mut draw::Ctx) -> draw::Result {
        const SCALE_X: f32 = 1.;
        const SCALE_Y: f32 = 1.;
        let params = C2D_DrawParams {
            pos: C2D_DrawParams__bindgen_ty_1 {
                x: self.x,
                y: self.y,
                w: SCALE_X * self.section.width as f32,
                h: SCALE_Y * self.section.height as f32,
            },
            center: C2D_DrawParams__bindgen_ty_2 { x: 0., y: 0. },
            depth: self.d,
            angle: 0.,
        };

        let subtex = self.section.convert_to_raw(&self.texture);

        unsafe {
            check(C2D_DrawImage(
                C2D_Image {
                    tex: self.texture.as_raw(),
                    subtex: &subtex as *const _,
                },
                &params as _,
                ptr::null(),
            ))
        }
    }
}
