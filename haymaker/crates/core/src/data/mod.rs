//! The game as data. Everything a designer touches is declared here and lives
//! in `kit/` and `games/<id>/`; the simulation never hard-codes a character or a stage.

pub use haymaker_forge::clip::parse_jsonc;
pub(crate) use haymaker_forge::clip::Library;
pub(crate) use haymaker_forge::look::{Kin, Look};
pub(crate) use serde::{Deserialize, Serialize};
pub(crate) use serde_json::Value;
pub(crate) use std::collections::BTreeMap;

include!(concat!(env!("OUT_DIR"), "/files.rs"));

pub(crate) fn one() -> f32 {
    1.0
}

mod name;
mod tuning;
mod moves;
mod fighter;
mod item;
mod stage;
mod hazard;
mod story;
mod shell;
mod style;
mod files;
mod shapes;
mod typed;
mod check;
mod load;
pub use name::*;
pub use tuning::*;
pub use moves::*;
pub use fighter::*;
pub use item::*;
pub use stage::*;
pub use hazard::*;
pub use story::*;
pub use shell::*;
pub use style::*;
pub use check::{CUES, MOODS, WAYS};
pub use files::*;
pub use typed::{typed, way, Step};
pub use load::*;
