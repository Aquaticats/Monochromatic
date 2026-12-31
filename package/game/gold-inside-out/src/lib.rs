//! A faux 3D plane game:
//! the land is a height map drawn per pixel,
//! everything that moves is a picture.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

pub mod cards;
pub mod frames;
pub mod game;
pub mod input;
pub mod maths;
pub mod realtime;
pub mod render;
pub mod show;
pub mod settings;
pub mod start;
pub mod touch;
pub mod trial;
pub mod tuning;
pub mod ui;
pub mod world;
