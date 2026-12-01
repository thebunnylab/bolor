//! The culture: the one mold of the page, on its plate.
//!
//! The mold is some thousands of tubes, and it changes twenty-five times
//! a second. It lives here, in one place of the thread, and not in the
//! view model: the model holds what the page SHOWS of it — a pulse, a
//! measure, a count — and the plate reads the tubes where they are when
//! it paints.
//!
//! The plate is a Petri dish: a circle. The mesh is a square, and the
//! nodes past the glass are sealed — barriers that no tool lifts.

use std::cell::{Cell, RefCell};

use super::mold::{Mold, Node};

/// The square the mesh covers, in the plate's own units. The page scales
/// it to the box it is given.
pub const SIDE: f64 = 700.0;
pub const SPACING: f64 = 18.0;

/// The agar: the mold lives within this distance of the centre.
pub const AGAR: f64 = 316.0;

/// How long the mold goes on after the last touch: a minute at 25 beats
/// a second. Then the page rests until the next touch.
const AWAKE: u32 = 1500;

/// Beats in a second.
pub const BEATS: u32 = 25;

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

/// What the hand holds over the plate.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tool {
    /// An oat flake: a city. The mold goes after it.
    #[default]
    Oat,
    /// Salt: a barrier. The mold goes around it.
    Salt,
    /// The scraper: it takes oat and salt away.
    Scraper,
}

/// How hungry the mold is: the one dial of the experiment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hunger {
    /// Starved: the least tube that joins every city.
    Lean,
    #[default]
    Fair,
    /// A feast: shortcuts everywhere.
    Greedy,
}

impl Hunger {
    /// The fluid a city sends to its partner on a step.
    pub fn appetite(self) -> f64 {
        match self {
            Hunger::Lean => 0.35,
            Hunger::Fair => 1.2,
            Hunger::Greedy => 4.0,
        }
    }
}

/// Whether a node is on the agar, or past the glass.
pub fn on_agar(node: &Node) -> bool {
    (node.x - SIDE * 0.5).powi(2) + (node.y - SIDE * 0.5).powi(2) <= AGAR * AGAR
}

pub struct Culture {
    pub mold: Mold,
    /// The cities that have a name, by their node.
    pub names: Vec<(usize, &'static str)>,
    /// The beats since the mold last grew from nothing.
    pub age: u32,
}

impl Culture {
    fn new() -> Culture {
        let mut culture = Culture {
            mold: Mold::new(SIDE, SIDE, SPACING, 2026),
            names: Vec::new(),
            age: 0,
        };
        culture.capitals();
        culture
    }

    /// Closes the plate: every node past the glass is a barrier.
    fn seal(&mut self) {
        for node in &mut self.mold.nodes {
            if !on_agar(node) {
                node.blocked = true;
            }
        }
    }

    fn regrow(&mut self) {
        self.mold.regrow();
        self.age = 0;
    }

    /// A washed plate: no oat and no salt.
    pub fn clear(&mut self) {
        self.mold.cities.clear();
        self.names.clear();
        for node in &mut self.mold.nodes {
            node.blocked = false;
        }
        self.seal();
        self.regrow();
    }

    /// The capitals of Brazil, each at its own latitude and longitude.
    pub fn capitals(&mut self) {
        self.clear();
        let side = 560.0;
        let edge = (SIDE - side) * 0.5;
        for (name, latitude, longitude) in CAPITALS {
            let x = edge + (longitude + 65.0) / 31.5 * side;
            let y = edge + (0.5 - latitude) / 31.5 * side;
            if let Some(node) = self.mold.nearest(x, y)
                && !self.mold.cities.contains(&node)
            {
                self.mold.cities.push(node);
                self.names.push((node, name));
            }
        }
        self.regrow();
    }

    /// Eleven flakes thrown by chance, none too near another.
    pub fn scatter(&mut self, mut seed: u64) {
        self.clear();
        let mut random = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        while self.mold.cities.len() < 11 {
            // a point of the disc, even over its area
            let (turn, reach) = (
                random() * std::f64::consts::TAU,
                random().sqrt() * (AGAR - 36.0),
            );
            let (x, y) = (
                SIDE * 0.5 + turn.cos() * reach,
                SIDE * 0.5 + turn.sin() * reach,
            );
            let far = self.mold.cities.iter().all(|city| {
                let node = self.mold.nodes[*city];
                (node.x - x).powi(2) + (node.y - y).powi(2) > 100.0 * 100.0
            });
            if let Some(node) = self.mold.nearest(x, y).filter(|_| far) {
                self.mold.cities.push(node);
            }
        }
        self.regrow();
    }

