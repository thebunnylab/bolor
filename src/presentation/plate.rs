//! The plate: the box that paints the Petri dish and takes the hand.
//!
//! The picture follows `design/DESIGN.md`: dark agar in a glass ring
//! with its marks, the mold in the yellow of the living *Physarum*, oat
//! flakes for cities and salt for barriers.

use bunny_ui::prelude::*;

use super::bench_vm::BenchViewModel;
use crate::application::culture::{self, SIDE, SPACING, on_agar};
use crate::application::mold::Node;

const PLATE: Color = Color::hex(0x111810);
const LINE: Color = Color::hex(0x2A3326);
const LINE_2: Color = Color::hex(0x3B4734);
const CREAM: Color = Color::hex(0xEFE6CC);
const AGAR: Color = Color::hex(0x0B0F0A);

/// The glass, in the plate's own units, from the centre: where the agar
/// ends, the dotted ring, the outer ring, and the marks around it.
const GLASS: f64 = 326.0;
const DOTTED: f64 = 336.0;
const RING: f64 = 346.0;
const MARK: f64 = 340.0;

/// The custom element behind [`super::bench::Dish`].
pub struct Plate {
    pub vm: BenchViewModel,
    /// A phone's plate: no names, larger flakes, thicker veins — what
    /// reads at half the size.
    pub small: bool,
}

/// How the plate's own units sit in the box: one scale, centred. The
/// box may be any shape, and the plate is the largest circle in it.
#[derive(Clone, Copy)]
struct Fit {
    scale: f64,
    left: f64,
    top: f64,
}

impl Fit {
    fn new(size: Size) -> Fit {
        // the longest marks reach twelve units past the ring's own line
        let whole = SIDE + 8.0;
        let scale = (size.width.min(size.height) / whole).max(0.01);
        Fit {
            scale,
            left: (size.width - SIDE * scale) * 0.5,
            top: (size.height - SIDE * scale) * 0.5,
        }
    }

    fn rect(self, x: f64, y: f64, half_width: f64, half_height: f64) -> Rect {
        let (x, y) = (self.left + x * self.scale, self.top + y * self.scale);
        let (half_width, half_height) = (half_width * self.scale, half_height * self.scale);
        Rect {
            origin: Point {
                x: x - half_width,
                y: y - half_height,
            },
            size: Size {
                width: half_width * 2.0,
                height: half_height * 2.0,
            },
        }
    }

    fn dot(self, painter: &mut Painter, x: f64, y: f64, radius: f64, color: Color) {
        painter.fill_ellipse(self.rect(x, y, radius, radius), color);
    }

    /// A circle's line around the centre of the plate.
    fn ring(self, painter: &mut Painter, radius: f64, color: Color, width: f64) {
        let rect = self.rect(SIDE * 0.5, SIDE * 0.5, radius, radius);
        painter.stroke(rect, color, width, rect.size.width * 0.5);
    }

    /// A point of the box, in the plate's own units.
    fn inward(self, at: Point) -> (f64, f64) {
        (
            (at.x - self.left) / self.scale,
            (at.y - self.top) / self.scale,
        )
    }
}

/// Half the width of a tube on the plate: a trunk that many pairs share
/// is wide, and no wider than a flake.
fn width(d: f64) -> f64 {
    0.6 + 3.0 * d.min(4.0).sqrt()
}

/// The colour of a tube: the yellow of the living mold, fainter where
/// the tube is thin, and breathing.
fn vein(d: f64, breath: f64) -> Color {
    let alpha = (60.0 + 195.0 * (d * 2.5).min(1.0)) * breath;
    Color::rgba(245, 217, 10, alpha as u8)
}

