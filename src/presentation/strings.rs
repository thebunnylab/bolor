//! Every word the page says, in Portuguese and in English, and the way
//! each language writes a number.
//!
//! The code of the app is in English; a visitor reads their own
//! language. The two meet here and nowhere else. The words are a
//! `bunny_ui::catalog`: one key per word, one table per language, the
//! first table the source and the fallback. A view asks for a word by
//! its key, and a third language is a third column of the list below.

use bunny_ui::prelude::*;

use crate::application::culture::{Hunger, Tool};

/// The languages the page speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Portuguese,
    English,
}

impl Language {
    /// The language a reader asked their system for, of the two the page
    /// has: Portuguese, unless English comes first in their list.
    pub fn of(locale: &Locale) -> Language {
        match locale.pick(&["pt", "en"]) {
            Some(1) => Language::English,
            _ => Language::Portuguese,
        }
    }

    /// The BCP-47 tag of its table.
    pub fn tag(self) -> &'static str {
        match self {
            Language::Portuguese => "pt",
            Language::English => "en",
        }
    }

    /// The language the key on the page changes to.
    pub fn other(self) -> Language {
        match self {
            Language::Portuguese => Language::English,
            Language::English => Language::Portuguese,
        }
    }

    /// What the key shows: the short name of this language.
    pub fn code(self) -> &'static str {
        match self {
            Language::Portuguese => "PT",
            Language::English => "EN",
        }
    }
}

/// Writes the keys, and one table per language in the keys' order, from
/// one list: a word and its translation cannot come apart.
macro_rules! words {
    ($($key:ident => $portuguese:expr, $english:expr;)+) => {
        /// One word, or one line, of the page.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Word {
            $($key,)+
        }

        const COUNT: usize = [$(Word::$key,)+].len();

        impl catalog::Key for Word {
            const COUNT: usize = COUNT;

            fn index(self) -> usize {
                self as usize
            }
        }

        static WORDS: Catalog<Word, COUNT> = Catalog::new(&[
            catalog::Table { tag: "pt", entries: [$($portuguese,)+] },
            catalog::Table { tag: "en", entries: [$($english,)+] },
        ]);
    };
}

