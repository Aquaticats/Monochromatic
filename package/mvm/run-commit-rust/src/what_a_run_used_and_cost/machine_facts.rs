//! What:
//!     The price,
//!     size and machine facts a create already knows,
//!     and the size facts a saved record keeps.
//! Why:
//!     The summary,
//!     the advice and the record read the same numbers the create priced its machine at.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // machine-facts.ts and the record's size field
//! ```

/// What:
///     One hourly price in the currency its provider stated.
/// Why:
///     The cost clause and the record keep the amount and the currency together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunMachineHourlyPrice = { amount: number; currency: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct HourlyPrice {
    /// Hourly amount the create priced the machine at.
    pub amount: f64,
    /// Currency the amount is stated in.
    pub currency: String,
}

/// What:
///     The size and price facts of one created machine.
/// Why:
///     The summary names every size number the create knew and the record keeps them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunMachineSize = { vcpus?: number; memoryGiB?: number; name?: string; hourlyPrice?: RunMachineHourlyPrice };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RunMachineSize {
    /// Virtual CPUs the machine was made with.
    pub vcpus: Option<f64>,
    /// Memory the machine was made with,
    /// in gibibytes.
    pub memory_gib: Option<f64>,
    /// Provider's own name for the size.
    pub name: Option<String>,
    /// Hourly price the create's line named.
    pub hourly_price: Option<HourlyPrice>,
}

/// What:
///     The machine facts the create answered that a report reads.
/// Why:
///     The provider's side knows the kind,
///     rental and size,
///     and hands only these in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CreatedMachineFacts = Pick<CreatedMachine, 'machineKind' | 'rental' | 'size'>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct CreatedMachineFacts {
    /// Whether the machine was a container or a virtual machine.
    pub machine_kind: Option<String>,
    /// Whether it was rented as spot or on-demand.
    pub rental: Option<String>,
    /// Size and price facts the create knew.
    pub size: Option<RunMachineSize>,
}

/// What:
///     The size facts a saved record keeps.
/// Why:
///     A record drops the hourly price but keeps every size number the create knew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordSize = { vcpus?: number; memoryGiB?: number; name?: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RecordSize {
    /// Virtual CPUs the machine was made with.
    pub vcpus: Option<f64>,
    /// Memory the machine was made with,
    /// in gibibytes.
    pub memory_gib: Option<f64>,
    /// Provider's own name for the size.
    pub name: Option<String>,
}
