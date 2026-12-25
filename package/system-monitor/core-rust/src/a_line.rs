//! What:
//!     One number that is read again and again,
//!     and what has to be known to draw it as a line:
//!     its name,
//!     its unit and the graph it starts in.
//! Why:
//!     Every reader of this crate describes its numbers the same way,
//!     so a program can draw a sensor it has never heard of.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Unit = 'percent' | 'bytes' | 'bytesPerSecond' | 'perSecond' | 'celsius' | 'megahertz' | 'watts' | 'rpm' | 'tasks';
//! export type Line = { key: string; name: string; about: string; unit: Unit; addsUpTo?: string; ... };
//! ```

/// What:
///     What a number counts.
///     An `enum` is a type with a fixed list of values,
///     like a union of string literals.
///     `#[derive(...)]` writes the usual functions for it:
///     `Clone` and `Copy` make it copy like a number,
///     `Debug` prints it in tests,
///     `PartialEq` and `Eq` allow `==`.
/// Why:
///     Lines of one graph share one scale,
///     so only lines of the same unit can be merged,
///     and the unit decides how a value is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Unit = 'percent' | 'bytes' | ...;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// Hundredths of a whole.
    Percent,
    /// An amount of memory or disk space.
    Bytes,
    /// An amount moved in one second.
    BytesPerSecond,
    /// How often something happened in one second.
    TimesPerSecond,
    /// A temperature.
    Celsius,
    /// A clock speed.
    Megahertz,
    /// Electrical power.
    Watts,
    /// The speed of a fan.
    TurnsPerMinute,
    /// Programs that run or wait to run,
    /// which is what the load counts.
    Tasks,
}

/// What:
///     The graph a line is drawn in until a person arranges it otherwise.
///     `String` is text this record owns;
///     its sibling `&str` only points at text that lives elsewhere.
/// Why:
///     Lines that belong together,
///     like the two directions of a network card,
///     start in one graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstGraph = { key: string; title: string; stacked: boolean; place: number };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstGraph {
    /// Lines with the same key start in the same graph.
    pub key: String,
    /// What a person reads over the graph.
    pub title: String,
    /// Whether its lines start on top of each other.
    pub stacked: bool,
    /// Graphs with a smaller number come first;
    /// equal ones keep the order they were found in.
    /// `u32` is a whole number that cannot be negative;
    /// its siblings `u8` and `u16` are too small for a thread's number on top of a group's.
    pub place: u32,
}

/// What:
///     The description of one line,
///     without its values.
/// Why:
///     It is written once,
///     when the number is first seen,
///     while values come every second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Line = { key: string; name: string; ... };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The same for the same sensor after a restart,
    /// because a saved arrangement names lines by it.
    pub key: String,
    /// The name inside a graph,
    /// like `Down`.
    pub name: String,
    /// What the number belongs to when the title does not say it,
    /// like the model of a disk.
    pub about: String,
    /// What the number counts.
    pub unit: Unit,
    /// What:
    ///     The name of the sum of lines like this one,
    ///     or `None` when a sum would mean nothing,
    ///     as with temperatures.
    ///     `Option<T>` is `T | undefined`.
    ///     `&'static str` is text built into the program.
    /// Why:
    ///     Only lines with the same sum may be drawn on top of each other.
    pub adds_up_to: Option<&'static str>,
    /// How many lines' worth of graphs like this make the whole:
    /// the number of threads for the use of one thread,
    /// and 1 for everything else.
    pub shares_of_the_whole: u32,
    /// Whether this is space that can fill up,
    /// which a person may want in percent.
    pub is_used_space: bool,
    /// What:
    ///     Whether this is the number a person looks for first in its graph.
    /// Why:
    ///     All memory that is not free includes caches,
    ///     which are given back when a program asks.
    ///     The number that matters is what programs hold.
    ///     Most graphs have no such line:
    ///     their sum or their highest line comes first.
    pub is_headline: bool,
    /// Where it is drawn at first.
    pub first_graph: FirstGraph,
}

/// What:
///     The places of the groups of graphs in the first arrangement.
///     `const` is a value known when the program is built.
/// Why:
///     A person looks for the totals first.
///     The threads come after them,
///     because a processor can have hundreds.
///     A group's number leaves room after it for one graph for each thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const place = { processor: 0, memory: 10, ... } as const;
/// ```
pub mod place {
    /// The use of the whole processor.
    pub const PROCESSOR: u32 = 0;
    /// What fills the memory.
    pub const MEMORY: u32 = 10;
    /// The swap space in use.
    pub const SWAP: u32 = 20;
    /// The use of graphics cards.
    pub const GRAPHICS_USE: u32 = 30;
    /// The memory of graphics cards.
    pub const GRAPHICS_MEMORY: u32 = 40;
    /// How full pools and disks are.
    pub const USED_SPACE: u32 = 50;
    /// The programs that run or wait.
    pub const LOAD: u32 = 60;
    /// The speed of disks.
    pub const DISK_SPEED: u32 = 70;
    /// The speed of network connections.
    pub const NETWORK_SPEED: u32 = 80;
    /// Temperatures.
    pub const TEMPERATURE: u32 = 90;
    /// The use of each thread.
    pub const THREAD_USE: u32 = 1_000;
    /// The clock speed of each thread.
    pub const THREAD_CLOCK: u32 = 100_000;
    /// The power of graphics cards.
    pub const GRAPHICS_POWER: u32 = 200_000;
    /// The clock speeds of graphics cards.
    pub const GRAPHICS_CLOCK: u32 = 200_010;
    /// The speed of fans.
    pub const FAN: u32 = 200_020;
    /// The time programs waited for something scarce.
    pub const PRESSURE: u32 = 200_030;
    /// What moves in and out of swap.
    pub const SWAP_TRAFFIC: u32 = 200_040;
    /// The operations of disks.
    pub const DISK_OPERATIONS: u32 = 200_050;
    /// The errors of network connections.
    pub const NETWORK_ERRORS: u32 = 200_060;
    /// The memory ZFS keeps what it read in.
    pub const ZFS_CACHE: u32 = 200_070;
}
