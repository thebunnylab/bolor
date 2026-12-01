//! The bench: the page's components, for a desk and for a phone.
//!
//! The look is `design/DESIGN.md`: a lab bench, not a logistics panel.
//! The styles of every piece came out of `bunny import html` run on the
//! design's two pages; this file gives those pieces their names, their
//! layout, and their life.
//!
//! Each component is a struct with a body, and `#[derive(Component)]`
//! writes the function that makes it and one method for each field:
//! `reading().name(t.get(Word::TubeSpent)).amount(vm.tube())`,
//! `tool_key(vm, Tool::Oat).small(true)`. Each takes the view model and
//! reads the fields it shows, so a change to one field runs the body of
//! the component that shows it, and no other.
//!
//! A window with room for it gets the [`Desk`]: three columns, the plate
//! between them. A narrower one gets the [`Phone`]: one column, the
//! plate as wide as the screen and the controls under the thumb.

use std::time::Duration;

use bunny_ui::prelude::*;

use super::bench_vm::{BenchViewModel, Layout};
use super::ground::{self, Ground};
use super::plate::Plate;
use super::strings::{self as s, Speech, Word};
use crate::application::culture::{Hunger, Tool};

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
    text(words)
        .font_size(12.0)
        .foreground_color(MUTED)
        .font_family(MONO)
}

/// Where the idea comes from, and the paper.
fn origin(t: Speech) -> impl View {
    rich_text([
        run(t.get(Word::Origin)),
        run(t.get(Word::Journal)).italic(),
        run(t.get(Word::Citation)),
    ])
    .font_size(11.0)
    .foreground_color(MUTED)
    .font_family(MONO)
    .line_height(17.6)
    .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
}

/// The whole page: the ground, the layout the window has room for, and
/// the mold's life.
#[derive(Component, Clone, Copy)]
pub struct Page {
    #[required]
    vm: BenchViewModel,
}

