//! The scene: the one mold of the page and the names of its cities.
//!
//! The mold is some thousands of tubes, and it changes twenty-five times
//! a second. It lives here, in one place of the thread, and not in the
//! view model: the model holds what the page SHOWS of it — a beat, a
//! measure, a count — and the field reads the tubes where they are when
//! it paints.

use std::cell::{Cell, RefCell};

use crate::mold::Mold;

/// The field the mold lives on, in its own units. The page scales it to
/// the box it is given.
pub const WIDTH: f64 = 960.0;
pub const HEIGHT: f64 = 700.0;
pub const SPACING: f64 = 22.0;

/// How long the mold goes on after the last touch: a minute at 25 beats
/// a second. Then the page rests until the next touch.
const AWAKE: u32 = 1500;

/// The capitals the page opens with: name, latitude, longitude.
pub const CAPITALS: [(&str, f64, f64); 20] = [
    ("São Paulo", -23.55, -46.63),
    ("Rio de Janeiro", -22.91, -43.17),
    ("Belo Horizonte", -19.92, -43.94),
    ("Brasília", -15.79, -47.88),
    ("Salvador", -12.97, -38.50),
    ("Recife", -8.05, -34.88),
    ("Fortaleza", -3.73, -38.52),
    ("Manaus", -3.12, -60.02),
    ("Belém", -1.46, -48.50),
    ("Curitiba", -25.43, -49.27),
    ("Porto Alegre", -30.03, -51.23),
    ("Goiânia", -16.69, -49.26),
    ("Cuiabá", -15.60, -56.10),
    ("Campo Grande", -20.47, -54.62),
    ("Vitória", -20.32, -40.34),
    ("Florianópolis", -27.60, -48.55),
    ("São Luís", -2.53, -44.30),
    ("Natal", -5.79, -35.21),
    ("Porto Velho", -8.76, -63.90),
    ("Teresina", -5.09, -42.80),
];

/// What the hand does on the field.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tool {
    #[default]
    City,
    Barrier,
    Eraser,
}

pub struct Scene {
    pub mold: Mold,
    /// The cities that have a name, by their node.
    pub names: Vec<(usize, &'static str)>,
}

impl Scene {
    fn new() -> Scene {
        let mut scene = Scene { mold: Mold::new(WIDTH, HEIGHT, SPACING, 2026), names: Vec::new() };
        scene.capitals();
        scene
    }

    /// No city and no barrier.
    pub fn clear(&mut self) {
        self.mold.cities.clear();
        self.names.clear();
        for node in &mut self.mold.nodes {
            node.blocked = false;
        }
    }

    /// The capitals of Brazil, each at its own latitude and longitude.
    pub fn capitals(&mut self) {
        self.clear();
        let side = 650.0;
        let (left, top) = ((WIDTH - side) * 0.5, (HEIGHT - side) * 0.5);
        for (name, latitude, longitude) in CAPITALS {
            let x = left + (longitude + 65.0) / 31.5 * side;
            let y = top + (0.5 - latitude) / 31.5 * side;
            if let Some(node) = self.mold.nearest(x, y)
                && !self.mold.cities.contains(&node)
            {
                self.mold.cities.push(node);
                self.names.push((node, name));
            }
        }
        self.mold.regrow();
    }

    /// Eleven cities by chance, none too near another.
    pub fn scatter(&mut self, mut seed: u64) {
        self.clear();
        let mut random = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        while self.mold.cities.len() < 11 {
            let (x, y) = (60.0 + random() * (WIDTH - 120.0), 60.0 + random() * (HEIGHT - 120.0));
            let far = self.mold.cities.iter().all(|city| {
                let node = self.mold.nodes[*city];
                (node.x - x).powi(2) + (node.y - y).powi(2) > 110.0 * 110.0
            });
            if let Some(node) = self.mold.nearest(x, y).filter(|_| far) {
                self.mold.cities.push(node);
            }
        }
        self.mold.regrow();
    }

    /// The hand on the field, at a point in the field's own units.
    /// `press` is the first touch of a stroke; the rest of the stroke
    /// only paints. `true` when the scene changed.
    pub fn hand(&mut self, tool: Tool, x: f64, y: f64, press: bool) -> bool {
        match tool {
            Tool::City if press => {
                self.toggle_city(x, y);
                true
            }
            Tool::City => false,
            tool => {
                let changed = self.mold.paint(x, y, 26.0, tool == Tool::Barrier);
                if changed {
                    // a city under a new barrier is gone, and its name with it
                    let cities = &self.mold.cities;
                    self.names.retain(|(city, _)| cities.contains(city));
                    self.mold.spread(0.35);
                }
                changed
            }
        }
    }

    /// A city goes where there was none, and a city that was pressed
    /// goes away. The mold spreads again around the network it has.
    fn toggle_city(&mut self, x: f64, y: f64) {
        let hit = self.mold.cities.iter().position(|city| {
            let node = self.mold.nodes[*city];
            (node.x - x).powi(2) + (node.y - y).powi(2) < 18.0 * 18.0
        });
        if let Some(index) = hit {
            let node = self.mold.cities.remove(index);
            self.names.retain(|(named, _)| *named != node);
        } else if let Some(node) = self.mold.nearest(x, y) {
            self.mold.cities.push(node);
        }
        self.mold.spread(0.35);
    }
}

thread_local! {
    static SCENE: RefCell<Scene> = RefCell::new(Scene::new());
    /// The beats left before the mold rests.
    static AWAKE_FOR: Cell<u32> = const { Cell::new(AWAKE) };
}

/// Reads the scene.
pub fn read<R>(f: impl FnOnce(&Scene) -> R) -> R {
    SCENE.with(|scene| f(&scene.borrow()))
}

/// Changes the scene, and wakes the mold: a change is a touch.
pub fn change<R>(f: impl FnOnce(&mut Scene) -> R) -> R {
    AWAKE_FOR.with(|left| left.set(AWAKE));
    SCENE.with(|scene| f(&mut scene.borrow_mut()))
}

/// One beat of the mold's life with this appetite. `false` when the mold
/// rests: nothing moved, and nothing is to be painted.
pub fn beat(appetite: f64) -> bool {
    let left = AWAKE_FOR.with(Cell::get);
    if left == 0 {
        return false;
    }
    AWAKE_FOR.with(|awake| awake.set(left - 1));
    SCENE.with(|scene| {
        let mold = &mut scene.borrow_mut().mold;
        if (mold.appetite - appetite).abs() > 1e-9 {
            // a new appetite is a new mold: it grows again from the start
            mold.appetite = appetite;
            mold.regrow();
            AWAKE_FOR.with(|awake| awake.set(AWAKE));
        }
        mold.step(0.16);
    });
    true
}
