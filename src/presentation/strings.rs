//! Every word the page says, in Portuguese, and the way it writes a
//! number.
//!
//! The code of the app is in English; a visitor reads Portuguese. The
//! two meet here and nowhere else: a view asks for a string by its
//! English name, and a new language is a second file like this one.

use crate::application::culture::{Hunger, Tool};

// The masthead.
pub const SPECIMEN: &str = "ESPÉCIME Nº 07 · ";
pub const SPECIES: &str = "Physarum polycephalum";
pub const EVENT: &str = "HACK BRASIL 2026 · TRILHA 07 · LOGÍSTICA & AUTOMAÇÃO";
/// On a phone the masthead is the name and this.
pub const SPECIMEN_SHORT: &str = "ESPÉCIME Nº 07";
/// The name on one line, with the same room after its last letter.
pub const NAME: &str = "bolor\u{a0}";
/// The key that opens the story on a phone, open and closed.
pub const ABOUT: (&str, &str) = ("×", "i");

// The story, on the left.
/// The name, on two lines. Each line ends in a no-break space: the
/// letters are set tight, the text's box is narrower than its ink by one
/// letter's tightening, and without the room the last letter is cut.
pub const WORDMARK: &str = "bo\u{a0}\nlor\u{a0}";
pub const CLAIM: &str = "O melhor planejador de rotas não tem cérebro.";
pub const PITCH: &str =
    "Solte suas cidades na placa. O bolor cresce entre elas, engorda os caminhos que valem a pena e deixa o resto morrer de fome. O que sobra é a sua malha.";
pub const STICKER: &str = "nenhum neurônio\nfoi usado nesta\nrota.";
pub const STICKER_SHORT: &str = "nenhum neurônio\nfoi usado nesta rota.";
pub const ORIGIN: &str =
    "Em 2010, com flocos de aveia num mapa, ele redesenhou a ferrovia de Tóquio. Tão boa quanto a de verdade. Agora é o seu mapa.\n\nTero et al., ";
pub const JOURNAL: &str = "Science";
pub const CITATION: &str = " 327, 439–442 (2010).";

// The plate.
pub const PLATE_NAME: &str = "PLACA 01 · BRASIL";
pub const PLATE_SHORT: &str = "PLACA 01";
pub const SERVERLESS: &str = "roda no seu aparelho, sem servidor";

// The bench, on the right.
pub const IN_YOUR_HAND: &str = "NA SUA MÃO";
pub const HUNGER: &str = "FOME DO BOLOR";
pub const HUNGER_SHORT: &str = "FOME";
pub const READINGS: &str = "LEITURA DA PLACA";
pub const LOAD_CAPITALS: &str = "Carregar capitais";
pub const THROW_OATS: &str = "Jogar aveia";
pub const WASH_PLATE: &str = "Lavar a placa";
pub const LOAD_CAPITALS_SHORT: &str = "Capitais";
pub const WASH_PLATE_SHORT: &str = "Lavar placa";

/// A reading's name, and what it is measured against.
pub const TUBE_SPENT: (&str, &str) = ("Tubo gasto", "comparado com o mínimo possível em linha reta");
pub const EXTRA_TRIP: (&str, &str) = ("Volta extra", "quanto a viagem é mais longa que a linha reta");
pub const SURVIVES_CUT: (&str, &str) = ("Aguenta corte", "da rede pode cair sem ilhar nenhuma cidade");

/// A reading the plate cannot give yet.
pub const NONE: &str = "—";

/// A tool's name, and what it makes.
pub fn tool(tool: Tool) -> (&'static str, &'static str) {
    match tool {
        Tool::Oat => ("Aveia", "vira cidade"),
        Tool::Salt => ("Sal", "vira barreira"),
        Tool::Scraper => ("Raspa", "apaga"),
    }
}

/// What the tool in hand does, said to the visitor.
pub fn hint(tool: Tool) -> &'static str {
    match tool {
        Tool::Oat => "Clique e solte um floco. É comida: o bolor vai atrás.",
        Tool::Salt => "Arraste pra salgar o terreno. Serra, rio, área proibida: ele odeia sal e dá a volta.",
        Tool::Scraper => "Passe por cima pra raspar aveia ou sal. A rede se reorganiza sozinha.",
    }
}

/// A hunger's name.
pub fn hunger(hunger: Hunger) -> &'static str {
    match hunger {
        Hunger::Lean => "Magra",
        Hunger::Fair => "Média",
        Hunger::Greedy => "Gulosa",
    }
}

/// What a hunger makes of the mold.
pub fn mood(hunger: Hunger) -> &'static str {
    match hunger {
        Hunger::Lean => "Faminto e pão-duro: liga todo mundo com o mínimo de tubo. Caiu um trecho, alguém fica ilhado.",
        Hunger::Fair => "Já sobra energia pra uns atalhos e as primeiras rotas de reserva.",
        Hunger::Greedy => "Banquete. Atalho pra todo lado: mais tubo, viagem mais curta, e nenhum corte isola ninguém.",
    }
}

/// The second line of the plate's label: `20 flocos · sem sal`.
pub fn contents(cities: usize, salt: usize) -> String {
    let oat = match cities {
        0 => "sem aveia".to_owned(),
        1 => "1 floco".to_owned(),
        cities => format!("{} flocos", thousands(cities)),
    };
    let salt = match salt {
        0 => "sem sal".to_owned(),
        1 => "1 grão de sal".to_owned(),
        salt => format!("{} grãos de sal", thousands(salt)),
    };
    format!("{oat} · {salt}")
}

/// The label's second line on a phone: `20 flocos · 12 sal`.
pub fn contents_short(cities: usize, salt: usize) -> String {
    let oat = if cities == 1 { "1 floco".to_owned() } else { format!("{} flocos", thousands(cities)) };
    format!("{oat} · {} sal", thousands(salt))
}

/// How long the mold has grown: `crescendo há 0:42`.
pub fn clock(seconds: u32) -> String {
    format!("crescendo há {}:{:02}", seconds / 60, seconds % 60)
}

/// The size of the mesh: `1.118 nós · 3.232 tubos`.
pub fn mesh(nodes: usize, tubes: usize) -> String {
    format!("{} nós · {} tubos", thousands(nodes), thousands(tubes))
}

/// A ratio: `1.24` → `1,24×`.
pub fn times(ratio: f64) -> String {
    format!("{}×", decimal(ratio, 2))
}

/// A share: `0.38` → `38%`.
pub fn share(part: f64) -> String {
    format!("{}%", decimal(part * 100.0, 0))
}

/// A number with a comma for its decimals: `1.24` → `1,24`.
fn decimal(value: f64, places: usize) -> String {
    format!("{value:.places$}").replace('.', ",")
}

/// A count with a point for its thousands: `1313` → `1.313`.
fn thousands(value: usize) -> String {
    if value >= 1000 { format!("{}.{:03}", thousands(value / 1000), value % 1000) } else { value.to_string() }
}

#[cfg(test)]
#[path = "strings_tests.rs"]
mod tests;