words! {
    // The masthead.
    Specimen => "ESPÉCIME Nº 07 · ", "SPECIMEN Nº 07 · ";
    Species => "Physarum polycephalum", "Physarum polycephalum";
    Event => "HACK BRASIL 2026 · TRILHA 07 · LOGÍSTICA & AUTOMAÇÃO", "HACK BRASIL 2026 · TRACK 07 · LOGISTICS & AUTOMATION";
    SpecimenShort => "ESPÉCIME Nº 07", "SPECIMEN Nº 07";

    // The name. Each line ends in a no-break space: the letters are set
    // tight, the text's box is narrower than its ink by one letter's
    // tightening, and without the room the last letter is cut.
    Wordmark => "bo\u{a0}\nlor\u{a0}", "bo\u{a0}\nlor\u{a0}";
    Name => "bolor\u{a0}", "bolor\u{a0}";

    // The story.
    Claim => "O melhor planejador de rotas não tem cérebro.", "The best route planner has no brain.";
    Pitch =>
        "Solte suas cidades na placa. O bolor cresce entre elas, engorda os caminhos que valem a pena e deixa o resto morrer de fome. O que sobra é a sua malha.",
        "Drop your cities on the plate. The mold grows between them, fattens the paths worth keeping and lets the rest starve. What is left is your network.";
    Sticker => "nenhum neurônio\nfoi usado nesta\nrota.", "no neurons\nwere used on\nthis route.";
    StickerShort => "nenhum neurônio\nfoi usado nesta rota.", "no neurons were\nused on this route.";
    Origin =>
        "Em 2010, com flocos de aveia num mapa, ele redesenhou a ferrovia de Tóquio. Tão boa quanto a de verdade. Agora é o seu mapa.\n\nTero et al., ",
        "In 2010, with oat flakes on a map, it redesigned Tokyo's railway. As good as the real one. Now it is your map.\n\nTero et al., ";
    Journal => "Science", "Science";
    Citation => " 327, 439–442 (2010).", " 327, 439–442 (2010).";
    // The key that opens the story on a phone, open and closed.
    AboutOpen => "×", "×";
    AboutClosed => "i", "i";

    // The plate.
    PlateName => "PLACA 01 · BRASIL", "PLATE 01 · BRAZIL";
    PlateShort => "PLACA 01", "PLATE 01";
    Serverless => "roda no seu aparelho, sem servidor", "runs on your device, no server";
    NoOat => "sem aveia", "no oat";
    OneFlake => "1 floco", "1 flake";
    Flakes => "{count} flocos", "{count} flakes";
    NoSalt => "sem sal", "no salt";
    OneGrain => "1 grão de sal", "1 grain of salt";
    Grains => "{count} grãos de sal", "{count} grains of salt";
    SaltShort => "{count} sal", "{count} salt";
    Clock => "crescendo há {time}", "growing for {time}";
    Mesh => "{nodes} nós · {tubes} tubos", "{nodes} nodes · {tubes} tubes";

    // The bench.
    InYourHand => "NA SUA MÃO", "IN YOUR HAND";
    Hunger => "FOME DO BOLOR", "THE MOLD'S HUNGER";
    HungerShort => "FOME", "HUNGER";
    Readings => "LEITURA DA PLACA", "PLATE READINGS";
    LoadCapitals => "Carregar capitais", "Load capitals";
    LoadCapitalsShort => "Capitais", "Capitals";
    ThrowOats => "Jogar aveia", "Throw oats";
    WashPlate => "Lavar a placa", "Wash the plate";
    WashPlateShort => "Lavar placa", "Wash plate";

    // The readings: a name, and what it is measured against.
    TubeSpent => "Tubo gasto", "Tube spent";
    TubeSpentNote => "comparado com o mínimo possível em linha reta", "against the least possible, in straight lines";
    ExtraTrip => "Volta extra", "Extra trip";
    ExtraTripNote => "quanto a viagem é mais longa que a linha reta", "how much longer the trip is than the straight line";
    SurvivesCut => "Aguenta corte", "Survives cuts";
    SurvivesCutNote => "da rede pode cair sem ilhar nenhuma cidade", "of the network can fall and strand no city";
    // A reading the plate cannot give yet.
    Nothing => "—", "—";

    // The hand: a tool's name, what it makes, and what to do with it.
    Oat => "Aveia", "Oat";
    OatMakes => "vira cidade", "makes a city";
    OatHint => "Clique e solte um floco. É comida: o bolor vai atrás.", "Click and drop a flake. It is food: the mold goes after it.";
    Salt => "Sal", "Salt";
    SaltMakes => "vira barreira", "makes a barrier";
    SaltHint =>
        "Arraste pra salgar o terreno. Serra, rio, área proibida: ele odeia sal e dá a volta.",
        "Drag to salt the ground. A ridge, a river, a no-go area: it hates salt and goes around.";
    Scraper => "Raspa", "Wipe";
    ScraperMakes => "apaga", "erases";
    ScraperHint =>
        "Passe por cima pra raspar aveia ou sal. A rede se reorganiza sozinha.",
        "Sweep over oat or salt to wipe it off. The network rearranges itself.";

    // The hunger: its name, and what it makes of the mold.
    Lean => "Magra", "Lean";
    LeanMood =>
        "Faminto e pão-duro: liga todo mundo com o mínimo de tubo. Caiu um trecho, alguém fica ilhado.",
        "Starving and stingy: it joins everyone with the least tube. Lose one stretch and someone is stranded.";
    Fair => "Média", "Fair";
    FairMood => "Já sobra energia pra uns atalhos e as primeiras rotas de reserva.", "Enough energy now for a few shortcuts and the first spare routes.";
    Greedy => "Gulosa", "Greedy";
    GreedyMood =>
        "Banquete. Atalho pra todo lado: mais tubo, viagem mais curta, e nenhum corte isola ninguém.",
        "A feast. Shortcuts everywhere: more tube, shorter trips, and no single cut strands anyone.";

    // How the language writes a number: the mark before the decimals,
    // and the mark between the thousands.
    DecimalMark => ",", ".";
    ThousandsMark => ".", ",";
}

/// The page's words in one language.
#[derive(Clone, Copy)]
pub struct Speech {
    strings: Strings<Word, COUNT>,
}

/// The words of a language.
pub fn of(language: Language) -> Speech {
    Speech {
        strings: WORDS.pick(&Locale::new(language.tag())),
    }
}

