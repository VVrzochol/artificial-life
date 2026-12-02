//! Bevy application, rendering, and input integration.
//! Simulation rules live in `sim` and must not depend on Bevy.
//!
//! Submodules: `core` (App, SimWorld), `camera`, `render`, `inspect`, `ui`.

mod camera;
mod core;
mod inspect;
mod render;
mod ui;

pub use core::run;
