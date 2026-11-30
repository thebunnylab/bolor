//! The page's components.
//!
//! The look is `design/DESIGN.md`: a lab bench, not a logistics panel.
//! The styles of every piece came out of `bunny import html` run on the
//! design's page (`design/page.html`); this file gives those pieces
//! their names, their layout in three columns, and their life.
//!
//! Each component is a struct with a body, and `#[derive(Component)]`
//! writes the function that makes it and one method for each field:
//! `reading().name("Tubo gasto").amount("1,19×")`. Each takes the view
//! model and reads the fields it shows, so a change to one field runs
//! the body of the component that shows it, and no other.

use std::time::Duration;

use bunny_ui::prelude::*;

use crate::field::Culture;
use crate::model::{BolorModel, Hunger};
use crate::scene::Tool;

const AGAR: Color = Color::hex(0x0B0F0A);
const PANEL: Color = Color::hex(0x161E14);
const LINE: Color = Color::hex(0x2A3326);
const LINE_2: Color = Color::hex(0x3B4734);
const CREAM: Color = Color::hex(0xEFE6CC);
const SOFT: Color = Color::hex(0xB9C0AC);
const MUTED: Color = Color::hex(0x9AA48E);
const MOLD: Color = Color::hex(0xF5D90A);

const SANS: &str = "Bricolage Grotesque";
const MONO: &str = "JetBrains Mono";

/// As wide as its lane, as tall as its content.
const WIDE: (f64, f64) = (f64::INFINITY, f64::MAX);

/// A hairline across the lane.
fn rule() -> impl View {
    spacer().frame_height(1.0).background_color(LINE)
}

/// A small heading of the bench: mono, capitals, quiet.
fn heading(label: &'static str) -> impl View {
    text(label)
        .font_size(12.0)
        .font_weight(Weight::Semibold)
        .foreground_color(MUTED)
        .font_family(MONO)
        .tracking(1.44)
        .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
}

/// A line of the plate's caption.
fn datum(words: String) -> impl View {
    text(words).font_size(12.0).foreground_color(MUTED).font_family(MONO)
}

/// The thin line over the page: what the specimen is, and where it is
/// shown.
fn masthead() -> impl View {
    hstack((
        rich_text([run("ESPÉCIME Nº 07 · "), run("Physarum polycephalum").italic().foreground_color(CREAM)])
            .font_size(12.0)
            .foreground_color(MUTED)
            .font_family(MONO)
            .tracking(0.96),
        spacer(),
        text("HACK BRASIL 2026 · TRILHA 07 · LOGÍSTICA & AUTOMAÇÃO").font_size(12.0).foreground_color(MUTED).font_family(MONO).tracking(0.96),
    ))
    .spacing(12.0)
    .alignment(VerticalAlignment::Center)
    .padding_edge(Edge::Bottom, 15.0)
    .frame_max(WIDE.0, WIDE.1, Alignment::Leading)
    .overlay(UnitPoint::BOTTOM, rule())
}

