//! What:
//! The pin read of a run:
//! which toolchains the checkouts and workspaces pin,
//! read only when a selected mechanism asks.
//! Why:
//! A run that judges no toolchain reads no pin file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pinsForRun(order: Mechanism[], checkouts: string[], settings: string, base: string | undefined, fallback: string, deadline: Deadline, writesRecords: boolean): [Pins, string[]]
//! ```

/// Import the question whether one mechanism consults pins.
/// What:
///     A function of the walk this file belongs to.
/// Why:
///     The same answer decides when the walk reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mechanismUsesPins } from '../lean_run.ts'
/// ```
use super::mechanism_uses_pins;
/// Import the mechanisms of a run.
/// What:
///     An enum.
/// Why:
///     The selected ones are asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mechanism } from '../lean_run.ts'
/// ```
use super::Mechanism;
/// Import the run's deadline.
/// What:
///     A struct holding the moment the run ends.
/// Why:
///     Reading pins stops there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from '../lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// Import the pin set.
/// What:
///     The toolchain names that are pinned and the files that could not be read.
/// Why:
///     It is what this file answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pins } from '../lean_rustup_toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::Pins;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed path.
/// Why:
///     The settings file and the base are only looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` is a path the holder owns.
/// Why:
///     The list of checkouts holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::PathBuf;

/// What:
/// `fn order_uses_pins(order: &[Mechanism]) -> bool` says whether any selected mechanism consults the pin set.
/// Why:
/// The records,
/// Podman and units mechanisms do not,
/// so a run that selects only those keeps no pin read before them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const orderUsesPins = (order: Mechanism[]): boolean => order.includes('toolchains');
/// ```
fn order_uses_pins(order: &[Mechanism]) -> bool {
    for mechanism in order {
        if mechanism_uses_pins(*mechanism) {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn pins_for_run(order, checkouts, settings, base, fallback_settings, deadline, writes_records) -> (Pins, Vec<String>)` reads the pin set and the folders that blocked checks for a run.
/// Why:
/// Every run that consults pins reads them once,
/// and a run that consults no pins reads no pin file and names no blocked folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsForRun(order: Mechanism[], checkouts: string[], settings: string, base: string | undefined, fallback: string, deadline: Deadline, writesRecords: boolean): [Pins, string[]]
/// ```
pub(super) fn pins_for_run(
    order: &[Mechanism],
    checkouts: &[PathBuf],
    settings: &Path,
    base: Option<&Path>,
    fallback_settings: &Path,
    deadline: &Deadline,
    writes_records: bool,
) -> (Pins, Vec<String>) {
    if !order_uses_pins(order) {
        return (
            Pins::from_names(&std::collections::HashSet::new()),
            Vec::new(),
        );
    }
    return crate::lean_rustup_toolchains::pins_and_blocked_folders(
        checkouts,
        settings,
        base,
        fallback_settings,
        Some(deadline),
        writes_records,
    );
}
