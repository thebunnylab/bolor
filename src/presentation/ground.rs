//! The ground: the agar-dark floor of the page, and the page's ruler.
//!
//! It lies under everything and takes the whole window. When it paints
//! it notes its size, and that is how the page learns how wide the
//! window is: the bench's life reads the note on its next beat and picks
//! the layout the window has room for.

use std::cell::Cell;

use bunny_ui::prelude::*;

const AGAR: Color = Color::hex(0x0B0F0A);

thread_local! {
    static WINDOW: Cell<Size> = const { Cell::new(Size { width: 0.0, height: 0.0 }) };
}

/// The size the ground had when it last painted: the window's. Zero
/// before the first frame.
pub fn window() -> Size {
    WINDOW.with(Cell::get)
}

pub struct Ground;

impl CustomElement for Ground {
    fn paint(&self, ctx: &PaintCtx, painter: &mut Painter) {
        let size = ctx.size();
        painter.fill(
            Rect {
                origin: Point::ZERO,
                size,
            },
            AGAR,
        );
        WINDOW.with(|window| window.set(size));
    }

    fn stable_measure(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        "ground"
    }
}