impl Speech {
    pub fn get(self, word: Word) -> &'static str {
        self.strings.get(word)
    }

    /// A tool's name, and what it makes.
    pub fn tool(self, tool: Tool) -> (&'static str, &'static str) {
        match tool {
            Tool::Oat => (self.get(Word::Oat), self.get(Word::OatMakes)),
            Tool::Salt => (self.get(Word::Salt), self.get(Word::SaltMakes)),
            Tool::Scraper => (self.get(Word::Scraper), self.get(Word::ScraperMakes)),
        }
    }

    /// What the tool in hand does, said to the visitor.
    pub fn hint(self, tool: Tool) -> &'static str {
        self.get(match tool {
            Tool::Oat => Word::OatHint,
            Tool::Salt => Word::SaltHint,
            Tool::Scraper => Word::ScraperHint,
        })
    }

    /// A hunger's name.
    pub fn hunger(self, hunger: Hunger) -> &'static str {
        self.get(match hunger {
            Hunger::Lean => Word::Lean,
            Hunger::Fair => Word::Fair,
            Hunger::Greedy => Word::Greedy,
        })
    }

    /// What a hunger makes of the mold.
    pub fn mood(self, hunger: Hunger) -> &'static str {
        self.get(match hunger {
            Hunger::Lean => Word::LeanMood,
            Hunger::Fair => Word::FairMood,
            Hunger::Greedy => Word::GreedyMood,
        })
    }

    /// The second line of the plate's label: `20 flocos · sem sal`.
    pub fn contents(self, cities: usize, salt: usize) -> String {
        let oat = match cities {
            0 => self.get(Word::NoOat).to_owned(),
            1 => self.get(Word::OneFlake).to_owned(),
            cities => catalog::fill(
                self.get(Word::Flakes),
                &[("count", &self.thousands(cities))],
            ),
        };
        let salt = match salt {
            0 => self.get(Word::NoSalt).to_owned(),
            1 => self.get(Word::OneGrain).to_owned(),
            salt => catalog::fill(self.get(Word::Grains), &[("count", &self.thousands(salt))]),
        };
        format!("{oat} · {salt}")
    }

    /// The same, in the room a phone has: `20 flocos · 12 sal`.
    pub fn contents_short(self, cities: usize, salt: usize) -> String {
        let oat = match cities {
            1 => self.get(Word::OneFlake).to_owned(),
            cities => catalog::fill(
                self.get(Word::Flakes),
                &[("count", &self.thousands(cities))],
            ),
        };
        format!(
            "{oat} · {}",
            catalog::fill(
                self.get(Word::SaltShort),
                &[("count", &self.thousands(salt))]
            )
        )
    }

    /// How long the mold has grown: `crescendo há 0:42`.
    pub fn clock(self, seconds: u32) -> String {
        catalog::fill(
            self.get(Word::Clock),
            &[("time", &format!("{}:{:02}", seconds / 60, seconds % 60))],
        )
    }

    /// The size of the mesh: `1.118 nós · 3.232 tubos`.
    pub fn mesh(self, nodes: usize, tubes: usize) -> String {
        catalog::fill(
            self.get(Word::Mesh),
            &[
                ("nodes", &self.thousands(nodes)),
                ("tubes", &self.thousands(tubes)),
            ],
        )
    }

    /// A ratio: `1.24` is `1,24×` in Portuguese and `1.24×` in English.
    pub fn times(self, ratio: f64) -> String {
        format!("{}×", self.decimal(ratio, 2))
    }

    /// A share: `0.38` → `38%`.
    pub fn share(self, part: f64) -> String {
        format!("{}%", self.decimal(part * 100.0, 0))
    }

    /// A number with the language's mark before its decimals.
    fn decimal(self, value: f64, places: usize) -> String {
        format!("{value:.places$}").replace('.', self.get(Word::DecimalMark))
    }

    /// A count with the language's mark between its thousands.
    fn thousands(self, value: usize) -> String {
        if value >= 1000 {
            format!(
                "{}{}{:03}",
                self.thousands(value / 1000),
                self.get(Word::ThousandsMark),
                value % 1000
            )
        } else {
            value.to_string()
        }
    }
}

#[cfg(test)]
#[path = "strings_tests.rs"]
mod tests;
