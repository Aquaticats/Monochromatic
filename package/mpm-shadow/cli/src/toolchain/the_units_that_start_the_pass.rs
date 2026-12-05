//! What:
//! The two user unit files that make a manager start the cleanup pass when an install finishes:
//! a path unit that watches the marker an install leaves,
//! and the one-shot service that runs `prune` for the store the marker is in.
//! Why:
//! The owner chose on 2026-12-04 that a path unit starts the pass
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! the section "The owner's answer on what starts `mpm-shadow`'s cleanup pass",
//! lines 8308 to 8329):
//! "`mpm-shadow-prune.path` with `[Path]` and `PathExists=<store>/an-install-finished`,
//! `mpm-shadow-prune.service` with `[Service]`,
//! `Type=oneshot` and `ExecStart=<mpm-shadow> prune --toolchain`".
//! A run of one such pair in a container on 2026-12-04 showed what the manager does with them
//! (`doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md`):
//! a file that is there when the unit is enabled starts the service at once,
//! a file written during a pass starts the pass again as soon as that pass ends,
//! and a pass that fails and leaves the file stops at the service's own start limit,
//! so neither file types a duration,
//! a burst or a limit.
//! The texts are here and nowhere else,
//! because a control reads them and a person copies them into a bug report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-units-that-start-the-pass.ts
//! export const PATH_UNIT_NAME = 'mpm-shadow-prune.path';
//! export const SERVICE_UNIT_NAME = 'mpm-shadow-prune.service';
//! export function pathUnitText(marker: string): string
//! export function serviceUnitText(scope: Scope, program: string): string
//! ```

/// Imports the borrowed path type,
/// which is the shape a path takes as this module's argument,
/// whose owning sibling is `PathBuf`.
use std::path::Path;

/// Imports the name the exposure farm links the program under,
/// which is the one program name every sentence this tool prints tells a person to type.
use super::exposure::THE_PROGRAMS_OWN_NAME;
/// Imports the scope a unit is written for:
/// its kind decides the command,
/// and its store decides the marker.
use super::scope::{
    Scope,
    ScopeKind,
};

/// What:
/// The file name of the path unit that watches the marker.
/// Why:
/// The owner's answer names this unit as a proposal,
/// and `systemctl --user` is asked for exactly this name,
/// so the name stands in one place for the writer and the enable call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_UNIT_NAME = 'mpm-shadow-prune.path';
/// ```
pub const PATH_UNIT_NAME: &str = "mpm-shadow-prune.path";

/// What:
/// The file name of the one-shot service that runs the pass.
/// Why:
/// A path unit with no `Unit=` starts the service whose name is its own with the other suffix
/// (`systemd.path(5)`:
/// the value "defaults to a service that has the same name as the path unit,
/// except for the
/// suffix"),
/// so the two names differ only in the suffix and both stand here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_UNIT_NAME = 'mpm-shadow-prune.service';
/// ```
pub const SERVICE_UNIT_NAME: &str = "mpm-shadow-prune.service";

/// What:
/// `pub fn exposure_link(scope: &Scope) -> PathBuf` answers the path the account reaches the program by,
/// which is the farm link named `mpm-shadow`.
/// Why:
/// The unit's `ExecStart=` may never name a build folder:
/// a build goes away and the unit then fails on every trigger,
/// and the store repoints this link through the tool's `current` link on every install
/// (`package/mpm-shadow/cli/README.md`,
/// the paragraph about the farm carrying the running `mpm-shadow`),
/// so a later version move leaves the unit working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exposureLink(scope: Scope): string { return join(scope.exposureDir, THE_PROGRAMS_OWN_NAME) }
/// ```
pub fn exposure_link(scope: &Scope) -> std::path::PathBuf {
    // What: `.join(...)` builds the link's path inside the scope's exposure folder.
    // Why: the exposure folder differs by scope, and the link's own name is the program's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(scope.exposureDir, THE_PROGRAMS_OWN_NAME)
    // ```
    return scope.exposure_dir.join(THE_PROGRAMS_OWN_NAME);
}

