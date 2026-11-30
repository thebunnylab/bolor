//! The view model: what the page shows of the mold, and what a visitor
//! can ask of it.
//!
//! `#[observable]` makes the struct a handle the views share. A method
//! reads and assigns its fields as plain Rust, and a view that shows one
//! field does not run when another changes: the field repaints on every
//! beat, and the figures of the panel only when a survey moved them.

use bunny_ui::prelude::*;

use crate::mold::Measure;
use crate::scene::{self, CAPITALS, Tool};

#[observable]
pub struct BolorModel {
    /// What the hand does on the field.
    pub tool: Tool,
    /// The fluid a city sends to its partner on a step.
    pub appetite: f64,
    /// The network as the last survey found it.
    pub measure: Measure,
    /// How many cities the field holds.
    pub cities: usize,
    /// Moves when the mold moved. The field reads it when it paints, and
    /// that is what repaints the field — and nothing else of the page. It
    /// is a `State` of its own: a box that paints follows a `State` it
    /// read, beat after beat, with no body in between.
    pub pulse: State<u64>,
}

#[observable]
impl BolorModel {
    pub fn new() -> Self {
        Self { tool: Tool::City, appetite: 1.2, measure: Measure::default(), cities: CAPITALS.len(), pulse: State::new(0) }
    }

    /// The capitals of Brazil on the field.
    pub fn capitals(&mut self) {
        self.cities = scene::change(|scene| {
            scene.capitals();
            scene.mold.cities.len()
        });
        self.pulse.add(1);
    }

    /// Cities by chance. The pulse is the seed, so each press gives
    /// another set.
    pub fn scatter(&mut self) {
        let seed = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(self.pulse.get() + 1);
        self.cities = scene::change(|scene| {
            scene.scatter(seed);
            scene.mold.cities.len()
        });
        self.pulse.add(1);
    }

    /// An empty field.
    pub fn clear(&mut self) {
        scene::change(|scene| scene.clear());
        self.cities = 0;
        self.pulse.add(1);
    }

    /// The hand on the field: a press or the rest of a stroke, at a
    /// point in the field's own units.
    pub fn hand(&mut self, x: f64, y: f64, press: bool) {
        let tool = self.tool;
        let cities = scene::change(|scene| scene.hand(tool, x, y, press).then(|| scene.mold.cities.len()));
        if let Some(cities) = cities {
            self.cities = cities;
            self.pulse.add(1);
        }
    }

    /// One beat of the mold's life. `false` when the mold rests.
    pub fn live(&mut self) -> bool {
        let moved = scene::beat(self.appetite);
        if moved {
            self.pulse.add(1);
        }
        moved
    }

    /// Measures the network again.
    pub fn survey(&mut self) {
        let (measure, cities) = scene::read(|scene| (scene.mold.measure(), scene.mold.cities.len()));
        self.measure = measure;
        self.cities = cities;
    }

    /// What the tool in hand does, said to the visitor.
    pub fn hint(&self) -> String {
        match self.tool {
            Tool::City => "Clique no campo para pôr uma cidade. Clique numa cidade para tirar.",
            Tool::Barrier => "Arraste no campo para erguer uma serra ou abrir um lago. O bolor contorna.",
            Tool::Eraser => "Arraste sobre uma barreira para apagar.",
        }
        .to_owned()
    }

    /// What this appetite makes of the mold.
    pub fn character(&self) -> String {
        if self.appetite < 0.7 {
            "Pouco apetite: rede fina, só o essencial."
        } else if self.appetite < 2.2 {
            "Equilíbrio: rede enxuta, com algumas voltas."
        } else {
            "Muito apetite: atalhos e rotas de sobra."
        }
        .to_owned()
    }

    pub fn heading(&self) -> String {
        format!("A rede agora · {} {}", self.cities, if self.cities == 1 { "cidade" } else { "cidades" })
    }

    /// The network's length over the shortest tree's: `1,24×`.
    pub fn extent(&self) -> String {
        if self.cities < 2 { "—".to_owned() } else { format!("{}×", decimal(self.measure.cost, 2)) }
    }

    /// The mean way between two cities over the straight line: `+9%`.
    pub fn detour(&self) -> String {
        match self.measure.detour {
            Some(detour) if self.cities >= 2 => format!("+{}%", decimal((detour - 1.0) * 100.0, 0)),
            _ => "—".to_owned(),
        }
    }

    /// The share of the network that has another way around: `38%`.
    pub fn spare(&self) -> String {
        if self.cities < 2 { "—".to_owned() } else { format!("{}%", decimal(self.measure.spare * 100.0, 0)) }
    }
}

/// `1.24` → `1,24`.
fn decimal(value: f64, places: usize) -> String {
    format!("{value:.places$}").replace('.', ",")
}
