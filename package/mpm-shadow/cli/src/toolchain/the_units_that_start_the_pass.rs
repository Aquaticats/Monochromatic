//! What:
//! The two user unit files per store that make a manager start the cleanup pass when an install finishes:
//! a path unit that watches the marker an install leaves,
//! and the one-shot service that runs `prune` for the store the marker is in.
//! Why:
//! The owner chose on 2026-12-04 that a path unit starts the pass
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! the section "The owner's answer on what starts `chromapm`'s cleanup pass",
//! lines 8308 to 8329):
//! "`mpm-shadow-prune.path` with `[Path]` and `PathExists=<store>/an-install-finished`,
//! `mpm-shadow-prune.service` with `[Service]`,
//! `Type=oneshot` and `ExecStart=<chromapm> store prune`".
//! The owner then chose on 2026-12-07 that each store gets a pair of its own,
//! whose name carries that store,
//! in the section "`chromapm`'s cleanup unit is one pair per store" of the same record,
//! so one store's install adds its pair beside the other store's.
//! A run of one such pair in a container on 2026-12-04 showed what the manager does with them
//! (`doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md`):
//! a file that is there when the unit is enabled starts the service at once,
//! a file written during a pass starts the pass again as soon as that pass ends,
//! and a pass that fails and leaves the file stops at the service's own start limit,
//! so neither file types a duration,
//! a burst or a limit.
//! The texts are here and nowhere else,
//! because a control reads them and a person copies them into a bug report.
//! An earlier release of this program wrote both files under the name `mpm-shadow`,
//! with the comments that named `mpm-shadow service-install`,
//! `mpm-shadow prune --toolchain` and the pass's own
//! arguments,
//! so the text that release made stands here beside this build's own:
//! the install retires a file at an earlier name only when its bytes are one of those texts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-units-that-start-the-pass.ts
//! export const THE_EARLIER_PATH_UNIT_NAME = 'mpm-shadow-prune.path';
//! export const THE_EARLIER_SERVICE_UNIT_NAME = 'mpm-shadow-prune.service';
//! export const THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE = 'mpm-shadow';
//! export const THE_LINE_A_SUCCESSFUL_PASS_APPENDS = 'ExecStartPost=systemctl --user reset-failed %n\n';
//! export function pathUnitName(scope: Scope): string
//! export function serviceUnitName(scope: Scope): string
//! export function earlierPathUnitName(kind: ScopeKind): string
//! export function earlierServiceUnitName(kind: ScopeKind): string
//! export function pathUnitText(marker: string): string
//! export function serviceUnitText(scope: Scope, program: string): string
//! export function pathUnitTextAnEarlierReleaseWrote(writtenMarker: string): string
//! export function serviceUnitTextAnEarlierReleaseWrote(writtenDirectory: string | undefined, commandLine: string): string
//! ```

/// Imports the borrowed path type,
/// which is the shape a path takes as this module's argument,
/// whose owning sibling is `PathBuf`.
use std::path::Path;

/// Imports `ToolchainError` from `super::error`,
/// the failure a path no unit file can carry comes back as.
use super::error::ToolchainError;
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
/// Imports how each setting of these two files reads a path,
/// and the refusal of a path no unit file can carry.
use super::the_unit_grammar_a_path_goes_into::{
    as_a_command_word,
    as_a_single_value,
};

/// What:
/// The file name of the path unit the first earlier release of this program wrote,
/// whose name carried no store word.
/// Why:
/// That release wrote one pair per account at this name,
/// and the next one named a pair per store after the program itself,
/// so the install that writes a store's own pair removes this one,
/// and the name stands here beside the names it is retired in favour of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_EARLIER_PATH_UNIT_NAME = 'mpm-shadow-prune.path';
/// ```
pub const THE_EARLIER_PATH_UNIT_NAME: &str = "mpm-shadow-prune.path";

/// What:
/// The file name of the one-shot service that release wrote beside that path unit.
/// Why:
/// A pair is two files,
/// so retiring the path unit alone would leave a service no name starts and no install replaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_EARLIER_SERVICE_UNIT_NAME = 'mpm-shadow-prune.service';
/// ```
pub const THE_EARLIER_SERVICE_UNIT_NAME: &str = "mpm-shadow-prune.service";

