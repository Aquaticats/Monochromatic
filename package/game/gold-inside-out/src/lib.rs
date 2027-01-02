//! A faux 3D plane game:
//! the land is a height map drawn per pixel,
//! everything that moves is a picture.
//!
//! What:
//!     The library root of the game:
//!     it lists every module that the game and its tests can use.
//! Why:
//!     Rust only compiles a source file when the crate root declares it with `mod`,
//!     so this list is where every part of the game joins the library.
//!     The desktop program in `src/main.rs`,
//!     the headless tools in `src/bin` and the tests all import from here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './cards';
//! export * from './frames';
//! // ...and so on for every other module below.
//! ```
/// What:
///     `pub mod cards;` declares a module named `cards`,
///     whose code lives in the file `src/cards.rs`,
///     and makes it visible outside this crate.
///     In Rust a file is not automatically part of the program:
///     `mod` links it to its parent module,
///     and `pub` is like exporting everything public from it.
/// Why:
///     Without this line `src/cards.rs` would never be compiled,
///     and the graphics card choice would not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './cards';
/// ```
pub mod cards;
/// Measures how evenly frames arrive and reports it when the game closes.
pub mod frames;
/// The rules of the fight:
/// the same with or without a window,
/// sixty steps per second.
pub mod game;
/// Turns keys,
/// mouse,
/// gamepad and touches into what the pilot asks for.
pub mod input;
/// The deterministic sine,
/// cosine and power functions that give the same bits on every computer.
pub mod maths;
/// Asks the Linux desktop for real time for the two threads that make each picture.
pub mod realtime;
/// The shaders and the data that feeds them.
pub mod render;
/// Turns the rules' state into the picture of this frame:
/// planes,
/// machines,
/// shots,
/// smoke and light.
pub mod show;
/// The player's picture choices,
/// kept in a small text file between games.
pub mod settings;
/// Builds the app and its plugins for a computer and for a phone.
pub mod start;
/// Fingers on a phone screen:
/// the stick,
/// the speed lever,
/// the bomb button and touching a target.
pub mod touch;
/// Plays whole games without a window,
/// on all cores,
/// and counts what happened.
pub mod trial;
/// Every number worth changing,
/// in one place.
pub mod tuning;
/// What lies over the picture:
/// the flight instruments,
/// the menus and the shop.
pub mod ui;
/// The valley:
/// how it is grown,
/// what stands on it and the scars of the fight.
pub mod world;
