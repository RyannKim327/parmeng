//! Parmbel — simulation, rendering and UI for the cozy pixel farm prototype.
//!
//! The binary in `main.rs` is intentionally thin: it owns the window loop,
//! while every system here is a reusable library module that can also be
//! exercised headlessly by the tests.

pub mod animals;
pub mod config;
pub mod data;
pub mod economy;
pub mod farming;
pub mod game;
pub mod input;
pub mod pests;
pub mod player;
pub mod render;
pub mod rng;
pub mod sprites;
pub mod ui;
pub mod vehicle;
pub mod world;

#[cfg(test)]
mod tests;