/// What:
/// The program's own name as the earlier release of this program exposed it,
/// which every name and both comments of that release's two unit files carry.
/// Why:
/// This build writes `chromapm` where that release wrote `mpm-shadow`,
/// so the recognizer needs the earlier name to build the names and texts it may retire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE = 'mpm-shadow';
/// ```
pub const THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE: &str = "mpm-shadow";

/// What:
/// The one line a one-shot service carries after its cleanup command,
/// which stops the manager counting a successful pass against the unit's own start limit.
/// Why:
/// The manager counts successes as starts as well,
/// so a burst of installs would stop the watch at the unit's limit without this line,
/// and a pass that fails with its marker still there never reaches it and keeps the limit that ends the watch.
/// It stands here because the recognizer of an earlier release's file compares that file's tail with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LINE_A_SUCCESSFUL_PASS_APPENDS = 'ExecStartPost=systemctl --user reset-failed %n\n';
/// ```
pub const THE_LINE_A_SUCCESSFUL_PASS_APPENDS: &str =
    "ExecStartPost=systemctl --user reset-failed %n\n";

/// What:
/// `fn unit_name(program: &str, kind: ScopeKind, suffix: &str) -> String` builds a unit's file name:
/// the program's own name as it was written,
/// the word that says what the unit does,
/// the store's own word,
/// then the suffix `systemd` reads (`path` or `service`).
/// Why:
/// Both names differ only in that suffix,
/// and the store's word is what makes one store's pair stand apart from the other's,
/// so the name is built in one place and read by every sentence that tells a person which unit to ask about.
/// `program` is a parameter rather than the constant below,
/// because two names are in use at once:
/// the one this build writes,
/// and the one an earlier release of this program wrote at files that stay on a person's
/// disk until this build retires them.
/// `String` is owned rather than borrowed `&str`,
/// because the name is built at run time from the store's word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitName = (program: string, kind: ScopeKind, suffix: string): string => `${program}-prune-${kind.storeWord()}.${suffix}`
/// ```
fn unit_name(
    program: &str,
    kind: ScopeKind,
    suffix: &str,
) -> String {
    // What: `format!("{program}-prune-{}.{suffix}", ...)` fills the program's name, the store's word and the suffix
    //  into one text; braces hold a value and `suffix` in braces of its own names a variable rather than a position.
    // Why: one line builds every unit name, so the base and the two words cannot drift from one another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${program}-prune-${kind.storeWord()}.${suffix}`
    // ```
    return format!("{program}-prune-{}.{suffix}", kind.store_word());
}

/// What:
/// `pub fn path_unit_name(scope: &Scope) -> String` answers the file name of the path unit that watches this scope's
/// marker.
/// Why:
/// A path unit with no `Unit=` starts the service whose name is its own with the other suffix
/// (`systemd.path(5)`:
/// the value "defaults to a service that has the same name as the path unit,
/// except for the suffix"),
/// so the two names differ only in the suffix and both are built by one function.
/// The install asks the manager for this name and the README tells a person to ask for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_UNIT_SUFFIX = 'path';
/// const pathUnitName = (scope: Scope): string => unitName(scope, PATH_UNIT_SUFFIX)
/// ```
pub fn path_unit_name(scope: &Scope) -> String {
    // What: `unit_name(...)` builds the name with `systemd`'s path-unit suffix.
    // Why: the suffix is the one thing this function adds to the shared builder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unitName(THE_PROGRAMS_OWN_NAME, scope.kind, 'path')
    // ```
    return unit_name(THE_PROGRAMS_OWN_NAME, scope.kind, "path");
}

/// What:
/// `pub fn service_unit_name(scope: &Scope) -> String` answers the file name of the one-shot service that runs this
/// scope's pass.
/// Why:
/// It is the path unit's own name with the other suffix,
/// which is the name `systemd` starts for it,
/// and a person reads it in the journal after a pass ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_UNIT_SUFFIX = 'service';
/// const serviceUnitName = (scope: Scope): string => unitName(scope, SERVICE_UNIT_SUFFIX)
/// ```
pub fn service_unit_name(scope: &Scope) -> String {
    // What: `unit_name(...)` builds the name with `systemd`'s service-unit suffix.
    // Why: the path unit's own name plus this suffix is the unit the manager starts for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unitName(THE_PROGRAMS_OWN_NAME, scope.kind, 'service')
    // ```
    return unit_name(THE_PROGRAMS_OWN_NAME, scope.kind, "service");
}

