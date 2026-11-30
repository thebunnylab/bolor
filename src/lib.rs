//! Bolor — let the mold decide the route.
//!
//! The page is a field and a panel. The field is alive: a slime mold
//! covers it, feels where the flux between the cities passes, and keeps
//! only the ways that are worth their length. The model is in [`mold`];
//! this file is the page, and the hand that drops cities and barriers
//! on the field.

#![forbid(unsafe_code)]

pub mod mold;

use std::cell::{Cell, RefCell};
use std::time::Duration;

use bunny_ui::prelude::*;

use mold::{Measure, Mold};

/// The field the mold lives on, in its own units. The page scales it to
/// the box it is given.
const WIDTH: f64 = 960.0;
const HEIGHT: f64 = 700.0;
const SPACING: f64 = 22.0;

/// How long the mold goes on after the last touch: a minute at 25 beats
/// a second. Then the page rests until the next touch.
const AWAKE: u32 = 1500;

const NIGHT: Color = Color::hex(0x0D1117);
const DUST: Color = Color::hex(0x1B222C);
const ROCK: Color = Color::hex(0x2B3442);
const OAT: Color = Color::hex(0xFF8A3D);
const INK: Color = Color::hex(0x1B2330);
const MUTED: Color = Color::hex(0x6B7686);
const PAPER: Color = Color::hex(0xF4F5F8);
const CARD: Color = Color::hex(0xFFFFFF);

