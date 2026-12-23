//! Haymaker's fight simulation. No rendering, no platform: feed it inputs, read
//! back actors and events.

pub mod ai;
pub mod art;
pub mod bot;
pub mod data;
pub mod kit;
pub mod sim;
pub mod practice;
pub mod stage;

pub use data::{Files, GameData};
pub use sim::*;