/// What:
/// `pub fn earlier_path_unit_name(kind: ScopeKind) -> String` answers the path unit's file name as the earlier release
/// of this program wrote it for one store.
/// Why:
/// That release named each store's pair `mpm-shadow-prune-repo` and `mpm-shadow-prune-global`,
/// so one of those pairs stands on a person's disk for each store an earlier install ran in,
/// and this build's install retires the one that belongs to the store it was asked for.
/// The kind is read rather than a whole scope,
/// because the name depends on the store's word alone and no path reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const earlierPathUnitName = (kind: ScopeKind): string => unitName(THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE, kind, 'path')
/// ```
pub fn earlier_path_unit_name(kind: ScopeKind) -> String {
    // What: `unit_name(...)` builds that release's name with `systemd`'s path-unit suffix.
    // Why: the suffix is the one thing this function adds to the shared builder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unitName(THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE, kind, 'path')
    // ```
    return unit_name(THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE, kind, "path");
}

/// What:
/// `pub fn earlier_service_unit_name(kind: ScopeKind) -> String` answers the one-shot service's file name as that
/// release wrote it for one store.
/// Why:
/// A pair is two files,
/// so retiring the path unit alone would leave a service no name starts,
/// and the two names differ only in the suffix both functions add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const earlierServiceUnitName = (kind: ScopeKind): string => unitName(THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE, kind, 'service')
/// ```
pub fn earlier_service_unit_name(kind: ScopeKind) -> String {
    // What: `unit_name(...)` builds that release's name with `systemd`'s service-unit suffix.
    // Why: it is the path unit's own name with the other suffix, which is the unit the manager starts for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unitName(THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE, kind, 'service')
    // ```
    return unit_name(THE_PROGRAM_NAME_AN_EARLIER_RELEASE_WROTE, kind, "service");
}

/// What:
/// `pub fn exposure_link(scope: &Scope) -> PathBuf` answers the path the account reaches the program by,
/// which is the farm link named `chromapm`.
/// Why:
/// The unit's `ExecStart=` may never name a build folder:
/// a build goes away and the unit then fails on every trigger,
/// and the store repoints this link through the tool's `current` link on every install
/// (`package/mpm-shadow/cli/README.md`,
/// the paragraph about the farm carrying the running `chromapm`),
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
pub fn path_unit_text(marker: &Path) -> Result<String, ToolchainError> {
    // What: the marker's path as `PathExists=` reads one, or the refusal of a path no unit file can carry.
    // Why: this setting resolves `%` specifiers and takes the rest of the line, so the path is written by that
    //  grammar and a path holding a line break is refused before a file exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = asASingleValue(marker)
    // ```
    let written: String = as_a_single_value(marker)?;
    // What: the whole text, built from the value as this setting spells it.
    // Why: one function builds the text from that value, so the reader that tells an earlier release's file from a
    //  person's compares against this writer's own lines rather than a second copy of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathUnitTextFromItsSetting(written)
    // ```
    return Ok(path_unit_text_from_its_setting(&written));
}

