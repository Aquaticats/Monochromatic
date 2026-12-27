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
/// type FirstGraph = { key: string; title: string; stacked: boolean; startsHidden: boolean; place: FirstPlace };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstGraph {
    /// Lines with the same key start in the same graph.
    pub key: String,
    /// What a person reads over the graph.
    pub title: String,
    /// Whether its lines start on top of each other.
    pub stacked: bool,
    /// What:
    ///     Whether the graph starts hidden.
    /// Why:
    ///     A number that helps once a year is there for that day,
    ///     and takes no place on the page until then.
    pub starts_hidden: bool,
    /// Where the graph stands at first.
    pub place: FirstPlace,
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
///     The part of the computer a graph is about,
///     in the order of the page.
///     `PartialOrd` and `Ord` allow `<`:
///     a value that is listed earlier is the smaller one.
/// Why:
///     A person looks for the totals first.
///     The threads come last,
///     because a processor can have hundreds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARTS = ['processor', 'memory', 'graphicsCard', ...] as const; // compared by their index
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// The processor as a whole.
    #[default]
    Processor,
    /// The memory,
    /// its modules and swap.
    Memory,
    /// A graphics card.
    GraphicsCard,
    /// How full pools and disks are.
    UsedSpace,
    /// A disk.
    Disk,
    /// A network connection.
    Network,
    /// The connection of the computer with itself.
    Loopback,
    /// The motherboard and every chip that belongs to nothing else here.
    Board,
    /// The memory ZFS keeps what it read in.
    ZfsCache,
    /// One thread of the processor.
    Thread,
}

/// What:
///     What a graph shows of its device,
///     in the order of the page.
/// Why:
///     Every device tells its use first and its rarer numbers last,
///     so two graphics cards can be read the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWS = ['use', 'amount', 'speed', ...] as const; // compared by their index
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shows {
    /// How busy it is.
    #[default]
    Use,
    /// How much of it is taken.
    Amount,
    /// How much it moves.
    Speed,
    /// How often it is asked.
    Operations,
    /// What went wrong.
    Errors,
    /// Its temperature.
    Temperature,
    /// Its clock speed.
    Clock,
    /// The clock speed of the memory on it.
    MemoryClock,
    /// Its power.
    Power,
    /// Its fans.
    Fan,
    /// The programs that wait for it.
    Waiting,
}

/// What:
///     Where a graph stands on the page at first:
///     by the part of the computer,
///     then by the device,
///     then by what it shows.
///     Two places are compared field by field in this order.
/// Why:
///     Everything about one device stands together.
///     Each reader builds the place of its own graphs from what it knows,
///     and readers that know the same device by the same name need not know each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type FirstPlace = { part: Part; device: string; shows: Shows };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct FirstPlace {
    /// The part of the computer.
    pub part: Part,
    /// What:
    ///     The device among others of its kind:
    ///     the address of a graphics card,
    ///     the name of a disk or of a connection,
    ///     the number of a thread.
    ///     Empty text stands for all of them together and comes first.
    pub device: String,
    /// What the graph shows of it.
    pub shows: Shows,
}

/// The makers of a place.
impl FirstPlace {
    /// The place of a graph about one device.
    /// `impl Into<String>` takes borrowed text and text of its own.
    pub fn of(
        part: Part,
        device: impl Into<String>,
        shows: Shows,
    ) -> Self {
        return Self {
            part,
            device: device.into(),
            shows,
        };
    }

    /// What:
    ///     The place of a graph about one thread.
    ///     Zeros in front of the number make text sort like numbers.
    pub fn of_thread(
        number: usize,
        shows: Shows,
    ) -> Self {
        return Self::of(Part::Thread, format!("{number:05}"), shows);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "a_line_tests.rs"]
mod tests;
