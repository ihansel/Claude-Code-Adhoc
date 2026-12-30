//! The game as data. Everything a designer touches is declared here and lives
//! in `data/*.jsonc`; the simulation never hard-codes a character or a stage.

pub(crate) use haymaker_forge::clip::{parse_jsonc, Library};
pub(crate) use haymaker_forge::look::{Kin, Look};
pub(crate) use serde::{Deserialize, Serialize};
pub(crate) use serde_json::Value;
pub(crate) use std::collections::BTreeMap;

include!(concat!(env!("OUT_DIR"), "/files.rs"));

pub(crate) fn one() -> f32 {
    1.0
}

mod tuning;
mod moves;
mod fighter;
mod item;
mod stage;
mod hazard;
mod story;
mod load;
pub use tuning::*;
pub use moves::*;
pub use fighter::*;
pub use item::*;
pub use stage::*;
pub use hazard::*;
pub use story::*;
pub use load::*;