/// What:
/// `pub fn path_unit_text_from_its_setting(written_marker: &str) -> String` builds the path unit's whole text from the
/// `PathExists=` value as a file spells it.
/// Why:
/// The writer here and the reader of an earlier release's file need one text and not two,
/// and the value is taken already written so that a text an older release made with a different escaping reads back
/// byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathUnitTextFromItsSetting = (writtenMarker: string): string => `# A marker an install leaves in the store starts the cleanup pass of that store.\n# Written and enabled by \`chromapm setup\`; see \`chromapm store prune\`.\n[Path]\nPathExists=${writtenMarker}\n\n[Install]\nWantedBy=default.target\n`
/// ```
pub fn path_unit_text_from_its_setting(written_marker: &str) -> String {
    // What: `format!` fills the one value into the template's `PathExists=` line.
    // Why: the lines around it are the ones systemd reads, and they stand in this one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return template.replace('<marker>', writtenMarker)
    // ```
    return format!(
        "# A marker an install leaves in the store starts the cleanup pass of that store.\n\
         # Written and enabled by `chromapm setup`; see `chromapm store prune`.\n\
         [Path]\n\
         PathExists={marker}\n\n\
         [Install]\n\
         WantedBy=default.target\n",
        // What: the path as this setting's grammar reads it, from the module that owns that grammar, or the value a
        //  file already holds.
        // Why: systemd reads this file, so the path is written by its rules and not as it is printed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // PathExists=${writtenMarker}
        // ```
        marker = written_marker,
    );
}

/// What:
/// `pub fn path_unit_text_an_earlier_release_wrote(written_marker: &str) -> String` builds the path unit's whole text as
/// the earlier release of this program wrote it,
/// from the `PathExists=` value a file spells.
/// Why:
/// The install retires a file at an earlier name only when its bytes are a text this tool made,
/// and that text has to be the one that release made:
/// its second comment line named `mpm-shadow service-install` and `mpm-shadow prune --toolchain`,
/// and a comparison with today's comment keeps every earlier file where it is.
/// The two lines after the comments are the same words in both generations,
/// because neither path unit types a duration,
/// a burst or a limit.
/// The value is taken already written,
/// so a text an older writer escaped differently reads back byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathUnitTextAnEarlierReleaseWrote = (writtenMarker: string): string => `# A marker an install leaves in the store starts the cleanup pass of that store.\n# Written and enabled by \`mpm-shadow service-install\`; see \`mpm-shadow prune --toolchain\`.\n[Path]\nPathExists=${writtenMarker}\n\n[Install]\nWantedBy=default.target\n`
/// ```
pub fn path_unit_text_an_earlier_release_wrote(written_marker: &str) -> String {
    // What: `format!` fills the one value into that release's comment lines and settings.
    // Why: the lines around the value are the ones the manager reads, and they stand in this one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return template.replace('<marker>', writtenMarker)
    // ```
    return format!(
        "# A marker an install leaves in the store starts the cleanup pass of that store.\n\
         # Written and enabled by `mpm-shadow service-install`; see `mpm-shadow prune --toolchain`.\n\
         [Path]\n\
         PathExists={marker}\n\n\
         [Install]\n\
         WantedBy=default.target\n",
        // What: the path as this setting's grammar reads it, from the module that owns that grammar, or the value a
        //  file already holds.
        // Why: the manager reads this file, so the path is written by its rules and not as it is printed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // PathExists=${writtenMarker}
        // ```
        marker = written_marker,
    );
}