/// The left column: the name, the claim, and where the idea comes from.
fn story() -> impl View {
    vstack((
        text("bo\nlor")
            .font_size(148.0)
            .font_weight(Weight::ExtraBold)
            .foreground_color(MOLD)
            .font_family(SANS)
            .tracking(-8.88)
            .line_height(121.36)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        text("O melhor planejador de rotas não tem cérebro.")
            .font_size(30.0)
            .font_weight(Weight::Bold)
            .foreground_color(CREAM)
            .font_family(SANS)
            .tracking(-0.6)
            .line_height(31.5)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        text("Solte suas cidades na placa. O bolor cresce entre elas, engorda os caminhos que valem a pena e deixa o resto morrer de fome. O que sobra é a sua malha.")
            .foreground_color(SOFT)
            .font_family(SANS)
            .line_height(24.0)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        text("nenhum neurônio\nfoi usado nesta\nrota.")
            .font_size(20.0)
            .font_weight(Weight::ExtraBold)
            .foreground_color(AGAR)
            .font_family(SANS)
            .tracking(-0.2)
            .line_height(21.0)
            .padding_edge(Edge::Top, 14.0)
            .padding_edge(Edge::Trailing, 18.0)
            .padding_edge(Edge::Bottom, 14.0)
            .padding_edge(Edge::Leading, 18.0)
            .background_color(MOLD)
            .corner_radius(Corners { top_left: 4.0, top_right: 18.0, bottom_right: 6.0, bottom_left: 22.0 })
            .rotation_effect(Angle::degrees(-4.0)),
        rich_text([
            run("Em 2010, com flocos de aveia num mapa, ele redesenhou a ferrovia de Tóquio. Tão boa quanto a de verdade. Agora é o seu mapa.\n\nTero et al., "),
            run("Science").italic(),
            run(" 327, 439–442 (2010)."),
        ])
        .font_size(11.0)
        .foreground_color(MUTED)
        .font_family(MONO)
        .line_height(17.6)
        .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
        .padding_edge(Edge::Top, 18.0),
    ))
    .spacing(22.0)
    .alignment(HorizontalAlignment::Leading)
    .padding_edge(Edge::Top, 12.0)
}

/// The whole page: the story, the plate and the bench, and the mold's
/// life.
#[derive(Component, Clone, Copy)]
pub struct Page {
    #[required]
    vm: BolorModel,
}

impl View for Page {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            masthead(),
            hstack((scroll(story()).frame_width(300.0), stand(vm), scroll(bench(vm)).frame_width(320.0)))
                .spacing(32.0)
                .alignment(VerticalAlignment::Top),
        ))
        .spacing(20.0)
        .padding_edge(Edge::Top, 28.0)
        .padding_edge(Edge::Trailing, 32.0)
        .padding_edge(Edge::Bottom, 28.0)
        .padding_edge(Edge::Leading, 32.0)
        .frame_max(f64::INFINITY, f64::INFINITY, Alignment::TopLeading)
        .background_color(AGAR)
        // twenty-five beats a second while the mold is awake, and a
        // reading of the plate every half second
        .task(async move || {
            let mut beats = 0u32;
            let mut read = true;
            loop {
                bunny_ui::task::sleep(Duration::from_millis(40)).await;
                if vm.live() {
                    beats += 1;
                    read = false;
                    if beats % 12 == 0 {
                        vm.survey();
                    }
                } else if !read {
                    // the last word on the network as it came to rest
                    vm.survey();
                    read = true;
                }
            }
        })
    }
}

/// The middle column: the plate with its label, and a caption under it.
#[derive(Component, Clone, Copy)]
pub struct Stand {
    #[required]
    vm: BolorModel,
}

impl View for Stand {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            dish(vm).overlay(UnitPoint::TOP_TRAILING, label(vm).rotation_effect(Angle::degrees(8.0)).offset(-4.0, 30.0)),
            caption(vm),
        ))
        .spacing(14.0)
        .alignment(HorizontalAlignment::Center)
    }
}

/// The plate, as a view.
#[derive(Component, Clone, Copy)]
pub struct Dish {
    #[required]
    vm: BolorModel,
}

impl View for Dish {
    fn body(self) -> impl View {
        custom(Culture { vm: self.vm })
    }
}

/// The label stuck on the glass: which plate, and what is on it now.
#[derive(Component, Clone, Copy)]
pub struct Label {
    #[required]
    vm: BolorModel,
}

impl View for Label {
    fn body(self) -> impl View {
        vstack((
            text("PLACA 01 · BRASIL").font_size(11.0).font_weight(Weight::Semibold).foreground_color(AGAR).font_family(MONO).line_height(16.5),
            text(self.vm.contents()).font_size(11.0).foreground_color(AGAR).font_family(MONO).line_height(16.5),
        ))
        .alignment(HorizontalAlignment::Leading)
        .padding_edge(Edge::Top, 8.0)
        .padding_edge(Edge::Trailing, 10.0)
        .padding_edge(Edge::Bottom, 8.0)
        .padding_edge(Edge::Leading, 10.0)
        .background_color(CREAM)
        .corner_radius(2.0)
    }
}

