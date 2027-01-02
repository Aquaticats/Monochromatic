//! What:
//!     The shapes the size choice reads and answers.
//! Why:
//!     One record of a job,
//!     the sizes a provider offers and the chosen
//!     size with its reason and line travel between the caller that
//!     reads them and the files that choose between them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RunRecord = { ... }; type ProviderSize = ...; type RunSizeChoice = ...;
//! ```

/// What:
///     One size a rented provider offers,
///     as far as the choice needs it.
/// Why:
///     The provider's catalogue bounds how far the choice may move;
///     its memory numbers never enter the choice,
///     so only the
///     processor count stands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProviderSize = { vcpus: number; memoryGiB?: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ProviderSize {
    /// Virtual CPUs the size has,
    /// as stated,
    /// damaged values included:
    /// the offered-count rule below reads only whole numbers of it.
    pub vcpus: f64,
}

/// What:
///     Why a size was chosen,
///     in a word a log or report can carry.
/// Why:
///     The line and the next reader name the rule that chose,
///     not only the numbers it chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SizeChoiceReason = 'no-history' | 'cheapest-record' | 'smaller-neighbour' | 'larger-neighbour';
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SizeChoiceReason {
    /// No usable record of the job stands in the compared currency.
    NoHistory,
    /// The cheapest recorded size is taken again as it stands.
    CheapestRecord,
    /// Half the cheapest size is tried next time.
    SmallerNeighbour,
    /// Double the cheapest size is tried next time.
    LargerNeighbour,
}

/// What:
///     The size chosen from a job's run records,
///     why,
///     and its plain line.
/// Why:
///     The caller asks the provider for these numbers and prints the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunSizeChoice = { vcpus: number; memoryGiB: number; reason: SizeChoiceReason; line: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SizeChoice {
    /// Virtual CPUs to ask the provider for.
    pub vcpus: f64,
    /// Memory to ask the provider for,
    /// in whole gibibytes.
    pub memory_gib: f64,
    /// Rule that chose the size.
    pub reason: SizeChoiceReason,
    /// One plain line naming the size,
    /// its numbers and how to name another.
    pub line: String,
}

/// What:
///     One record of a job,
///     cut to the fields the size choice reads.
/// Why:
///     Until the record folder of the crate carries the saved record
///     itself,
///     this holds the same fields in the same shape:
///     a field
///     the stored record did not state stays absent,
///     and a damaged
///     number arrives as `NaN` so every check below rejects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunRecord = { status: number; cost?: { amount: number; currency: string }; size?: { vcpus?: number; memoryGiB?: number }; usage: { averageProcessors: number; highestProcessors: number; peakMemoryBytes: number; memoryKills?: number }; setupSeconds: number; commandSeconds: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RecordForSizeChoice {
    /// Command exit status the run carried,
    /// absent when not stated.
    pub status: Option<f64>,
    /// What the run cost,
    /// absent when no price was known.
    pub cost: Option<RecordCost>,
    /// Size facts the create knew,
    /// absent when it knew none.
    pub size: Option<RecordSize>,
    /// What the job used,
    /// absent when the record stated no object.
    pub usage: Option<RecordUsage>,
    /// Seconds spent on machine setup and guest preparation.
    pub setup_seconds: Option<f64>,
    /// Seconds the caller's command ran.
    pub command_seconds: Option<f64>,
}

/// What:
///     The hourly price a record keeps.
/// Why:
///     The choice compares costs in one currency only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunMachineHourlyPrice = { amount: number; currency: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RecordCost {
    /// Hourly amount the create priced the machine at.
    pub amount: Option<f64>,
    /// Currency the amount is stated in.
    pub currency: Option<String>,
}

/// What:
///     The size facts a record keeps.
/// Why:
///     The choice reads the processor count of a record and the memory
///     its machine had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordSize = { vcpus?: number; memoryGiB?: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RecordSize {
    /// Virtual CPUs the machine was made with.
    pub vcpus: Option<f64>,
    /// Memory the machine was made with,
    /// in gibibytes.
    pub memory_gib: Option<f64>,
}

/// What:
///     The measured numbers of a record the size choice reads.
/// Why:
///     Processor use decides whether a neighbour is tried and memory
///     decides how much a machine is asked to have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunUsage = { averageProcessors: number; highestProcessors: number; peakMemoryBytes: number; memoryKills?: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RecordUsage {
    /// Average processors busy over setup and command.
    pub average_processors: Option<f64>,
    /// Highest average processors busy over any minute window.
    pub highest_processors: Option<f64>,
    /// Highest memory the guest held,
    /// in bytes.
    pub peak_memory_bytes: Option<f64>,
    /// Processes killed for memory while the command ran.
    pub memory_kills: Option<f64>,
}
