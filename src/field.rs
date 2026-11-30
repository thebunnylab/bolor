//! The field: the box that paints the mold and takes the hand.

use bunny_ui::prelude::*;

use crate::model::BolorModel;
use crate::scene::{self, HEIGHT, SPACING, WIDTH};

const NIGHT: Color = Color::hex(0x0D1117);
const DUST: Color = Color::hex(0x1B222C);
const ROCK: Color = Color::hex(0x2B3442);
const OAT: Color = Color::hex(0xFF8A3D);

/// The custom element behind [`crate::views::Dish`].
pub struct Culture {
    pub vm: BolorModel,
}

/// How the field's own units sit in the box: one scale, centred.
#[derive(Clone, Copy)]
struct Fit {
    scale: f64,
    left: f64,
    top: f64,
}

impl Fit {
    fn new(size: Size) -> Fit {
        let scale = (size.width / WIDTH).min(size.height / HEIGHT).max(0.01);
        Fit { scale, left: (size.width - WIDTH * scale) * 0.5, top: (size.height - HEIGHT * scale) * 0.5 }
    }

    fn dot(self, painter: &mut Painter, x: f64, y: f64, radius: f64, color: Color) {
        let (x, y, radius) = (self.left + x * self.scale, self.top + y * self.scale, radius * self.scale);
        painter.fill_ellipse(
            Rect { origin: Point { x: x - radius, y: y - radius }, size: Size { width: radius * 2.0, height: radius * 2.0 } },
            color,
        );
    }

    /// A point of the box, in the field's own units.
    fn inward(self, at: Point) -> (f64, f64) {
        ((at.x - self.left) / self.scale, (at.y - self.top) / self.scale)
    }
}

/// Half the width of a tube on the field: a trunk that many pairs share
/// is wide, and no wider than a city.
fn width(d: f64) -> f64 {
    0.7 + 3.4 * d.min(4.0).sqrt()
}

/// The colour of a tube: the yellow of the living mold, fainter where
/// the tube is thin.
fn vein(d: f64) -> Color {
    let alpha = (70.0 + 185.0 * (d * 2.5).min(1.0)) as u8;
    Color::rgba(245, 200, 30, alpha)
}

impl CustomElement for Culture {
    fn paint(&self, ctx: &PaintCtx, painter: &mut Painter) {
        // reading the pulse is what repaints the field when the mold moved
        let _ = self.vm.pulse.get().get();
        let size = ctx.size();
        painter.fill_rounded(Rect { origin: Point::ZERO, size }, NIGHT, 14.0);
        let fit = Fit::new(size);
        scene::read(|scene| {
            let mold = &scene.mold;
            for node in &mold.nodes {
                if node.blocked {
                    fit.dot(painter, node.x, node.y, SPACING * 0.62, ROCK);
                } else {
                    fit.dot(painter, node.x, node.y, 0.9, DUST);
                }
            }
            // a tube is drops of its own width along its length; the
            // widest tube at a node gives the drop at the node
            let mut widest = vec![0.0f64; mold.nodes.len()];
            for tube in &mold.tubes {
                if tube.d < 0.012 || mold.nodes[tube.a].blocked || mold.nodes[tube.b].blocked {
                    continue;
                }
                widest[tube.a] = widest[tube.a].max(tube.d);
                widest[tube.b] = widest[tube.b].max(tube.d);
                let (a, b) = (mold.nodes[tube.a], mold.nodes[tube.b]);
                let (radius, color) = (width(tube.d), vein(tube.d));
                for along in [0.25, 0.5, 0.75] {
                    fit.dot(painter, a.x + (b.x - a.x) * along, a.y + (b.y - a.y) * along, radius, color);
                }
            }
            for (node, d) in mold.nodes.iter().zip(&widest) {
                if *d > 0.0 {
                    fit.dot(painter, node.x, node.y, width(*d), vein(*d));
                }
            }
            for city in &mold.cities {
                let node = mold.nodes[*city];
                fit.dot(painter, node.x, node.y, 10.0, Color::WHITE);
                fit.dot(painter, node.x, node.y, 7.0, OAT);
            }
            for (city, name) in &scene.names {
                let node = mold.nodes[*city];
                let at = Point { x: fit.left + (node.x + 13.0) * fit.scale, y: fit.top + (node.y - 8.0) * fit.scale };
                painter.text(at, *name, Color::rgba(255, 255, 255, 215));
            }
        });
    }

    fn event(&self, event: &ElementEvent, ctx: &EventCtx) -> Response {
        let (at, press) = match event {
            ElementEvent::PointerDown { at, .. } => (*at, true),
            ElementEvent::PointerMoved { at, pressed: true, .. } => (*at, false),
            _ => return Response::ignored(),
        };
        let (x, y) = Fit::new(ctx.size()).inward(at);
        self.vm.hand(x, y, press);
        Response::handled()
    }

    fn stable_measure(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        "field"
    }
}