/// Under the plate: how long the mold has grown, and on what.
#[derive(Component, Clone, Copy)]
pub struct Caption {
    #[required]
    vm: BolorModel,
}

impl View for Caption {
    fn body(self) -> impl View {
        hstack((datum(self.vm.clock()), datum(self.vm.mesh()), datum("roda no seu aparelho, sem servidor".to_owned())))
            .spacing(24.0)
            .alignment(VerticalAlignment::Top)
            .wrapping()
            .line_spacing(8.0)
    }
}

/// The right column: the hand, the hunger, the plate's commands and its
/// readings.
#[derive(Component, Clone, Copy)]
pub struct Bench {
    #[required]
    vm: BolorModel,
}

impl View for Bench {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            hand(vm),
            appetite(vm),
            hstack((
                pill("Carregar capitais", move || vm.capitals()),
                pill("Jogar aveia", move || vm.scatter()),
                pill("Lavar a placa", move || vm.clear()),
            ))
            .spacing(8.0)
            .alignment(VerticalAlignment::Top)
            .wrapping()
            .line_spacing(8.0)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
            readings(vm),
        ))
        .spacing(26.0)
        .alignment(HorizontalAlignment::Leading)
        .padding_edge(Edge::Top, 12.0)
    }
}

/// A command of the plate: a clear pill with a thin edge.
fn pill(label: &'static str, action: impl Fn() + 'static) -> impl View {
    text(label)
        .font_size(15.0)
        .font_weight(Weight::Semibold)
        .foreground_color(CREAM)
        .font_family(SANS)
        .padding_edge(Edge::Trailing, 16.0)
        .padding_edge(Edge::Leading, 16.0)
        .frame_height_aligned(44.0, Alignment::Center)
        .corner_radius(22.0)
        .border(LINE_2, 1.0)
        .on_click(action)
}

/// What the hand holds: oat, salt or the scraper.
#[derive(Component, Clone, Copy)]
pub struct Hand {
    #[required]
    vm: BolorModel,
}

impl View for Hand {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            heading("NA SUA MÃO"),
            hstack((tool_key(vm, Tool::Oat), tool_key(vm, Tool::Salt), tool_key(vm, Tool::Scraper)))
                .spacing(8.0)
                .alignment(VerticalAlignment::Top)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
            text(vm.hint()).font_size(14.0).foreground_color(SOFT).font_family(SANS).line_height(19.6).frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        ))
        .spacing(10.0)
        .alignment(HorizontalAlignment::Leading)
    }
}

/// One tool of the hand: a large key, filled when it is the one held.
#[derive(Component, Clone, Copy)]
pub struct ToolKey {
    #[required]
    vm: BolorModel,
    #[required]
    tool: Tool,
}

impl View for ToolKey {
    fn body(self) -> impl View {
        let (vm, tool) = (self.vm, self.tool);
        let (name, purpose) = match tool {
            Tool::Oat => ("Aveia", "vira cidade"),
            Tool::Salt => ("Sal", "vira barreira"),
            Tool::Scraper => ("Raspa", "apaga"),
        };
        let held = vm.tool.get() == tool;
        let (fill, ink, edge) = if held { (MOLD, AGAR, MOLD) } else { (PANEL, CREAM, LINE) };
        vstack((
            text(name).font_size(26.0).font_weight(Weight::ExtraBold).foreground_color(ink).font_family(SANS).tracking(-0.78).line_height(26.0),
            spacer(),
            text(purpose).font_size(11.0).foreground_color(ink).font_family(MONO).line_height(14.3),
        ))
        .spacing(8.0)
        .alignment(HorizontalAlignment::Leading)
        .padding_length(13.0)
        .frame_max(f64::INFINITY, 88.0, Alignment::TopLeading)
        .background_color(fill)
        .corner_radius(Corners { top_left: 14.0, top_right: 4.0, bottom_right: 14.0, bottom_left: 4.0 })
        .border(edge, 1.0)
        .on_click(move || vm.tool.set(tool))
    }
}

