//! The page's components.
//!
//! Each is a struct with a body, and `#[derive(Component)]` writes the
//! function that makes it and one method for each field: `figure()
//! .name("Extensão").amount("1,24×")`. Each takes the view model and
//! reads the fields it shows, so a change to one field runs the body of
//! the component that shows it, and no other.

use std::time::Duration;

use bunny_ui::prelude::*;

use crate::field::Culture;
use crate::model::BolorModel;
use crate::scene::Tool;

const INK: Color = Color::hex(0x1B2330);
const MUTED: Color = Color::hex(0x6B7686);
const PAPER: Color = Color::hex(0xF4F5F8);
const CARD: Color = Color::hex(0xFFFFFF);

/// A card: the content at the leading edge of a rounded box as wide as
/// its lane and as tall as the content.
fn card(content: impl View) -> impl View {
    vstack((content, hstack(spacer())))
        .spacing(0.0)
        .alignment(HorizontalAlignment::Leading)
        .padding_length(14.0)
        .background_color(CARD)
        .corner_radius(12.0)
}

/// The whole page: the panel and the field, and the mold's life.
#[derive(Component, Clone, Copy)]
pub struct Page {
    #[required]
    vm: BolorModel,
}

impl View for Page {
    fn body(self) -> impl View {
        let vm = self.vm;
        hstack((panel(vm), dish(vm).padding_length(14.0)))
            .spacing(0.0)
            .background_color(PAPER)
            // twenty-five beats a second while the mold is awake, and a
            // survey of the network every half second
            .task(async move || {
                let mut beats = 0u32;
                let mut surveyed = true;
                loop {
                    bunny_ui::task::sleep(Duration::from_millis(40)).await;
                    if vm.live() {
                        beats += 1;
                        surveyed = false;
                        if beats % 12 == 0 {
                            vm.survey();
                        }
                    } else if !surveyed {
                        // the last word on the network as it came to rest
                        vm.survey();
                        surveyed = true;
                    }
                }
            })
    }
}

/// The field, as a view.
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

/// The column of cards beside the field.
#[derive(Component, Clone, Copy)]
pub struct Panel {
    #[required]
    vm: BolorModel,
}

impl View for Panel {
    fn body(self) -> impl View {
        scroll(
            vstack((
                vstack((
                    text("Bolor").font(Font::LargeTitle).bold().foreground_color(INK),
                    text("Deixa o bolor decidir a rota.").font(Font::Callout).foreground_color(MUTED),
                ))
                .spacing(2.0)
                .alignment(HorizontalAlignment::Leading),
                card(
                    text(
                        "Cada ponto laranja é uma cidade. O bolor cobre o mapa, sente por onde o fluxo passa e engrossa só os caminhos que valem a pena. O resto morre. Ninguém planeja a rede.",
                    )
                    .font(Font::Callout)
                    .foreground_color(INK),
                ),
                toolbox(self.vm),
                appetite(self.vm),
                figures(self.vm),
                text("Modelo: Tero et al., Rules for Biologically Inspired Adaptive Network Design, Science 327 (2010). O terreno é plano, salvo as barreiras que você pinta.")
                    .font(Font::Caption2)
                    .foreground_color(MUTED),
            ))
            .spacing(12.0)
            .alignment(HorizontalAlignment::Leading)
            .padding_length(16.0),
        )
        .frame_width(360.0)
    }
}

/// The hand: the tool it holds, and the three ways to start a field.
#[derive(Component, Clone, Copy)]
pub struct Toolbox {
    #[required]
    vm: BolorModel,
}

impl View for Toolbox {
    fn body(self) -> impl View {
        let vm = self.vm;
        card(
            vstack((
                text("Sua mão").font(Font::Headline).foreground_color(INK),
                segmented(vm.tool.binding(), [(Tool::City, "Cidade"), (Tool::Barrier, "Barreira"), (Tool::Eraser, "Borracha")]),
                text(vm.hint()).font(Font::Caption).foreground_color(MUTED),
                hstack((
                    button(text("Capitais"), move || vm.capitals()),
                    button(text("Sortear"), move || vm.scatter()),
                    button(text("Limpar"), move || vm.clear()),
                ))
                .spacing(8.0),
            ))
            .spacing(10.0)
            .alignment(HorizontalAlignment::Leading),
        )
    }
}

/// The one dial of the mold: how much it eats.
#[derive(Component, Clone, Copy)]
pub struct Appetite {
    #[required]
    vm: BolorModel,
}

impl View for Appetite {
    fn body(self) -> impl View {
        let range = SliderRange::new(0.2..=5.0).and_then(|range| range.with_step(0.1)).expect("a fifth to five is a range");
        card(
            vstack((
                text("Apetite do bolor").font(Font::Headline).foreground_color(INK),
                slider(self.vm.appetite.binding(), range),
                hstack((
                    text("rede barata").font(Font::Caption).foreground_color(MUTED),
                    spacer(),
                    text("rede robusta").font(Font::Caption).foreground_color(MUTED),
                )),
                text(self.vm.character()).font(Font::Caption).foreground_color(INK),
            ))
            .spacing(8.0)
            .alignment(HorizontalAlignment::Leading),
        )
    }
}

/// The three figures of the network, as the last survey found them.
#[derive(Component, Clone, Copy)]
pub struct Figures {
    #[required]
    vm: BolorModel,
}

impl View for Figures {
    fn body(self) -> impl View {
        let vm = self.vm;
        card(
            vstack((
                text(vm.heading()).font(Font::Headline).foreground_color(INK),
                figure().name("Extensão").amount(vm.extent()).footnote("da menor árvore que liga as cidades"),
                figure().name("Desvio médio").amount(vm.detour()).footnote("sobre a linha reta, de cidade a cidade"),
                figure().name("Com rota alternativa").amount(vm.spare()).footnote("da rede pode ser cortada sem isolar ninguém"),
            ))
            .spacing(12.0)
            .alignment(HorizontalAlignment::Leading),
        )
    }
}

/// One figure: what it is, how much, and against what.
#[derive(Component, Clone)]
pub struct Figure {
    #[component(into)]
    name: String,
    #[component(into)]
    amount: String,
    #[component(into)]
    footnote: String,
}

impl View for Figure {
    fn body(self) -> impl View {
        vstack((
            text(self.name).font(Font::Caption).foreground_color(MUTED),
            text(self.amount).font(Font::Title).bold().foreground_color(INK),
            text(self.footnote).font(Font::Caption).foreground_color(MUTED),
        ))
        .spacing(1.0)
        .alignment(HorizontalAlignment::Leading)
    }
}