/// What:
/// `pub fn path_unit_text(marker: &Path) -> String` builds the path unit's text.
/// Why:
/// `[Path] PathExists=` is the whole of what watches the store,
/// and `[Install] WantedBy=default.target` is the section `systemctl enable` reads to know which link to make:
/// the container run of 2026-12-04 shows the symlink it made under `default.target.wants`.
/// No duration and no burst is typed here,
/// because the manager's own defaults are the limits the record measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathUnitText = (marker: string): string => `[Path]\nPathExists=${marker}\n\n[Install]\nWantedBy=default.target\n`
/// ```
pub fn path_unit_text(marker: &Path) -> String {
    return format!(
        "# A marker an install leaves in the store starts the cleanup pass of that store.\n\
         # Written and enabled by `mpm-shadow service-install`; see `mpm-shadow prune --toolchain`.\n\
         [Path]\n\
         PathExists={marker}\n\n\
         [Install]\n\
         WantedBy=default.target\n",
        // What: `marker.display()` writes the path as text for the unit file, which is no line this tool prints.
        // Why: systemd reads this file, so the path stands here as the file's own bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // PathExists=${marker}
        // ```
        marker = marker.display(),
    );
}

/// What:
/// `pub fn service_unit_text(scope: &Scope, program: &Path) -> String` builds the one-shot service's text for the
/// scope the command runs in.
/// Why:
/// The command the pass runs has to name the scope whose store holds the marker:
/// a checkout's pass is `prune --toolchain` and starts in that checkout,
/// while the machine-wide pass is `prune --global --toolchain` and starts nowhere in particular,
/// since a plain `prune --toolchain` started from `/` finds no plan and refuses
/// (`package/mpm-shadow/cli/src/toolchain/scope.rs`,
/// `find_repo_root`).
/// `Type=oneshot` needs no `TimeoutStartSec=`:
/// the manager disables the start timeout for it,
/// which the container run of 2026-12-04 measured with a pass of 100 seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceUnitText(scope: Scope, program: string): string {
///   const command = scope.kind === 'repo' ? 'prune --toolchain' : 'prune --global --toolchain'
///   const directory = scope.kind === 'repo' ? `WorkingDirectory=${scope.root}\n` : ''
///   return `[Service]\nType=oneshot\n${directory}ExecStart=${program} ${command}\n`
/// }
/// ```
pub fn service_unit_text(
    scope: &Scope,
    program: &Path,
) -> String {
    // What: the two halves that differ by scope:
    //  the pass's own arguments,
    //  and the folder a checkout's command starts in.
    // Why: one text is built here for both scopes, so no second copy of the section can drift from this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [command, directory] = scope.kind === 'repo' ? ['prune --toolchain', `WorkingDirectory=${scope.root}\n`] : ['prune --global --toolchain', '']
    // ```
    let (arguments, working_directory): (&str, String) = match scope.kind {
        ScopeKind::Repo => (
            "prune --toolchain",
            format!(
                "WorkingDirectory={}\n",
                // What: `scope.root.display()` writes the checkout's own root as the unit's working folder.
                // Why: the pass looks for the plan upward from where it starts, and the unit file is no printed line.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // `WorkingDirectory=${scope.root}\n`
                // ```
                scope.root.display()
            ),
        ),
        ScopeKind::Global => ("prune --global --toolchain", String::new()),
    };
    return format!(
        "# The cleanup pass of one store, started by the marker an install leaves in it.\n\
         # Written and enabled by `mpm-shadow service-install`; one pass runs, prints to the journal, and ends.\n\
         [Service]\n\
         Type=oneshot\n\
         {working_directory}\
         ExecStart={program} {arguments}\n",
        // What: `program.display()` writes the farm link's path as the program the unit starts.
        // Why: systemd reads this file and starts that path, which is no line this tool prints.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ExecStart=${program} ${arguments}
        // ```
        program = program.display(),
    );
}
