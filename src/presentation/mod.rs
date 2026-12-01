//! How the experiment looks and what a visitor can do to it.
//!
//! | File | What it holds |
//! |---|---|
//! | `bench.rs` | The views: the page in three columns, its keys and readings |
//! | `bench_vm.rs` | The view model the views share |
//! | `ground.rs` | The floor of the page, which also measures the window |
//! | `plate.rs` | The Petri dish: the box that paints the mold and takes the hand |
//! | `strings.rs` | Every word the page says, in Portuguese |

pub mod bench;
pub mod bench_vm;
pub mod ground;
pub mod plate;
pub mod strings;