/// The mold's hunger: three keys in one pill, and what the hunger does.
#[derive(Component, Clone, Copy)]
pub struct Appetite {
    #[required]
    vm: BolorModel,
}

impl View for Appetite {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            heading("FOME DO BOLOR"),
            hstack((hunger_key(vm, Hunger::Lean), hunger_key(vm, Hunger::Fair), hunger_key(vm, Hunger::Greedy)))
                .spacing(6.0)
                .alignment(VerticalAlignment::Top)
                .padding_length(6.0)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
                .background_color(PANEL)
                .corner_radius(28.0)
                .border(LINE, 1.0),
            text(vm.mood()).font_size(14.0).foreground_color(CREAM).font_family(SANS).line_height(19.6).frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        ))
        .spacing(10.0)
        .alignment(HorizontalAlignment::Leading)
    }
}

/// One hunger: filled when it is the mold's.
#[derive(Component, Clone, Copy)]
pub struct HungerKey {
    #[required]
    vm: BolorModel,
    #[required]
    hunger: Hunger,
}

impl View for HungerKey {
    fn body(self) -> impl View {
        let (vm, hunger) = (self.vm, self.hunger);
        let name = match hunger {
            Hunger::Lean => "Magra",
            Hunger::Fair => "Média",
            Hunger::Greedy => "Gulosa",
        };
        let (fill, ink) = if vm.hunger.get() == hunger { (MOLD, AGAR) } else { (PANEL, CREAM) };
        text(name)
            .font_size(16.0)
            .font_weight(Weight::Bold)
            .foreground_color(ink)
            .font_family(SANS)
            .multiline_text_alignment(TextAlignment::Center)
            .frame_height_aligned(44.0, Alignment::Center)
            .frame_max(WIDE.0, WIDE.1, Alignment::Center)
            .background_color(fill)
            .corner_radius(22.0)
            .on_click(move || vm.feed(hunger))
    }
}

/// What the plate reads: three figures, as the last survey found them.
#[derive(Component, Clone, Copy)]
pub struct Readings {
    #[required]
    vm: BolorModel,
}

impl View for Readings {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            heading("LEITURA DA PLACA").padding_edge(Edge::Top, 14.0).padding_edge(Edge::Bottom, 6.0),
            reading().name("Tubo gasto").note("comparado com o mínimo possível em linha reta").amount(vm.tube()),
            reading().name("Volta extra").note("quanto a viagem é mais longa que a linha reta").amount(vm.detour()),
            reading().name("Aguenta corte").note("da rede pode cair sem ilhar nenhuma cidade").amount(vm.spare()),
        ))
        .alignment(HorizontalAlignment::Leading)
        .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
        .overlay(UnitPoint::TOP, rule())
    }
}

/// One reading: what it is and against what, and how much.
#[derive(Component, Clone)]
pub struct Reading {
    #[component(into)]
    name: String,
    #[component(into)]
    note: String,
    #[component(into)]
    amount: String,
}

impl View for Reading {
    fn body(self) -> impl View {
        hstack((
            vstack((
                text(self.name).font_weight(Weight::Bold).foreground_color(CREAM).font_family(SANS),
                text(self.note).font_size(13.0).foreground_color(MUTED).font_family(SANS).line_height(17.55),
            ))
            .spacing(3.0)
            .alignment(HorizontalAlignment::Leading)
            .frame_max(190.0, WIDE.1, Alignment::TopLeading),
            spacer(),
            text(self.amount).font_size(34.0).font_weight(Weight::Semibold).foreground_color(MOLD).font_family(MONO).tracking(-1.02),
        ))
        .spacing(16.0)
        .alignment(VerticalAlignment::Center)
        .padding_edge(Edge::Top, 12.0)
        .padding_edge(Edge::Bottom, 13.0)
        .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
        .overlay(UnitPoint::BOTTOM, rule())
    }
}
