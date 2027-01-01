//! What:
//!     Reads every number a Linux computer reports about itself.
//!     A "crate" is one Rust library or program,
//!     and this file is the front door of this one,
//!     like an `index.ts`.
//! Why:
//!     The window that draws the numbers knows nothing about where they come from,
//!     and another program can read them without a window.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_line.rs`:
//!   what one number is called and counts
//! - `sheet_of_readings.rs`:
//!   the numbers of one moment
//! - `speed_from_a_counter.rs`:
//!   counters into speeds
//! - `folders_of_the_kernel.rs`:
//!   small readers of the kernel's files
//! - `equal_names.rs`:
//!   numbers after names that are there more than once
//! - `processor.rs`:
//!   the use and clock speed of the processor and its threads
//! - `load_and_pressure.rs`:
//!   the load and how long programs waited
//! - `zfs_cache.rs`:
//!   the memory ZFS keeps what it read in
//! - `memory.rs`:
//!   what fills the memory and the swap space
//! - `disks.rs`:
//!   the speed and operations of disks
//! - `network.rs`:
//!   the speed and errors of network connections
//! - `used_space.rs`:
//!   how full pools and disks are
//! - `graphics_cards.rs`:
//!   the use and memory of graphics cards
//! - `highest_temperature_of_a_processor.rs`:
//!   how hot a processor may get
//! - `limit_of_a_sensor.rs`:
//!   the highest number of a sensor
//! - `sensor_chip.rs`:
//!   what a sensor chip measures,
//!   in words a person knows
//! - `asking_a_slow_device.rs`:
//!   reads that one slow device cannot hold up
//! - `sensors.rs`:
//!   temperatures,
//!   fans,
//!   power and clock speeds of sensor chips
//! - `everything.rs`:
//!   every reader together
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { type FirstGraph, FirstPlace, type Line, Part, Shows, type Unit } from './a_line.ts';
//! export { type Reading, type Sheet } from './sheet_of_readings.ts';
//! export { Everything } from './everything.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

// `mod name;` pulls the file `name.rs` into the crate; without it the file is not compiled.
/// A stand-in for the kernel's files.
#[cfg(test)]
mod a_kernel_for_tests;
/// The description of a line.
mod a_line;
/// Reads that one slow device cannot hold up.
mod asking_a_slow_device;
/// Disks.
mod disks;
/// Numbers after equal names.
mod equal_names;
/// Every reader together.
mod everything;
/// Small readers of the kernel's files.
mod folders_of_the_kernel;
/// Graphics cards.
mod graphics_cards;
/// How hot a processor may get.
mod highest_temperature_of_a_processor;
/// The highest number of a sensor.
mod limit_of_a_sensor;
/// The load and waiting.
mod load_and_pressure;
/// The memory.
mod memory;
/// The network.
mod network;
/// The processor.
mod processor;
/// What a sensor chip is called.
mod sensor_chip;
/// Sensor chips.
mod sensors;
/// The numbers of one moment.
mod sheet_of_readings;
/// Counters into speeds.
mod speed_from_a_counter;
/// Used space.
mod used_space;
/// ZFS's cache.
mod zfs_cache;

// `pub use` hands an item on under this crate's own name, like `export { ... } from`.
/// What a line is.
pub use crate::a_line::{
    FirstGraph,
    FirstPlace,
    Line,
    Part,
    Shows,
    Unit,
};
/// The reader of everything.
pub use crate::everything::Everything;
/// The sheet it fills.
pub use crate::sheet_of_readings::{
    Reading,
    Sheet,
};
