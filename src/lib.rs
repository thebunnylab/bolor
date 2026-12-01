//! Bolor — let the mold decide the route.
//!
//! The page is a field and a panel. The field is alive: a slime mold
//! covers it, feels where the flux between the cities passes, and keeps
//! only the ways that are worth their length.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`application`] | The experiment: the mold's model and the culture on the plate. No views. |
//! | [`presentation`] | The page: views, their view model, the plate's picture, and the words. |
//!
//! The code is in English. The words a visitor reads are Portuguese or
//! English, and they live in one file: [`presentation::strings`].

#![forbid(unsafe_code)]

pub mod application;
pub mod presentation;

use bunny_ui::prelude::*;

/// The root: it owns the view model, and hands it to the page. `main`
/// mounts it; the derive wrote `root()`.
#[derive(Component, Clone, Copy)]
pub struct Root;

impl View for Root {
    fn body(self) -> impl View {
        // the page opens in the language the reader asked their system for
        let language = presentation::strings::Language::of(&environment::<Locale>());
        let vm = view_model(move || presentation::bench_vm::BenchViewModel::new(language));
        presentation::bench::page(vm)
    }
}

/// What Studio and `bunny preview` show while you work.
#[bunny_ui::preview]
fn root_preview() -> impl View {
    root()
}