/// What:
/// `pub fn service_unit_text(scope: &Scope, program: &Path) -> String` builds the one-shot service's text for the
/// scope the command runs in.
/// Why:
/// The command the pass runs has to name the scope whose store holds the marker:
/// a checkout's pass is `store prune` and starts in that checkout,
/// while the machine-wide pass is `store prune --global` and starts nowhere in particular,
/// since a plain `store prune` started from `/` finds no plan and refuses
/// (`package/mpm-shadow/cli/src/toolchain/scope.rs`,
/// `find_repo_root`).
/// `Type=oneshot` needs no `TimeoutStartSec=`:
/// the manager disables the start timeout for it,
/// which the container run of 2026-12-04 measured with a pass of 100 seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceUnitText(scope: Scope, program: string): string {
///   const command = scope.kind === 'repo' ? 'store prune' : 'store prune --global'
///   const directory = scope.kind === 'repo' ? `WorkingDirectory=${scope.root}\n` : ''
///   return `[Service]\nType=oneshot\n${directory}ExecStart=${program} ${command}\n`
/// }
/// ```
pub fn service_unit_text(
    scope: &Scope,
    program: &Path,
) -> Result<String, ToolchainError> {
    // What: the two halves that differ by scope:
    //  the pass's own arguments,
    //  and the folder a checkout's command starts in, as `WorkingDirectory=` spells one.
    // Why: one text is built here for both scopes, so no second copy of the section can drift from this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [arguments, writtenDirectory] = scope.kind === 'repo' ? ['store prune', asASingleValue(scope.root)] : ['store prune --global', undefined]
    // ```
    let (arguments, written_working_directory): (&str, Option<String>) = match scope.kind {
        ScopeKind::Repo => (
            "store prune",
            Some(
                // What: the checkout's own root as `WorkingDirectory=` reads one, or the refusal of a path no unit
                //  file can carry.
                // Why: the pass looks for the plan upward from where it starts, and this setting resolves `%`
                //  specifiers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // asASingleValue(scope.root)
                // ```
                as_a_single_value(&scope.root)?,
            ),
        ),
        ScopeKind::Global => ("store prune --global", None),
    };
    // What: the program's path as one word of a command line, or the refusal of a path no unit file can carry.
    // Why: `ExecStart=` splits its line into words and unquotes each, so a path with a space is written quoted and
    //  a path with a percent sign or a dollar sign is written so neither reader expands it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = asACommandWord(program)
    // ```
    let written_program: String = as_a_command_word(program)?;
    // What: the `ExecStart=` line's value, which is the program's own word and the pass's arguments.
    // Why: the reader of an earlier release's file compares against this text, so both ends of the line stand here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commandLine = `${writtenProgram} ${arguments}`
    // ```
    let written_command_line: String = format!("{written_program} {arguments}");
    // What: keep the earlier service's exact bytes through the cleanup command.
    // Why: retirement recognizes that historical text at the name without a store word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = serviceUnitTextFromItsSettings(writtenDirectory, commandLine)
    // ```
    let mut service = service_unit_text_from_its_settings(
        written_working_directory.as_deref(),
        &written_command_line,
    );
    // What: after a successful oneshot, clear only this service's count of starts.
    // Why: systemd counts successes too. Another install must still run after a burst.
    // A failure with its marker still present skips this line and retains the manager's limit.
    // The manager expands %n to this unit's full name, with the store and suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return service + THE_LINE_A_SUCCESSFUL_PASS_APPENDS
    // ```
    service.push_str(THE_LINE_A_SUCCESSFUL_PASS_APPENDS);
    return Ok(service);
}

/// What:
/// `fn the_working_directory_line(written: Option<&str>) -> String` builds the `WorkingDirectory=` line a service
/// carries out of the value a file spells,
/// or nothing when the scope has no folder to start in.
/// Why:
/// Both generations' services spell that line the same way,
/// so its one shape stands here rather than twice.
/// `None` is the sibling of `Some(&str)` here and it means the file carries no such line,
/// which is the machine-wide pair's shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWorkingDirectoryLine = (written: string | undefined): string => written === undefined ? '' : `WorkingDirectory=${written}\n`
/// ```
fn the_working_directory_line(written: Option<&str>) -> String {
    // What: the `WorkingDirectory=` setting, or the empty string.
    // Why: a machine-wide pass starts nowhere in particular, and a checkout's starts in its own root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return written === undefined ? '' : `WorkingDirectory=${written}\n`
    // ```
    return match written {
        // What: the checkout's own folder, as a line of its own.
        // Why: the line end belongs with the line, so the setting is one whole line or nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `WorkingDirectory=${written}\n`
        // ```
        Some(value) => format!("WorkingDirectory={value}\n"),
        // What: no line at all, which is the machine-wide pair's shape.
        // Why: a service with no folder starts where the manager does, which is what that pass wants.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ''
        // ```
        None => String::new(),
    };
}

