//! Bolor — let the mold decide the route.
//!
//! The page is a field and a panel. The field is alive: a slime mold
//! covers it, feels where the flux between the cities passes, and keeps
//! only the ways that are worth their length.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`mold`] | The model: tubes, pressures, growth, and the measures of a network. No framework. |
//! | [`scene`] | The one mold of the page, its cities' names, and the hand's tools. |
//! | [`model`] | The view model: what the page shows of the mold, and its commands. |
//! | [`field`] | The box that paints the mold and takes the hand. |
//! | [`views`] | The components: the page, the panel and its cards. |

#![forbid(unsafe_code)]

pub mod field;
pub mod model;
pub mod mold;
pub mod scene;
pub mod views;

use bunny_ui::prelude::*;

/// The root: it owns the view model, and hands it to the page.
#[derive(Clone, Copy)]
struct Root;

impl View for Root {
    fn body(self) -> impl View {
        let vm = view_model(model::BolorModel::new);
        views::page(vm)
    }
}

/// The first view the app shows.
pub fn home() -> impl View {
    Root
}

/// What Studio and `bunny preview` show while you work.
#[bunny_ui::preview]
fn home_preview() -> impl View {
    home()
}
