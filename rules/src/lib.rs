//! The game rules. They know nothing about the engine, screen, network or clock.
//!
//! [`round::advance`] moves a round forward by one step. [`game::Game`] adds the bots.

pub mod bots;
pub mod game;
pub mod geometry;
pub mod knowledge;
pub mod pace;
pub mod random;
pub mod ranking;
pub mod round;
pub mod tank;
pub mod tuning;
