//! The view model: what the page shows of the mold, and what a visitor
//! can ask of it.
//!
//! `#[observable]` makes the struct a handle the views share. A method
//! reads and assigns its fields as plain Rust, and a view that shows one
//! field does not run when another changes: the plate repaints on every
//! beat, and the readings of the panel only when a survey moved them.

use bunny_ui::prelude::*;

use crate::mold::Measure;
use crate::scene::{self, BEATS, CAPITALS, Tool};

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

#[observable]
pub struct BolorModel {
    /// What the hand holds over the plate.
    pub tool: Tool,
    pub hunger: Hunger,
    /// The network as the last survey found it.
    pub measure: Measure,
    /// How many oat flakes the plate holds.
    pub cities: usize,
    /// How many grains of salt.
    pub salt: usize,
    /// The whole seconds the mold has grown since it last began.
    pub age: u32,
    /// The nodes and the tubes of the agar.
    pub nodes: usize,
    pub tubes: usize,
    /// Moves when the mold moved. The plate reads it when it paints, and
    /// that is what repaints the plate — and nothing else of the page. It
    /// is a `State` of its own: a box that paints follows a `State` it
    /// read, beat after beat, with no body in between.
    pub pulse: State<u64>,
}

#[observable]
impl BolorModel {
    pub fn new() -> Self {
        let (nodes, tubes) = scene::read(|scene| scene.mesh());
        Self {
            tool: Tool::Oat,
            hunger: Hunger::Fair,
            measure: Measure::default(),
            cities: CAPITALS.len(),
            salt: 0,
            age: 0,
            nodes,
            tubes,
            pulse: State::new(0),
        }
    }

    /// The capitals of Brazil on the plate.
    pub fn capitals(&mut self) {
        self.cities = scene::change(|scene| {
            scene.capitals();
            scene.mold.cities.len()
        });
        self.salt = 0;
        self.age = 0;
        self.pulse.add(1);
    }

    /// Oat thrown by chance. The pulse is the seed, so each throw lands
    /// another way.
    pub fn scatter(&mut self) {
        let seed = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(self.pulse.get() + 1);
        self.cities = scene::change(|scene| {
            scene.scatter(seed);
            scene.mold.cities.len()
        });
        self.salt = 0;
        self.age = 0;
        self.pulse.add(1);
    }

    /// A washed plate.
    pub fn clear(&mut self) {
        scene::change(|scene| scene.clear());
        self.cities = 0;
        self.salt = 0;
        self.age = 0;
        self.pulse.add(1);
    }

    /// The hand on the plate: a press or the rest of a stroke, at a
    /// point in the plate's own units.
    pub fn hand(&mut self, x: f64, y: f64, press: bool) {
        let tool = self.tool;
        let counts = scene::change(|scene| scene.hand(tool, x, y, press).then(|| (scene.mold.cities.len(), scene.salt())));
        if let Some((cities, salt)) = counts {
            self.cities = cities;
            self.salt = salt;
            self.pulse.add(1);
        }
    }

    /// A new hunger. The mold wakes, and grows again from nothing.
    pub fn feed(&mut self, hunger: Hunger) {
        self.hunger = hunger;
        self.age = 0;
        scene::change(|_| ());
    }

    /// One beat of the mold's life. `false` when the mold rests.
    pub fn live(&mut self) -> bool {
        let moved = scene::beat(self.hunger.appetite());
        if moved {
            self.pulse.add(1);
        }
        moved
    }

    /// Reads the plate again: the network, the counts and the clock.
    pub fn survey(&mut self) {
        let (measure, cities, salt, age) =
            scene::read(|scene| (scene.mold.measure(), scene.mold.cities.len(), scene.salt(), scene.age / BEATS));
        self.measure = measure;
        self.cities = cities;
        self.salt = salt;
        self.age = age;
    }

    /// What the tool in hand does, said to the visitor.
    pub fn hint(&self) -> String {
        match self.tool {
            Tool::Oat => "Clique e solte um floco. É comida: o bolor vai atrás.",
            Tool::Salt => "Arraste pra salgar o terreno. Serra, rio, área proibida: ele odeia sal e dá a volta.",
            Tool::Scraper => "Passe por cima pra raspar aveia ou sal. A rede se reorganiza sozinha.",
        }
        .to_owned()
    }

    /// What this hunger makes of the mold.
    pub fn mood(&self) -> String {
        match self.hunger {
            Hunger::Lean => "Faminto e pão-duro: liga todo mundo com o mínimo de tubo. Caiu um trecho, alguém fica ilhado.",
            Hunger::Fair => "Já sobra energia pra uns atalhos e as primeiras rotas de reserva.",
            Hunger::Greedy => "Banquete. Atalho pra todo lado: mais tubo, viagem mais curta, e nenhum corte isola ninguém.",
        }
        .to_owned()
    }

    /// The second line of the plate's label: `20 flocos · sem sal`.
    pub fn contents(&self) -> String {
        let oat = match self.cities {
            0 => "sem aveia".to_owned(),
            1 => "1 floco".to_owned(),
            cities => format!("{cities} flocos"),
        };
        let salt = match self.salt {
            0 => "sem sal".to_owned(),
            1 => "1 grão de sal".to_owned(),
            salt => format!("{} grãos de sal", thousands(salt)),
        };
        format!("{oat} · {salt}")
    }

    /// `crescendo há 0:42`.
    pub fn clock(&self) -> String {
        format!("crescendo há {}:{:02}", self.age / 60, self.age % 60)
    }

    /// `1.313 nós · 3.870 tubos`.
    pub fn mesh(&self) -> String {
        format!("{} nós · {} tubos", thousands(self.nodes), thousands(self.tubes))
    }

    /// The network's length over the shortest tree's: `1,24×`.
    pub fn tube(&self) -> String {
        if self.cities < 2 { "—".to_owned() } else { format!("{}×", decimal(self.measure.cost, 2)) }
    }

    /// The mean way between two cities over the straight line: `1,09×`.
    pub fn detour(&self) -> String {
        match self.measure.detour {
            Some(detour) if self.cities >= 2 => format!("{}×", decimal(detour, 2)),
            _ => "—".to_owned(),
        }
    }

    /// The share of the network that can fall and leave no city alone:
    /// `38%`.
    pub fn spare(&self) -> String {
        if self.cities < 2 { "—".to_owned() } else { format!("{}%", decimal(self.measure.spare * 100.0, 0)) }
    }
}

/// `1.24` → `1,24`.
fn decimal(value: f64, places: usize) -> String {
    format!("{value:.places$}").replace('.', ",")
}

/// `1313` → `1.313`.
fn thousands(value: usize) -> String {
    if value >= 1000 { format!("{}.{:03}", value / 1000, value % 1000) } else { value.to_string() }
}
