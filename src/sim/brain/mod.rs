//! Programmable brain VM.
//! Submodules: `ops` (Op/Program/Action), `vm` (Brain execution engine).

pub mod ops;
pub mod vm;

pub use ops::Op;
pub use vm::Brain;