impl View for Page {
    fn body(self) -> impl View {
        let vm = self.vm;
        let layout = vm.layout.get();
        vstack((
            (layout == Layout::Desk).then(|| desk(vm)),
            (layout == Layout::Phone).then(|| phone(vm)),
        ))
        .frame_max(f64::INFINITY, f64::INFINITY, Alignment::Top)
        .background(UnitPoint::CENTER, custom(Ground))
        // twenty-five beats a second while the mold is awake, and a
        // reading of the plate every half second
        .task(async move || {
            let mut beats = 0u32;
            let mut read = true;
            loop {
                bunny_ui::task::sleep(Duration::from_millis(40)).await;
                // the ground knows the window: the page follows it
                let width = ground::window().width;
                if width > 0.0 {
                    if vm.layout.get() != Layout::of(width) {
                        vm.layout.set(Layout::of(width));
                    }
                    if (vm.side.get() - Layout::plate(width)).abs() > 0.5 {
                        vm.side.set(Layout::plate(width));
                    }
                }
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

// MARK: - The desk

/// The bench on a desk: the story, the plate and the controls, side by
/// side under the masthead.
#[derive(Component, Clone, Copy)]
pub struct Desk {
    #[required]
    vm: BenchViewModel,
}

impl View for Desk {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            masthead(vm),
            hstack((
                scroll(story(vm)).frame_width(300.0),
                stand(vm),
                scroll(controls(vm)).frame_width(320.0),
            ))
            .spacing(32.0)
            .alignment(VerticalAlignment::Top),
        ))
        .spacing(20.0)
        .padding_edge(Edge::Top, 28.0)
        .padding_edge(Edge::Trailing, 32.0)
        .padding_edge(Edge::Bottom, 28.0)
        .padding_edge(Edge::Leading, 32.0)
    }
}

/// The thin line over the page: what the specimen is, where it is
/// shown, and the key that changes the language.
#[derive(Component, Clone, Copy)]
pub struct Masthead {
    #[required]
    vm: BenchViewModel,
}

impl View for Masthead {
    fn body(self) -> impl View {
        let vm = self.vm;
        let t = s::of(vm.language.get());
        hstack((
            rich_text([
                run(t.get(Word::Specimen)),
                run(t.get(Word::Species)).italic().foreground_color(CREAM),
            ])
            .font_size(12.0)
            .foreground_color(MUTED)
            .font_family(MONO)
            .tracking(0.96),
            spacer(),
            text(t.get(Word::Event))
                .font_size(12.0)
                .foreground_color(MUTED)
                .font_family(MONO)
                .tracking(0.96),
            language_key(vm),
        ))
        .spacing(12.0)
        .alignment(VerticalAlignment::Center)
        .padding_edge(Edge::Bottom, 12.0)
        .frame_max(WIDE.0, WIDE.1, Alignment::Leading)
        .overlay(UnitPoint::BOTTOM, rule())
    }
}

/// The key that changes the page's language. It shows the other one:
/// what a press gives. `.large(true)` is the key a thumb presses.
#[derive(Component, Clone, Copy)]
pub struct LanguageKey {
    #[required]
    vm: BenchViewModel,
    large: bool,
}

impl View for LanguageKey {
    fn body(self) -> impl View {
        let vm = self.vm;
        let (width, height, size) = if self.large {
            (44.0, 44.0, 13.0)
        } else {
            (40.0, 26.0, 11.0)
        };
        text(vm.language.get().other().code())
            .font_size(size)
            .font_weight(Weight::Semibold)
            .foreground_color(CREAM)
            .font_family(MONO)
            .tracking(0.6)
            .frame_aligned(width, height, Alignment::Center)
            .background_color(PANEL)
            .corner_radius(height * 0.5)
            .border(LINE, 1.0)
            .on_click(move || vm.speak())
    }
}

/// The left column: the name, the claim, and where the idea comes from.
#[derive(Component, Clone, Copy)]
pub struct Story {
    #[required]
    vm: BenchViewModel,
}

impl View for Story {
    fn body(self) -> impl View {
        let t = s::of(self.vm.language.get());
        vstack((
            text(t.get(Word::Wordmark))
                .font_size(148.0)
                .font_weight(Weight::ExtraBold)
                .foreground_color(MOLD)
                .font_family(SANS)
                .tracking(-8.88)
                .line_height(121.36)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
            text(t.get(Word::Claim))
                .font_size(30.0)
                .font_weight(Weight::Bold)
                .foreground_color(CREAM)
                .font_family(SANS)
                .tracking(-0.6)
                .line_height(31.5)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
            text(t.get(Word::Pitch))
                .foreground_color(SOFT)
                .font_family(SANS)
                .line_height(24.0)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
            text(t.get(Word::Sticker))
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
                .corner_radius(Corners {
                    top_left: 4.0,
                    top_right: 18.0,
                    bottom_right: 6.0,
                    bottom_left: 22.0,
                })
                .rotation_effect(Angle::degrees(-4.0)),
            origin(t).padding_edge(Edge::Top, 18.0),
        ))
        .spacing(22.0)
        .alignment(HorizontalAlignment::Leading)
        .padding_edge(Edge::Top, 12.0)
    }
}

/// The middle column: the plate with its label, and a caption under it.
#[derive(Component, Clone, Copy)]
pub struct Stand {
    #[required]
    vm: BenchViewModel,
}

impl View for Stand {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            dish(vm).overlay(
                UnitPoint::TOP_TRAILING,
                label(vm)
                    .rotation_effect(Angle::degrees(8.0))
                    .offset(-4.0, 30.0),
            ),
            caption(vm),
        ))
        .spacing(14.0)
        .alignment(HorizontalAlignment::Center)
    }
}

/// The plate, as a view. `dish(vm).small(true)` is a phone's.
#[derive(Component, Clone, Copy)]
pub struct Dish {
    #[required]
    vm: BenchViewModel,
    small: bool,
}

impl View for Dish {
    fn body(self) -> impl View {
        custom(Plate {
            vm: self.vm,
            small: self.small,
        })
    }
}

/// The label stuck on the glass: which plate, and what is on it now.
#[derive(Component, Clone, Copy)]
pub struct Label {
    #[required]
    vm: BenchViewModel,
    small: bool,
}

