//! What:
//!  The registered fuzz targets and the dictionary each one reads.
//! Why:
//!  The option parser filters this list for `--targets`,
//!  and the campaign runs the chosen targets in this registration order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { targets, type FuzzTarget } from './fuzz-options.ts';
//! ```

/// What:
///  `FuzzTarget` is a record type with two borrowed string slices:
///  `name` is the libFuzzer target name and `dictionary` is the dictionary file name.
///  Its sibling `String` would allocate a copy for every static table entry.
/// Why:
///  Both fields come from the static registration table and never change,
///  so borrowing them keeps the table const and avoids allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzTarget = { readonly name: string; readonly dictionary: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FuzzTarget {
    /// What:
    ///  `name: &'static str` is a borrowed text baked into the binary (sibling `String`).
    /// Why:
    ///  It names the target executable and corpus folder in every campaign command.
    pub name: &'static str,
    /// What:
    ///  `dictionary: &'static str` is a borrowed text naming the dictionary file (sibling `String`).
    /// Why:
    ///  The runner passes it as `-dict=/fuzz/dictionary/<dictionary>`.
    pub dictionary: &'static str,
}

/// What:
///  `TARGETS` is the ordered slice of every registered fuzz target (sibling `Vec<FuzzTarget>`).
/// Why:
///  A constant slice keeps registration order visible and needs no runtime construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targets: readonly FuzzTarget[] = [ ... ];
/// ```
pub const TARGETS: &[FuzzTarget] = &[
    FuzzTarget {
        name: "global_arguments",
        dictionary: "arguments.dict",
    },
    FuzzTarget {
        name: "config_loading",
        dictionary: "arguments.dict",
    },
    FuzzTarget {
        name: "config_schema",
        dictionary: "config_schema.dict",
    },
    FuzzTarget {
        name: "wrapper_controls",
        dictionary: "controls.dict",
    },
    FuzzTarget {
        name: "batch_reply",
        dictionary: "batch_reply.dict",
    },
    FuzzTarget {
        name: "stage_listing",
        dictionary: "stage_listing.dict",
    },
    FuzzTarget {
        name: "rules_file",
        dictionary: "rules_file.dict",
    },
    FuzzTarget {
        name: "final_newline",
        dictionary: "final_newline.dict",
    },
    FuzzTarget {
        name: "owner_records",
        dictionary: "owner_records.dict",
    },
    FuzzTarget {
        name: "index_lock_records",
        dictionary: "index_lock_records.dict",
    },
    FuzzTarget {
        name: "owner_claim_record",
        dictionary: "owner_claim_record.dict",
    },
    FuzzTarget {
        name: "dependent_version",
        dictionary: "dependent_version.dict",
    },
    FuzzTarget {
        name: "linter_output",
        dictionary: "linter_output.dict",
    },
    FuzzTarget {
        name: "event_path",
        dictionary: "event_path.dict",
    },
    FuzzTarget {
        name: "linter_config",
        dictionary: "linter_config.dict",
    },
    FuzzTarget {
        name: "dbus_reply",
        dictionary: "dbus_reply.dict",
    },
    FuzzTarget {
        name: "commit_shape_log",
        dictionary: "commit_shape_log.dict",
    },
    FuzzTarget {
        name: "commit_shape_trace",
        dictionary: "commit_shape_trace.dict",
    },
    FuzzTarget {
        name: "policy_events",
        dictionary: "policy_events.dict",
    },
    FuzzTarget {
        name: "gate_record",
        dictionary: "gate_record.dict",
    },
    FuzzTarget {
        name: "controls_record",
        dictionary: "controls_record.dict",
    },
];

/// What:
///  `target_is_registered` tells whether a target name appears in `TARGETS`.
/// Why:
///  `--targets` reports every requested name the campaign cannot run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetIsRegistered(name: string): boolean {
///   return targets.some((target) => target.name === name);
/// }
/// ```
pub(crate) fn target_is_registered(name: &str) -> bool {
    // What: `target` is one registration row examined in order.
    // Why:  The name must match a registered target exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const target of targets) { if (target.name === name) return true; }
    // ```
    for target in TARGETS {
        if target.name == name {
            return true;
        }
    }
    return false;
}