    /// How many grains of salt lie on the agar.
    pub fn salt(&self) -> usize {
        self.mold
            .nodes
            .iter()
            .filter(|node| node.blocked && on_agar(node))
            .count()
    }

    /// The nodes and the tubes of the agar.
    pub fn mesh(&self) -> (usize, usize) {
        let nodes = &self.mold.nodes;
        (
            nodes.iter().filter(|node| on_agar(node)).count(),
            self.mold
                .tubes
                .iter()
                .filter(|tube| on_agar(&nodes[tube.a]) && on_agar(&nodes[tube.b]))
                .count(),
        )
    }

    /// The hand on the plate, at a point in the plate's own units.
    /// `press` is the first touch of a stroke; the rest of the stroke
    /// only paints. `true` when the culture changed.
    pub fn hand(&mut self, tool: Tool, x: f64, y: f64, press: bool) -> bool {
        let changed = match tool {
            Tool::Oat if press => self.drop_oat(x, y),
            Tool::Oat => false,
            Tool::Salt => self.mold.paint(x, y, 22.0, true),
            Tool::Scraper => {
                let before = self.mold.cities.len();
                let nodes = &self.mold.nodes;
                self.mold.cities.retain(|city| {
                    (nodes[*city].x - x).powi(2) + (nodes[*city].y - y).powi(2) > 22.0 * 22.0
                });
                let scraped = self.mold.cities.len() != before;
                let lifted = self.mold.paint(x, y, 22.0, false);
                self.seal();
                scraped || lifted
            }
        };
        if changed {
            // a flake under new salt is gone, and its name with it
            let cities = &self.mold.cities;
            self.names.retain(|(city, _)| cities.contains(city));
            self.mold.spread(0.35);
        }
        changed
    }

    /// A flake goes where there was none. A press on a flake is no new
    /// flake.
    fn drop_oat(&mut self, x: f64, y: f64) -> bool {
        let taken = self.mold.cities.iter().any(|city| {
            let node = self.mold.nodes[*city];
            (node.x - x).powi(2) + (node.y - y).powi(2) < 16.0 * 16.0
        });
        if taken {
            return false;
        }
        match self.mold.nearest(x, y).filter(|node| {
            let node = self.mold.nodes[*node];
            (node.x - x).powi(2) + (node.y - y).powi(2) < (SPACING * 2.0).powi(2)
        }) {
            Some(node) => {
                self.mold.cities.push(node);
                true
            }
            // past the glass, or on salt: nothing to stand on
            None => false,
        }
    }
}

thread_local! {
    static CULTURE: RefCell<Culture> = RefCell::new(Culture::new());
    /// The beats left before the mold rests.
    static AWAKE_FOR: Cell<u32> = const { Cell::new(AWAKE) };
}

/// Reads the culture.
pub fn read<R>(f: impl FnOnce(&Culture) -> R) -> R {
    CULTURE.with(|culture| f(&culture.borrow()))
}

/// Changes the culture, and wakes the mold: a change is a touch.
pub fn change<R>(f: impl FnOnce(&mut Culture) -> R) -> R {
    AWAKE_FOR.with(|left| left.set(AWAKE));
    CULTURE.with(|culture| f(&mut culture.borrow_mut()))
}

/// One beat of the mold's life with this appetite. `false` when the mold
/// rests: nothing moved, and nothing is to be painted.
pub fn beat(appetite: f64) -> bool {
    let left = AWAKE_FOR.with(Cell::get);
    if left == 0 {
        return false;
    }
    AWAKE_FOR.with(|awake| awake.set(left - 1));
    CULTURE.with(|culture| {
        let culture = &mut *culture.borrow_mut();
        if (culture.mold.appetite - appetite).abs() > 1e-9 {
            // a new appetite is a new mold: it grows again from the start
            culture.mold.appetite = appetite;
            culture.regrow();
            AWAKE_FOR.with(|awake| awake.set(AWAKE));
        }
        culture.mold.step(0.16);
        culture.age += 1;
    });
    true
}