/// What:
/// `pub fn service_unit_text_from_its_settings(written_working_directory: Option<&str>, written_command_line: &str)
/// -> String` builds the earlier service's text through the end of its cleanup command,
/// with no `WorkingDirectory=` line when the scope has no folder to start in.
/// Why:
/// The writer and reader share the lines that precede the success action,
/// and both values are taken already written so that a text an older release made with a different escaping reads
/// back byte for byte
/// (`None` is the sibling of `Some(&str)` here,
/// and it means the file carries no such line,
/// which is the machine-wide pair's shape).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serviceUnitTextFromItsSettings = (writtenDirectory: string | undefined, commandLine: string): string => `# The cleanup pass of one store, started by the marker an install leaves in it.\n# Written and enabled by \`chromapm setup\`; one pass runs, prints to the journal, and ends.\n[Service]\nType=oneshot\n${writtenDirectory === undefined ? '' : `WorkingDirectory=${writtenDirectory}\n`}ExecStart=${commandLine}\n`
/// ```
pub fn service_unit_text_from_its_settings(
    written_working_directory: Option<&str>,
    written_command_line: &str,
) -> String {
    // What: the `WorkingDirectory=` line, or nothing when this scope's service carries none.
    // Why: a machine-wide pass starts nowhere in particular, and a checkout's starts in its own root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = theWorkingDirectoryLine(writtenWorkingDirectory)
    // ```
    let working_directory: String = the_working_directory_line(written_working_directory);
    // What: `format!` fills the two values into the template.
    // Why: the lines around them are the ones systemd reads, and they stand in this one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return template.replace('<directory>', directory).replace('<command>', commandLine)
    // ```
    return format!(
        "# The cleanup pass of one store, started by the marker an install leaves in it.\n\
         # Written and enabled by `chromapm setup`; one pass runs, prints to the journal, and ends.\n\
         [Service]\n\
         Type=oneshot\n\
         {working_directory}\
         ExecStart={command_line}\n",
        // What: the program's path as the command line reads one word, from the module that owns that grammar, or the
        //  word a file already holds.
        // Why: systemd reads this file and starts that path, so it is written by the command line's own rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ExecStart=${commandLine}
        // ```
        command_line = written_command_line,
    );
}

/// What:
/// `pub fn service_unit_text_an_earlier_release_wrote(written_working_directory: Option<&str>,
/// written_command_line: &str) -> String` builds the service unit's whole text as the earlier release of this program
/// wrote it,
/// ending at its cleanup command.
/// Why:
/// The install retires a file at an earlier name only when its bytes are a text this tool made,
/// and that text's comment lines named `mpm-shadow service-install`
/// while its command line read `prune --toolchain` or `prune --global --toolchain`;
/// the command line is read from the file itself,
/// so only the comments and the shape of the two settings have to stand here.
/// One earlier shape ended here,
/// and the next appended the line a successful pass takes
/// (`THE_LINE_A_SUCCESSFUL_PASS_APPENDS`),
/// so a caller that judges a name holding the newer shape appends that line to this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serviceUnitTextAnEarlierReleaseWrote = (writtenDirectory: string | undefined, commandLine: string): string => `# The cleanup pass of one store, started by the marker an install leaves in it.\n# Written and enabled by \`mpm-shadow service-install\`; one pass runs, prints to the journal, and ends.\n[Service]\nType=oneshot\n${theWorkingDirectoryLine(writtenDirectory)}ExecStart=${commandLine}\n`
/// ```
pub fn service_unit_text_an_earlier_release_wrote(
    written_working_directory: Option<&str>,
    written_command_line: &str,
) -> String {
    // What: the `WorkingDirectory=` line that release wrote, or nothing for the machine-wide pair.
    // Why: its two shapes are the same two this build writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = theWorkingDirectoryLine(writtenWorkingDirectory)
    // ```
    let working_directory: String = the_working_directory_line(written_working_directory);
    // What: `format!` fills the two values into that release's comment lines and settings.
    // Why: the lines around them are the ones the manager reads, and they stand in this one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return template.replace('<directory>', workingDirectory).replace('<command>', writtenCommandLine)
    // ```
    return format!(
        "# The cleanup pass of one store, started by the marker an install leaves in it.\n\
         # Written and enabled by `mpm-shadow service-install`; one pass runs, prints to the journal, and ends.\n\
         [Service]\n\
         Type=oneshot\n\
         {working_directory}\
         ExecStart={command_line}\n",
        // What: the program's path as the command line reads one word, from the module that owns that grammar, or the
        //  word a file already holds.
        // Why: the manager reads this file and starts that path, so it is written by the command line's own rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ExecStart=${writtenCommandLine}
        // ```
        command_line = written_command_line,
    );
}