/// The capitals the page opens with: name, latitude, longitude.
const CAPITALS: [(&str, f64, f64); 20] = [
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

/// The mold and the names of the cities that have one.
struct Scene {
    mold: Mold,
    names: Vec<(usize, &'static str)>,
}

impl Scene {
    fn new() -> Scene {
        let mut scene = Scene { mold: Mold::new(WIDTH, HEIGHT, SPACING, 2026), names: Vec::new() };
        scene.capitals();
        scene
    }

    fn clear(&mut self) {
        self.mold.cities.clear();
        self.names.clear();
        for node in &mut self.mold.nodes {
            node.blocked = false;
        }
    }

    /// The capitals of Brazil, each at its own latitude and longitude.
    fn capitals(&mut self) {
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

    /// Cities by chance, from the beat the visitor pressed on.
    fn scatter(&mut self, mut seed: u64) {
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

    /// A press with the city tool: a city goes where there was none, and
    /// a city that was pressed goes away.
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

fn wake() {
    AWAKE_FOR.with(|left| left.set(AWAKE));
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tool {
    City,
    Barrier,
    Eraser,
}

/// The field: it paints the mold and takes the hand.
struct Field {
    /// Moves when the mold moved: reading it in `paint` is what repaints
    /// the field, and nothing else of the page.
    beat: State<u64>,
    tool: State<Tool>,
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

impl CustomElement for Field {
    fn paint(&self, ctx: &PaintCtx, painter: &mut Painter) {
        let _ = self.beat.get();
        let size = ctx.size();
        painter.fill_rounded(Rect { origin: Point::ZERO, size }, NIGHT, 14.0);
        let fit = Fit::new(size);
        SCENE.with(|scene| {
            let scene = scene.borrow();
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
                let radius = width(tube.d);
                let color = vein(tube.d);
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
        let changed = SCENE.with(|scene| {
            let mut scene = scene.borrow_mut();
            match self.tool.get() {
                Tool::City if press => {
                    scene.toggle_city(x, y);
                    true
                }
                Tool::City => false,
                tool => {
                    let changed = scene.mold.paint(x, y, 26.0, tool == Tool::Barrier);
                    if changed {
                        let mold = &scene.mold;
                        let kept: Vec<(usize, &'static str)> = scene.names.iter().copied().filter(|(city, _)| mold.cities.contains(city)).collect();
                        scene.names = kept;
                        scene.mold.spread(0.35);
                    }
                    changed
                }
            }
        });
        if changed {
            wake();
            self.beat.update(|beat| *beat += 1);
        }
        Response::handled()
    }

    fn stable_measure(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        "field"
    }
}

/// `1.24` → `1,24`.
fn decimal(value: f64, places: usize) -> String {
    format!("{value:.places$}").replace('.', ",")
}

#[derive(Clone, Copy)]
struct Page {
    beat: State<u64>,
    tool: State<Tool>,
    appetite: State<f64>,
    measure: State<Measure>,
    cities: State<usize>,
}

impl Page {
    fn new() -> Page {
        Page {
            beat: State::new(0),
            tool: State::new(Tool::City),
            appetite: State::new(1.2),
            measure: State::new(Measure::default()),
            cities: State::new(CAPITALS.len()),
        }
    }

    /// After the page changed the scene: the mold wakes and the field
    /// repaints.
    fn touched(self) {
        wake();
        self.cities.set(SCENE.with(|scene| scene.borrow().mold.cities.len()));
        self.beat.update(|beat| *beat += 1);
    }

    /// The mold's life: twenty-five beats a second while it is awake.
    async fn live(self) {
        let mut beats = 0u64;
        loop {
            bunny_ui::task::sleep(Duration::from_millis(40)).await;
            let left = AWAKE_FOR.with(Cell::get);
            if left == 0 {
                continue;
            }
            AWAKE_FOR.with(|awake| awake.set(left - 1));
            let appetite = self.appetite.get();
            SCENE.with(|scene| {
                let mold = &mut scene.borrow_mut().mold;
                if (mold.appetite - appetite).abs() > 1e-9 {
                    mold.appetite = appetite;
                    mold.regrow();
                }
                mold.step(0.16);
            });
            self.beat.update(|beat| *beat += 1);
            beats += 1;
            if beats % 12 == 0 || left == 1 {
                let (measure, cities) = SCENE.with(|scene| {
                    let scene = scene.borrow();
                    (scene.mold.measure(), scene.mold.cities.len())
                });
                self.measure.set(measure);
                self.cities.set(cities);
            }
        }
    }

    fn card<V: View>(content: V) -> impl View {
        vstack!(content, hstack!(spacer())).spacing(0.0).alignment(HorizontalAlignment::Leading).padding_length(14.0).background_color(CARD).corner_radius(12.0)
    }

    fn fact(label: &str, value: String, note: &str) -> impl View + use<> {
        vstack!(
            text(label.to_string()).font(Font::Caption).foreground_color(MUTED),
            text(value).font(Font::Title).bold().foreground_color(INK),
            text(note.to_string()).font(Font::Caption).foreground_color(MUTED),
        )
        .spacing(1.0)
        .alignment(HorizontalAlignment::Leading)
    }

    fn panel(self) -> impl View {
        let measure = self.measure.get();
        let cities = self.cities.get();
        let hint = match self.tool.get() {
            Tool::City => "Clique no campo para pôr uma cidade. Clique numa cidade para tirar.",
            Tool::Barrier => "Arraste no campo para erguer uma serra ou abrir um lago. O bolor contorna.",
            Tool::Eraser => "Arraste sobre uma barreira para apagar.",
        };
        let range = SliderRange::new(0.2..=5.0).and_then(|range| range.with_step(0.1)).expect("a fifth to five is a range");
        let appetite = self.appetite.get();
        let character = if appetite < 0.7 {
            "Pouco apetite: rede fina, só o essencial."
        } else if appetite < 2.2 {
            "Equilíbrio: rede enxuta, com algumas voltas."
        } else {
            "Muito apetite: atalhos e rotas de sobra."
        };
        let (extent, detour, spare) = if cities < 2 {
            ("—".to_string(), "—".to_string(), "—".to_string())
        } else {
            (
                format!("{}×", decimal(measure.cost, 2)),
                measure.detour.map_or("—".to_string(), |detour| format!("+{}%", decimal((detour - 1.0) * 100.0, 0))),
                format!("{}%", decimal(measure.spare * 100.0, 0)),
            )
        };
        scroll(
            vstack!(
                vstack!(
                    text("Bolor").font(Font::LargeTitle).bold().foreground_color(INK),
                    text("Deixa o bolor decidir a rota.").font(Font::Callout).foreground_color(MUTED),
                )
                .spacing(2.0)
                .alignment(HorizontalAlignment::Leading),
                Self::card(
                    text(
                        "Cada ponto laranja é uma cidade. O bolor cobre o mapa, sente por onde o fluxo passa e engrossa só os caminhos que valem a pena. O resto morre. Ninguém planeja a rede."
                    )
                    .font(Font::Callout)
                    .foreground_color(INK)
                ),
                Self::card(
                    vstack!(
                        text("Sua mão").font(Font::Headline).foreground_color(INK),
                        segmented(self.tool.binding(), [(Tool::City, "Cidade"), (Tool::Barrier, "Barreira"), (Tool::Eraser, "Borracha")]),
                        text(hint).font(Font::Caption).foreground_color(MUTED),
                        hstack!(
                            button(text("Capitais"), move || {
                                SCENE.with(|scene| scene.borrow_mut().capitals());
                                self.touched();
                            }),
                            button(text("Sortear"), move || {
                                let seed = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(self.beat.get() + 1);
                                SCENE.with(|scene| scene.borrow_mut().scatter(seed));
                                self.touched();
                            }),
                            button(text("Limpar"), move || {
                                SCENE.with(|scene| scene.borrow_mut().clear());
                                self.touched();
                            }),
                        )
                        .spacing(8.0),
                    )
                    .spacing(10.0)
                    .alignment(HorizontalAlignment::Leading)
                ),
                Self::card(
                    vstack!(
                        text("Apetite do bolor").font(Font::Headline).foreground_color(INK),
                        slider(self.appetite.binding(), range),
                        hstack!(
                            text("rede barata").font(Font::Caption).foreground_color(MUTED),
                            spacer(),
                            text("rede robusta").font(Font::Caption).foreground_color(MUTED),
                        ),
                        text(character).font(Font::Caption).foreground_color(INK),
                    )
                    .spacing(8.0)
                    .alignment(HorizontalAlignment::Leading)
                ),
                Self::card(
                    vstack!(
                        text(format!("A rede agora · {cities} {}", if cities == 1 { "cidade" } else { "cidades" })).font(Font::Headline).foreground_color(INK),
                        Self::fact("Extensão", extent, "da menor árvore que liga as cidades"),
                        Self::fact("Desvio médio", detour, "sobre a linha reta, de cidade a cidade"),
                        Self::fact("Com rota alternativa", spare, "da rede pode ser cortada sem isolar ninguém"),
                    )
                    .spacing(12.0)
                    .alignment(HorizontalAlignment::Leading)
                ),
                text("Modelo: Tero et al., Rules for Biologically Inspired Adaptive Network Design, Science 327 (2010). O terreno é plano, salvo as barreiras que você pinta.")
                    .font(Font::Caption2)
                    .foreground_color(MUTED),
            )
            .spacing(12.0)
            .alignment(HorizontalAlignment::Leading)
            .padding_length(16.0),
        )
        .frame_width(360.0)
    }
}

impl Component for Page {
    fn body(self) -> impl View {
        hstack!(self.panel(), custom(Field { beat: self.beat, tool: self.tool }).padding_length(14.0))
            .spacing(0.0)
            .background_color(PAPER)
            .task(async move || self.live().await)
    }
}

/// The first view the app shows.
fn home() -> impl View {
    Page::new()
}

#[bunny_ui::preview]
fn home_preview() -> impl View {
    home()
}

// `app!` defines `run` — what `main` calls — and, on the web, the export
// the page boots.
#[allow(deprecated)]
mod start {
    bunny_ui::app!(super::home, bunny_ui::AppConfig::new().size(1240.0, 780.0));
}

pub use start::run;
