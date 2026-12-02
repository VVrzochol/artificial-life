//! Rendering layer: grid lines, organism sprites, draw state.
//! Submodules: `draw` (DrawState, DrawMode, brush cursor), `grid` (grid lines), `organisms` (sprite pooling).

pub mod draw;
pub mod grid;
pub mod organisms;

pub use draw::{DrawMode, DrawState};
pub use organisms::{EyePupil, PupilPool, RenderCell, RenderPool};
