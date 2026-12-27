//! What:
//!     Reads every number of this computer into one sheet.
//! Why:
//!     A program calls one function each second
//!     and does not have to know which numbers there are.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Everything { read(): Sheet }
//! ```

/// The reader of disks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Disks } from './disks.ts';
/// ```
use crate::disks::Disks;
/// Where the kernel's files are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::KernelFolders;
/// The reader of graphics cards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GraphicsCards } from './graphics_cards.ts';
/// ```
use crate::graphics_cards::GraphicsCards;
/// The reader of the load and of waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoadAndPressure } from './load_and_pressure.ts';
/// ```
use crate::load_and_pressure::LoadAndPressure;
/// The reader of the memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Memory } from './memory.ts';
/// ```
use crate::memory::Memory;
/// The reader of the network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Network } from './network.ts';
/// ```
use crate::network::Network;
/// The reader of the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Processor } from './processor.ts';
/// ```
use crate::processor::Processor;
/// The reader of sensor chips.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sensors } from './sensors.ts';
/// ```
use crate::sensors::Sensors;
/// The sheet the readings go to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Sheet } from './sheet_of_readings.ts';
/// ```
use crate::sheet_of_readings::Sheet;
/// The reader of used space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UsedSpace } from './used_space.ts';
/// ```
use crate::used_space::UsedSpace;
/// What:
///     `Instant` is a moment on a clock that never goes back.
/// Why:
///     Speeds are divided by the time that really passed;
///     the clock on the wall can be set while the program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///     Every reader with what it remembers,
///     and the sheet they write to.
/// Why:
///     Most readers need their last look to tell a speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Everything { #processor = new Processor(); ...; #sheet = new Sheet(); }
/// ```
#[derive(Default)]
pub struct Everything {
    /// Where the kernel's files are.
    folders: KernelFolders,
    /// When the last look was.
    last: Option<Instant>,
    /// The processor and its threads.
    processor: Processor,
    /// The load and waiting.
    load_and_pressure: LoadAndPressure,
    /// The memory,
    /// swap and ZFS's cache.
    memory: Memory,
    /// Graphics cards.
    graphics_cards: GraphicsCards,
    /// Used space.
    used_space: UsedSpace,
    /// Disks.
    disks: Disks,
    /// The network.
    network: Network,
    /// Sensor chips.
    sensors: Sensors,
    /// The sheet.
    sheet: Sheet,
}

/// What:
///     Tells the log how long each reader took,
///     with `RUST_LOG=debug`.
/// Why:
///     A device that is slow to answer delays all readers behind it.
struct Steps {
    /// When the present step began.
    since: Instant,
}

/// The methods of the steps.
impl Steps {
    /// The first step begins now.
    fn start() -> Self {
        return Self {
            since: Instant::now(),
        };
    }

    /// The step with this name is over,
    /// and the next one begins.
    fn done(
        &mut self,
        reader: &str,
    ) {
        let now: Instant = Instant::now();
        tracing::debug!(reader, took = ?now.duration_since(self.since), "read");
        self.since = now;
    }
}

/// The methods of the reader of everything.
impl Everything {
    /// What:
    ///     Reads everything once.
    ///     Speeds are missing from the first sheet,
    ///     because they need two looks.
    /// Why:
    ///     The caller decides how often to look.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(): Sheet
    /// ```
    pub fn read(&mut self) -> &Sheet {
        let now: Instant = Instant::now();
        // `replace` stores this moment and hands back the last one.
        let seconds: f64 = match self.last.replace(now) {
            Some(before) => now.duration_since(before).as_secs_f64(),
            None => 0.0,
        };
        self.sheet.start_a_new_moment();
        let mut steps: Steps = Steps::start();
        self.processor.read(&self.folders, &mut self.sheet);
        steps.done("processor");
        self.memory.read(&self.folders, seconds, &mut self.sheet);
        steps.done("memory");
        self.graphics_cards.read(&self.folders, &mut self.sheet);
        steps.done("graphics cards");
        self.used_space.read(&self.folders, &mut self.sheet);
        steps.done("used space");
        self.load_and_pressure
            .read(&self.folders, seconds, &mut self.sheet);
        steps.done("load and pressure");
        self.disks.read(&self.folders, seconds, &mut self.sheet);
        steps.done("disks");
        self.network.read(&self.folders, seconds, &mut self.sheet);
        steps.done("network");
        self.sensors
            .read(&self.folders, &self.graphics_cards.names(), &mut self.sheet);
        steps.done("sensors");
        return &self.sheet;
    }

    /// What:
    ///     What this computer has and cannot be read,
    ///     as a sentence for a person,
    ///     told once.
    /// Why:
    ///     A graph that is simply not there looks like a fault nobody noticed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeMissing(): string | undefined
    /// ```
    pub fn take_missing(&mut self) -> Option<String> {
        return self.used_space.take_missing();
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "everything_tests.rs"]
mod tests;
