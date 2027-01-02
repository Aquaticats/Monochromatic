//! What:
//!     The memory a rented machine is asked for when the caller names
//!     processors and no memory:
//!     one number per processor,
//!     written once for
//!     every place that rents.
//! Why:
//!     A caller's own `--memory` always wins;
//!     a request that names neither
//!     number keeps the default floors,
//!     4 vCPUs and 8 GiB,
//!     which this ratio
//!     gives as 4 times 2.

/// Memory each requested processor asks for,
/// in gibibytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_GIB_PER_VCPU = 2;
/// ```
const MEMORY_GIB_PER_VCPU: f64 = 2.0;

/// Answers the memory a request asks for,
/// in gibibytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryGiBForProcessors({ vcpus: 8 }); // 16
/// memoryGiBForProcessors({ memoryGiB: 4, vcpus: 8 }); // 4
/// ```
#[must_use]
pub fn memory_gib_for_processors(
    memory_gib: Option<f64>,
    vcpus: f64,
) -> f64 {
    // What: `??` becomes `match`; `Some` picks the named memory and `None`
    //       multiplies processors by the ratio.
    // Why:  a caller's own memory number always wins over the ratio.
    return match memory_gib {
        Some(named) => named,
        None => vcpus * MEMORY_GIB_PER_VCPU,
    };
}