impl View for Label {
    fn body(self) -> impl View {
        let t = s::of(self.vm.language.get());
        let (name, contents, size, line, pad) = if self.small {
            (
                t.get(Word::PlateShort),
                self.vm.contents_short(),
                10.0,
                14.0,
                (5.0, 7.0),
            )
        } else {
            (
                t.get(Word::PlateName),
                self.vm.contents(),
                11.0,
                16.5,
                (8.0, 10.0),
            )
        };
        vstack((
            text(name)
                .font_size(size)
                .font_weight(Weight::Semibold)
                .foreground_color(AGAR)
                .font_family(MONO)
                .line_height(line),
            text(contents)
                .font_size(size)
                .foreground_color(AGAR)
                .font_family(MONO)
                .line_height(line),
        ))
        .alignment(HorizontalAlignment::Leading)
        .padding_edge(Edge::Top, pad.0)
        .padding_edge(Edge::Trailing, pad.1)
        .padding_edge(Edge::Bottom, pad.0)
        .padding_edge(Edge::Leading, pad.1)
        .background_color(CREAM)
        .corner_radius(2.0)
    }
}

/// Under the plate: how long the mold has grown, and on what.
#[derive(Component, Clone, Copy)]
pub struct Caption {
    #[required]
    vm: BenchViewModel,
}

impl View for Caption {
    fn body(self) -> impl View {
        hstack((
            datum(self.vm.clock()),
            datum(self.vm.mesh()),
            datum(
                s::of(self.vm.language.get())
                    .get(Word::Serverless)
                    .to_owned(),
            ),
        ))
        .spacing(24.0)
        .alignment(VerticalAlignment::Top)
        .wrapping()
        .line_spacing(8.0)
    }
}

/// The right column: the hand, the hunger, the plate's commands and its
/// readings.
#[derive(Component, Clone, Copy)]
pub struct Controls {
    #[required]
    vm: BenchViewModel,
}

impl View for Controls {
    fn body(self) -> impl View {
        let vm = self.vm;
        let t = s::of(vm.language.get());
        vstack((
            hand(vm),
            appetite(vm),
            hstack((
                pill(t.get(Word::LoadCapitals), move || vm.capitals()),
                pill(t.get(Word::ThrowOats), move || vm.scatter()),
                pill(t.get(Word::WashPlate), move || vm.clear()),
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
    vm: BenchViewModel,
}

impl View for Hand {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            heading(s::of(vm.language.get()).get(Word::InYourHand)),
            hstack((
                tool_key(vm, Tool::Oat),
                tool_key(vm, Tool::Salt),
                tool_key(vm, Tool::Scraper),
            ))
            .spacing(8.0)
            .alignment(VerticalAlignment::Top)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
            text(vm.hint())
                .font_size(14.0)
                .foreground_color(SOFT)
                .font_family(SANS)
                .line_height(19.6)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        ))
        .spacing(10.0)
        .alignment(HorizontalAlignment::Leading)
    }
}

/// One tool of the hand: a large key, filled when it is the one held.
/// `.small(true)` is the key a thumb presses.
#[derive(Component, Clone, Copy)]
pub struct ToolKey {
    #[required]
    vm: BenchViewModel,
    #[required]
    tool: Tool,
    small: bool,
}

impl View for ToolKey {
    fn body(self) -> impl View {
        let (vm, tool) = (self.vm, self.tool);
        let (name, purpose) = s::of(vm.language.get()).tool(tool);
        let held = vm.tool.get() == tool;
        let (fill, ink, edge) = if held {
            (MOLD, AGAR, MOLD)
        } else {
            (PANEL, CREAM, LINE)
        };
        // (the name's size, the purpose's, the padding, the height, the wide corner)
        let (large, fine, pad, height, corner) = if self.small {
            (20.0, 10.0, 11.0, 64.0, 12.0)
        } else {
            (26.0, 11.0, 13.0, 88.0, 14.0)
        };
        vstack((
            text(name)
                .font_size(large)
                .font_weight(Weight::ExtraBold)
                .foreground_color(ink)
                .font_family(SANS)
                .tracking(-0.03 * large)
                .line_height(large),
            spacer(),
            text(purpose)
                .font_size(fine)
                .foreground_color(ink)
                .font_family(MONO)
                .line_height(fine * 1.25),
        ))
        .spacing(6.0)
        .alignment(HorizontalAlignment::Leading)
        .padding_length(pad)
        .frame_max(f64::INFINITY, height, Alignment::TopLeading)
        .background_color(fill)
        .corner_radius(Corners {
            top_left: corner,
            top_right: 4.0,
            bottom_right: corner,
            bottom_left: 4.0,
        })
        .border(edge, 1.0)
        .on_click(move || vm.tool.set(tool))
    }
}

/// The mold's hunger: three keys in one pill, and what the hunger does.
#[derive(Component, Clone, Copy)]
pub struct Appetite {
    #[required]
    vm: BenchViewModel,
}

impl View for Appetite {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            heading(s::of(vm.language.get()).get(Word::Hunger)),
            hstack((
                hunger_key(vm, Hunger::Lean),
                hunger_key(vm, Hunger::Fair),
                hunger_key(vm, Hunger::Greedy),
            ))
            .spacing(6.0)
            .alignment(VerticalAlignment::Top)
            .padding_length(6.0)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
            .background_color(PANEL)
            .corner_radius(28.0)
            .border(LINE, 1.0),
            text(vm.mood())
                .font_size(14.0)
                .foreground_color(CREAM)
                .font_family(SANS)
                .line_height(19.6)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        ))
        .spacing(10.0)
        .alignment(HorizontalAlignment::Leading)
    }
}