/// A number in `[0, 1)` that a node keeps: where its salt grains fall,
/// where its flow mark starts.
fn chance(node: usize, salt: u32) -> f64 {
    let mut seed = (node as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ u64::from(salt).wrapping_mul(0xD1B5_4A32_D192_ED03);
    seed ^= seed >> 29;
    seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    seed ^= seed >> 32;
    (seed >> 11) as f64 / (1u64 << 53) as f64
}

impl Plate {
    /// The glass: the agar, two rings, and seventy-two marks, one long
    /// in six — the marks of labware.
    fn glass(fit: Fit, painter: &mut Painter) {
        let centre = SIDE * 0.5;
        fit.dot(painter, centre, centre, GLASS, PLATE);
        fit.ring(painter, RING, LINE, 2.0);
        for step in 0..180 {
            let turn = f64::from(step) / 180.0 * std::f64::consts::TAU;
            fit.dot(
                painter,
                centre + turn.cos() * DOTTED,
                centre + turn.sin() * DOTTED,
                0.7,
                LINE_2,
            );
        }
        for mark in 0..72 {
            let turn = f64::from(mark) / 72.0 * std::f64::consts::TAU;
            let reach = if mark % 6 == 0 { 12.0 } else { 6.0 };
            let mut along = 0.0;
            while along <= reach {
                fit.dot(
                    painter,
                    centre + turn.cos() * (MARK + along),
                    centre + turn.sin() * (MARK + along),
                    0.6,
                    LINE_2,
                );
                along += 1.5;
            }
        }
    }

    /// Salt on a node: a pale patch and three grains.
    fn salt(fit: Fit, painter: &mut Painter, index: usize, node: &Node) {
        fit.dot(
            painter,
            node.x,
            node.y,
            SPACING * 0.62,
            Color::rgba(255, 255, 255, 26),
        );
        for grain in 0..3 {
            let (dx, dy) = (
                chance(index, grain * 2) - 0.5,
                chance(index, grain * 2 + 1) - 0.5,
            );
            fit.dot(
                painter,
                node.x + dx * SPACING * 0.9,
                node.y + dy * SPACING * 0.9,
                1.5,
                Color::rgba(255, 255, 255, 200),
            );
        }
    }
}

impl CustomElement for Plate {
    fn paint(&self, ctx: &PaintCtx, painter: &mut Painter) {
        // reading the pulse is what repaints the plate when the mold moved
        let pulse = self.vm.pulse.get().get();
        let seconds = pulse as f64 * 0.04;
        // the veins breathe: a slow swell every 3.4 seconds
        let breath = 0.80 + 0.14 * (seconds / 3.4 * std::f64::consts::TAU).sin();
        let fit = Fit::new(ctx.size());
        let bold = if self.small { 1.3 } else { 1.0 };
        Self::glass(fit, painter);
        culture::read(|culture| {
            let mold = &culture.mold;
            for (index, node) in mold.nodes.iter().enumerate() {
                if !on_agar(node) {
                    continue;
                }
                if node.blocked {
                    Self::salt(fit, painter, index, node);
                } else {
                    // the mesh the mold may take: the tubes that died
                    fit.dot(painter, node.x, node.y, 0.8, Color::rgba(94, 107, 42, 90));
                }
            }
            // a tube is drops of its own width along its length; the
            // widest tube at a node gives the drop at the node
            let mut widest = vec![0.0f64; mold.nodes.len()];
            for (index, tube) in mold.tubes.iter().enumerate() {
                if tube.d < 0.012 || mold.nodes[tube.a].blocked || mold.nodes[tube.b].blocked {
                    continue;
                }
                widest[tube.a] = widest[tube.a].max(tube.d);
                widest[tube.b] = widest[tube.b].max(tube.d);
                let (a, b) = (mold.nodes[tube.a], mold.nodes[tube.b]);
                let (radius, color) = (width(tube.d) * bold, vein(tube.d, breath));
                for along in [0.25, 0.5, 0.75] {
                    fit.dot(
                        painter,
                        a.x + (b.x - a.x) * along,
                        a.y + (b.y - a.y) * along,
                        radius,
                        color,
                    );
                }
                // a trunk shows its flow: a pale mark that runs its length
                if tube.d >= 1.0 {
                    let along = (seconds / 1.1 + chance(index, 7)).fract();
                    fit.dot(
                        painter,
                        a.x + (b.x - a.x) * along,
                        a.y + (b.y - a.y) * along,
                        1.1,
                        Color::rgba(255, 246, 194, 230),
                    );
                }
            }
            for (node, d) in mold.nodes.iter().zip(&widest) {
                if *d > 0.0 {
                    fit.dot(painter, node.x, node.y, width(*d) * bold, vein(*d, breath));
                }
            }
            // oat flakes: cream, with a dark edge that lifts them off the mold
            // a flake is 18 by 12 on the bench, and 24 by 16 points on a phone
            let (wide, tall) = if self.small {
                (12.0 / fit.scale, 8.0 / fit.scale)
            } else {
                (9.0, 6.0)
            };
            for city in &mold.cities {
                let node = mold.nodes[*city];
                painter.fill_ellipse(fit.rect(node.x, node.y, wide * 1.22, tall * 1.3), AGAR);
                painter.fill_ellipse(fit.rect(node.x, node.y, wide, tall), CREAM);
            }
            if self.small {
                return;
            }
            let mut font = painter.font();
            font.size = (12.0 * fit.scale).clamp(9.0, 14.0);
            font.design = FontDesign::Mono;
            font.family = bunny_ui::text_engine::Family::named("JetBrains Mono");
            for (city, name) in &culture.names {
                let node = mold.nodes[*city];
                let at = Point {
                    x: fit.left + (node.x + 13.0) * fit.scale,
                    y: fit.top + (node.y - 20.0) * fit.scale,
                };
                painter.text_in(at, *name, CREAM, font);
            }
        });
    }

    fn event(&self, event: &ElementEvent, ctx: &EventCtx) -> Response {
        let (at, press) = match event {
            ElementEvent::PointerDown { at, .. } => (*at, true),
            ElementEvent::PointerMoved {
                at, pressed: true, ..
            } => (*at, false),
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
        "plate"
    }
}
