//! The bench's view model: what the page shows of the mold, and what a
//! visitor can ask of it.
//!
//! `#[observable]` makes the struct a handle the views share. A method
//! reads and assigns its fields as plain Rust, and a view that shows one
//! field does not run when another changes: the plate repaints on every
//! beat, and the readings of the panel only when a survey moved them.

use bunny_ui::prelude::*;

use super::strings::{self, Language, Word};
use crate::application::culture::{self, BEATS, CAPITALS, Hunger, Tool};
use crate::application::mold::Measure;

/// Which page the window has room for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Layout {
    /// Before the first frame said how wide the window is.
    #[default]
    Unknown,
    /// The bench: three columns, the plate between them.
    Desk,
    /// One column, the plate as wide as the screen.
    Phone,
}

impl Layout {
    /// The bench needs this much: two columns of words and a plate worth
    /// looking at.
    pub const DESK: f64 = 1100.0;

    /// The widest the one column grows on a window between the two.
    pub const COLUMN: f64 = 520.0;

    pub fn of(width: f64) -> Layout {
        if width >= Layout::DESK {
            Layout::Desk
        } else {
            Layout::Phone
        }
    }

    /// The side of the plate in the one column of a window this wide.
    pub fn plate(width: f64) -> f64 {
        (width.min(Layout::COLUMN) - 32.0).max(200.0)
    }
}

#[observable]
pub struct BenchViewModel {
    /// The language the page speaks.
    pub language: Language,
    /// Which page the window has room for.
    pub layout: Layout,
    /// The side of the plate on a phone, in points.
    pub side: f64,
    /// On a phone, whether the story is open.
    pub about: bool,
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
impl BenchViewModel {
    /// The bench as it opens, in the reader's language.
    pub fn new(language: Language) -> Self {
        let (nodes, tubes) = culture::read(|culture| culture.mesh());
        Self {
            language,
            layout: Layout::Unknown,
            side: 0.0,
            about: false,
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
        self.cities = culture::change(|culture| {
            culture.capitals();
            culture.mold.cities.len()
        });
        self.salt = 0;
        self.age = 0;
        self.pulse.add(1);
    }

    /// Oat thrown by chance. The pulse is the seed, so each throw lands
    /// another way.
    pub fn scatter(&mut self) {
        let seed = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(self.pulse.get() + 1);
        self.cities = culture::change(|culture| {
            culture.scatter(seed);
            culture.mold.cities.len()
        });
        self.salt = 0;
        self.age = 0;
        self.pulse.add(1);
    }

    /// A washed plate.
    pub fn clear(&mut self) {
        culture::change(|culture| culture.clear());
        self.cities = 0;
        self.salt = 0;
        self.age = 0;
        self.pulse.add(1);
    }

    /// The hand on the plate: a press or the rest of a stroke, at a
    /// point in the plate's own units.
    pub fn hand(&mut self, x: f64, y: f64, press: bool) {
        let tool = self.tool;
        let counts = culture::change(|culture| {
            culture
                .hand(tool, x, y, press)
                .then(|| (culture.mold.cities.len(), culture.salt()))
        });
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
        culture::change(|_| ());
    }

    /// One beat of the mold's life. `false` when the mold rests.
    pub fn live(&mut self) -> bool {
        let moved = culture::beat(self.hunger.appetite());
        if moved {
            self.pulse.add(1);
        }
        moved
    }

    /// Reads the plate again: the network, the counts and the clock.
    pub fn survey(&mut self) {
        let (measure, cities, salt, age) = culture::read(|culture| {
            (
                culture.mold.measure(),
                culture.mold.cities.len(),
                culture.salt(),
                culture.age / BEATS,
            )
        });
        self.measure = measure;
        self.cities = cities;
        self.salt = salt;
        self.age = age;
    }

    /// What the tool in hand does, said to the visitor.
    pub fn hint(&self) -> String {
        strings::of(self.language).hint(self.tool).to_owned()
    }

    /// What this hunger makes of the mold.
    pub fn mood(&self) -> String {
        strings::of(self.language).mood(self.hunger).to_owned()
    }

    /// The second line of the plate's label.
    pub fn contents(&self) -> String {
        strings::of(self.language).contents(self.cities, self.salt)
    }

    /// The same, in the room a phone has.
    pub fn contents_short(&self) -> String {
        strings::of(self.language).contents_short(self.cities, self.salt)
    }

    /// The page changes to its other language.
    pub fn speak(&mut self) {
        self.language = self.language.other();
    }

    /// Opens or closes the story.
    pub fn tell(&mut self) {
        self.about = !self.about;
    }

    /// How long the mold has grown.
    pub fn clock(&self) -> String {
        strings::of(self.language).clock(self.age)
    }

    /// The size of the mesh.
    pub fn mesh(&self) -> String {
        strings::of(self.language).mesh(self.nodes, self.tubes)
    }

    /// The network's length over the shortest tree's.
    pub fn tube(&self) -> String {
        let words = strings::of(self.language);
        if self.cities >= 2 && self.measure.length > 0.0 {
            words.times(self.measure.cost)
        } else {
            words.get(Word::Nothing).to_owned()
        }
    }

    /// The mean way between two cities over the straight line.
    pub fn detour(&self) -> String {
        let words = strings::of(self.language);
        match self.measure.detour {
            Some(detour) if self.cities >= 2 => words.times(detour),
            _ => words.get(Word::Nothing).to_owned(),
        }
    }

    /// The share of the network that can fall and leave no city alone.
    pub fn spare(&self) -> String {
        let words = strings::of(self.language);
        if self.cities >= 2 && self.measure.length > 0.0 {
            words.share(self.measure.spare)
        } else {
            words.get(Word::Nothing).to_owned()
        }
    }
}