/// One hunger: filled when it is the mold's.
#[derive(Component, Clone, Copy)]
pub struct HungerKey {
    #[required]
    vm: BenchViewModel,
    #[required]
    hunger: Hunger,
    small: bool,
}

impl View for HungerKey {
    fn body(self) -> impl View {
        let (vm, hunger) = (self.vm, self.hunger);
        let (fill, ink) = if vm.hunger.get() == hunger {
            (MOLD, AGAR)
        } else {
            (PANEL, CREAM)
        };
        text(s::of(vm.language.get()).hunger(hunger))
            .font_size(if self.small { 15.0 } else { 16.0 })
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
    vm: BenchViewModel,
}

impl View for Readings {
    fn body(self) -> impl View {
        let vm = self.vm;
        let t = s::of(vm.language.get());
        vstack((
            heading(t.get(Word::Readings))
                .padding_edge(Edge::Top, 14.0)
                .padding_edge(Edge::Bottom, 6.0),
            reading()
                .name(t.get(Word::TubeSpent))
                .note(t.get(Word::TubeSpentNote))
                .amount(vm.tube()),
            reading()
                .name(t.get(Word::ExtraTrip))
                .note(t.get(Word::ExtraTripNote))
                .amount(vm.detour()),
            reading()
                .name(t.get(Word::SurvivesCut))
                .note(t.get(Word::SurvivesCutNote))
                .amount(vm.spare()),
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
                text(self.name)
                    .font_weight(Weight::Bold)
                    .foreground_color(CREAM)
                    .font_family(SANS),
                text(self.note)
                    .font_size(13.0)
                    .foreground_color(MUTED)
                    .font_family(SANS)
                    .line_height(17.55),
            ))
            .spacing(3.0)
            .alignment(HorizontalAlignment::Leading)
            .frame_max(190.0, WIDE.1, Alignment::TopLeading),
            spacer(),
            text(self.amount)
                .font_size(34.0)
                .font_weight(Weight::Semibold)
                .foreground_color(MOLD)
                .font_family(MONO)
                .tracking(-1.02),
        ))
        .spacing(16.0)
        .alignment(VerticalAlignment::Center)
        .padding_edge(Edge::Top, 12.0)
        .padding_edge(Edge::Bottom, 13.0)
        .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
        .overlay(UnitPoint::BOTTOM, rule())
    }
}

// MARK: - The phone

/// The bench on a phone: one column — the name, the claim, the plate,
/// its readings, and the hunger and the hand where the thumb is.
#[derive(Component, Clone, Copy)]
pub struct Phone {
    #[required]
    vm: BenchViewModel,
}

