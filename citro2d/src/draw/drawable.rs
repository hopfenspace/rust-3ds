use crate::draw;

pub trait Drawable {
    fn draw(self, ctx: &mut draw::Ctx) -> draw::Result;
}

impl<T> Drawable for T
where
    T: FnOnce(&mut draw::Ctx) -> draw::Result,
{
    fn draw(self, ctx: &mut draw::Ctx) -> draw::Result {
        self(ctx)
    }
}
