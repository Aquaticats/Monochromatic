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

/// Import the lenient stored-field readers.
/// What:
///     `as_number_or_zero` and `as_text_or_empty` answer zero or empty
///     text for a stored field of the wrong kind.
///     Their siblings are the strict readers,
/// which fail the whole record instead.
/// Why:
///     A stored price with a mistyped field still reads,
///     as today's reader answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // typeof value === 'number' ? value : 0
/// ```
use crate::what_a_run_used_and_cost::numbers::{
    as_number_or_zero,
    as_optional_number,
    as_optional_text,
    as_text_or_empty,
};
/// Import the record JSON traits.
/// What:
///     `Serialize` and `Deserialize` spell these facts as the JSON
///     objects a record file stores and read them back.
/// Why:
///     One definition carries the field names for the writer and the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunMachineHourlyPrice = { amount: number; currency: string };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     One hourly price in the currency its provider stated.
/// Why:
///     The cost clause and the record keep the amount and the currency together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunMachineHourlyPrice = { amount: number; currency: string };
/// ```
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HourlyPrice {
    /// Hourly amount the create priced the machine at.
    #[serde(default, deserialize_with = "as_number_or_zero")]
    pub amount: f64,
    /// Currency the amount is stated in.
    #[serde(default, deserialize_with = "as_text_or_empty")]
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
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RecordSize {
    /// Virtual CPUs the machine was made with.
    #[serde(
        default,
        deserialize_with = "as_optional_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub vcpus: Option<f64>,
    /// Memory the machine was made with,
    /// in gibibytes.
    #[serde(
        rename = "memoryGiB",
        default,
        deserialize_with = "as_optional_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub memory_gib: Option<f64>,
    /// Provider's own name for the size.
    #[serde(
        default,
        deserialize_with = "as_optional_text",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
}