impl View for Phone {
    fn body(self) -> impl View {
        let vm = self.vm;
        let side = vm.side.get();
        let t = s::of(vm.language.get());
        scroll(
            vstack((
                top(vm),
                vm.about.get().then(|| about(t)),
                text(t.get(Word::Claim))
                    .font_size(23.0)
                    .font_weight(Weight::Bold)
                    .foreground_color(CREAM)
                    .font_family(SANS)
                    .tracking(-0.46)
                    .line_height(24.15)
                    .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
                dish(vm)
                    .small(true)
                    .frame(side, side)
                    .overlay(
                        UnitPoint::BOTTOM_LEADING,
                        text(t.get(Word::StickerShort))
                            .font_size(13.0)
                            .font_weight(Weight::ExtraBold)
                            .foreground_color(AGAR)
                            .font_family(SANS)
                            .line_height(13.65)
                            .padding_edge(Edge::Top, 8.0)
                            .padding_edge(Edge::Trailing, 10.0)
                            .padding_edge(Edge::Bottom, 8.0)
                            .padding_edge(Edge::Leading, 10.0)
                            .background_color(MOLD)
                            .corner_radius(Corners {
                                top_left: 3.0,
                                top_right: 12.0,
                                bottom_right: 4.0,
                                bottom_left: 14.0,
                            })
                            .rotation_effect(Angle::degrees(-6.0))
                            .offset(-4.0, -6.0),
                    )
                    .overlay(
                        UnitPoint::TOP_TRAILING,
                        label(vm)
                            .small(true)
                            .rotation_effect(Angle::degrees(7.0))
                            .offset(0.0, 4.0),
                    ),
                hstack((
                    tile().amount(vm.tube()).name(t.get(Word::TubeSpent)),
                    tile().amount(vm.detour()).name(t.get(Word::ExtraTrip)),
                    tile().amount(vm.spare()).name(t.get(Word::SurvivesCut)),
                ))
                .spacing(8.0)
                .alignment(VerticalAlignment::Top)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
                fast(vm),
                hstack((
                    tool_key(vm, Tool::Oat).small(true),
                    tool_key(vm, Tool::Salt).small(true),
                    tool_key(vm, Tool::Scraper).small(true),
                ))
                .spacing(8.0)
                .alignment(VerticalAlignment::Top)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
                hstack((
                    slim_pill(t.get(Word::LoadCapitalsShort), move || vm.capitals()),
                    slim_pill(t.get(Word::ThrowOats), move || vm.scatter()),
                    slim_pill(t.get(Word::WashPlateShort), move || vm.clear()),
                ))
                .spacing(8.0)
                .alignment(VerticalAlignment::Top)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
            ))
            .spacing(12.0)
            .alignment(HorizontalAlignment::Leading)
            .padding_edge(Edge::Top, 18.0)
            .padding_edge(Edge::Trailing, 16.0)
            .padding_edge(Edge::Bottom, 20.0)
            .padding_edge(Edge::Leading, 16.0)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        )
        // on a window between a phone and a desk, the column keeps a
        // phone's width and stands in the middle
        .frame_max(Layout::COLUMN, f64::INFINITY, Alignment::Top)
    }
}

/// The top of the phone's page: the name, the specimen, and the key that
/// opens the story, beside the key of the language.
#[derive(Component, Clone, Copy)]
pub struct Top {
    #[required]
    vm: BenchViewModel,
}

impl View for Top {
    fn body(self) -> impl View {
        let vm = self.vm;
        let open = vm.about.get();
        let t = s::of(vm.language.get());
        let (fill, ink, edge) = if open {
            (MOLD, AGAR, MOLD)
        } else {
            (PANEL, CREAM, LINE)
        };
        hstack((
            hstack((
                text(t.get(Word::Name))
                    .font_size(44.0)
                    .font_weight(Weight::ExtraBold)
                    .foreground_color(MOLD)
                    .font_family(SANS)
                    .tracking(-2.64)
                    .line_height(44.0),
                text(t.get(Word::SpecimenShort))
                    .font_size(11.0)
                    .foreground_color(MUTED)
                    .font_family(MONO)
                    .tracking(0.88),
            ))
            .spacing(10.0)
            .alignment(VerticalAlignment::Baseline),
            spacer(),
            language_key(vm).large(true),
            text(t.get(if open {
                Word::AboutOpen
            } else {
                Word::AboutClosed
            }))
            .font_size(18.0)
            .font_weight(Weight::Semibold)
            .foreground_color(ink)
            .font_family(MONO)
            .frame_aligned(44.0, 44.0, Alignment::Center)
            .background_color(fill)
            .corner_radius(22.0)
            .border(edge, 1.0)
            .on_click(move || vm.tell()),
        ))
        .spacing(12.0)
        .alignment(VerticalAlignment::Center)
        .frame_max(WIDE.0, WIDE.1, Alignment::Leading)
    }
}

/// The story, as the phone keeps it: folded away until it is asked for.
fn about(t: Speech) -> impl View {
    vstack((
        text(t.get(Word::Pitch))
            .font_size(14.0)
            .foreground_color(SOFT)
            .font_family(SANS)
            .line_height(20.0)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        origin(t),
    ))
    .spacing(12.0)
    .alignment(HorizontalAlignment::Leading)
    .padding_length(14.0)
    .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
    .background_color(PANEL)
    .corner_radius(12.0)
    .border(LINE, 1.0)
}

/// One reading, as a tile: how much, and of what.
#[derive(Component, Clone)]
pub struct Tile {
    #[component(into)]
    amount: String,
    #[component(into)]
    name: String,
}

impl View for Tile {
    fn body(self) -> impl View {
        vstack((
            text(self.amount)
                .font_size(22.0)
                .font_weight(Weight::Semibold)
                .foreground_color(MOLD)
                .font_family(MONO)
                .tracking(-0.66)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
            text(self.name)
                .font_size(12.0)
                .font_weight(Weight::Bold)
                .foreground_color(CREAM)
                .font_family(SANS)
                .line_height(14.4)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        ))
        .spacing(4.0)
        .alignment(HorizontalAlignment::Leading)
        .padding_edge(Edge::Top, 9.0)
        .padding_edge(Edge::Trailing, 11.0)
        .padding_edge(Edge::Bottom, 9.0)
        .padding_edge(Edge::Leading, 11.0)
        .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
        .corner_radius(10.0)
        .border(LINE, 1.0)
        .border_style(BorderStyle::Dashed)
    }
}

/// The hunger on a phone: its name inside the pill, and its mood under
/// it.
#[derive(Component, Clone, Copy)]
pub struct Fast {
    #[required]
    vm: BenchViewModel,
}

impl View for Fast {
    fn body(self) -> impl View {
        let vm = self.vm;
        vstack((
            hstack((
                text(s::of(vm.language.get()).get(Word::HungerShort))
                    .font_size(10.0)
                    .foreground_color(MUTED)
                    .font_family(MONO)
                    .tracking(1.0)
                    .padding_edge(Edge::Trailing, 8.0)
                    .padding_edge(Edge::Leading, 10.0)
                    .frame_height_aligned(44.0, Alignment::Leading),
                hunger_key(vm, Hunger::Lean).small(true),
                hunger_key(vm, Hunger::Fair).small(true),
                hunger_key(vm, Hunger::Greedy).small(true),
            ))
            .spacing(4.0)
            .alignment(VerticalAlignment::Top)
            .padding_length(5.0)
            .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading)
            .background_color(PANEL)
            .corner_radius(27.0)
            .border(LINE, 1.0),
            text(vm.mood())
                .font_size(13.0)
                .foreground_color(SOFT)
                .font_family(SANS)
                .line_height(17.55)
                .padding_edge(Edge::Trailing, 4.0)
                .padding_edge(Edge::Leading, 4.0)
                .frame_max(WIDE.0, WIDE.1, Alignment::TopLeading),
        ))
        .spacing(6.0)
        .alignment(HorizontalAlignment::Leading)
    }
}

/// A command of the plate on a phone: the three share the width.
fn slim_pill(label: &'static str, action: impl Fn() + 'static) -> impl View {
    text(label)
        .font_size(13.0)
        .font_weight(Weight::Semibold)
        .foreground_color(CREAM)
        .font_family(SANS)
        .multiline_text_alignment(TextAlignment::Center)
        .frame_height_aligned(44.0, Alignment::Center)
        .frame_max(WIDE.0, WIDE.1, Alignment::Center)
        .corner_radius(22.0)
        .border(LINE_2, 1.0)
        .on_click(action)
}
