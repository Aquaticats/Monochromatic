//! What:
//! A delegated control group (cgroup v2) as the boundary of everything a bounded run starts:
//! a transient user scope that the manager makes with `Delegate=yes`.
//! Why:
//! Round 7 (sixth review 6a R1 to R3,
//! 6b2 2,
//! 6c R2):
//! a process group,
//! and a child subreaper with a `/proc` scan,
//! failed the one proof that matters,
//! that every writer a command started has stopped.
//! A control group is inherited by every child,
//! also by those that call `setsid` or fork twice,
//! it keeps its members when this program dies,
//! `cgroup.events` says `populated 0` only when no thread is left,
//! and a recovery can ask the same question about a scope the journal recorded.
//! Round 8 (contract `doc/planning/cargo-shadow-guarantees.md`,
//! "The spawn route"):
//! no thread of this program writes a `cgroup.procs` file.
//! The program is started as `systemd-run --user --scope --quiet --collect --property=Delegate=yes`,
//! then one `--property=` argument for each limit the caller's own group imposes
//! (`InheritedLimits::properties`),
//! then `--property=RuntimeMaxSec=<the call's bound and the two waits of its end>`,
//! `--unit=<name>`,
//! `--slice=<the route's slice>`,
//! `--`,
//! and the program,
//! and the manager moves it into the scope before it runs
//! (`ControlGroup::launcher`,
//! which is the one place those words are written).
//! Round 7's self-move (the wrapper entering the group around a `spawn`) captured other threads' children and could kill the wrapper
//! itself (7a F1,
//! F2,
//! F3) and is gone.
//! The limits:
//! `cgroup.kill` alone does not end a thread group whose leader already exited (measured),
//! so the stop also signals each listed process through a pidfd;
//! a writer that leaves the scope is outside the contract (assumption a).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // control-group.ts (Linux only)
//! export function detectRoute(settings: RouteSettings): Route  // throws GroupUnavailable
//! export class ControlGroup {
//!   static plan(route: Route): ControlGroup
//!   launcher(route: Route, command: Command): Command
//!   stop(boundMs: number): boolean
//! }
//! export function query(record: ScopeRecord): 'gone' | 'alive' | { unknown: string }
//! ```

/// Imports `std::fs` for this file.
use std::fs;

/// Imports `std::io` for this file.
use std::io;

/// Imports `std::io::Read` for this file.
use std::io::Read;

/// Imports `std::path::{Path, PathBuf}` for this file.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `std::process::Command` for this file.
use std::process::Command;

/// Imports `rustix::io::Errno` for this file.
use rustix::io::Errno;

/// The items that only the tests of the control group use.
#[cfg(test)]
pub(crate) use crate::control_group_machine_identity::{
    BOOT_ID_PATH,
    read_current_identity,
};
/// The process identity items that only the tests of the control group use.
#[cfg(test)]
pub(crate) use crate::control_group_process_identity::{
    StartOf,
    missing_entry_verdict,
    nspid_shows_own_namespace,
};
/// The route discovery item that only the tests of the control group use.
#[cfg(test)]
pub(crate) use crate::control_group_route_discovery::{
    RouteSettings,
    detect_route,
    kill_file_present,
};

/// The test-only items of the same module.
#[cfg(test)]
pub(crate) use crate::control_group_machine_identity::use_identity_for_test;
/// The boot and machine identity that a journal record of a mount view is checked against (split out of the control group module).
pub(crate) use crate::control_group_machine_identity::{
    Identity,
    current_identity,
    read_identity_text,
};

/// Process identity reads of `/proc` for the containment of a run (split out of the control group module).
pub(crate) use crate::control_group_process_identity::{
    LauncherState,
    launcher_state,
    pid_namespace_id,
    process_start,
};
/// The test-only items of the same module.
#[cfg(test)]
pub(crate) use crate::control_group_process_identity::{
    names_an_absent_process,
    process_is_running,
    procfs_matches_namespace,
};

/// Discovery of the route to a delegated control group (split out of the control group module).
pub(crate) use crate::control_group_route_discovery::{
    CGROUP_ROOT,
    GroupUnavailable,
    Route,
    TOKEN_BYTES,
    View,
    is_cgroup2,
    is_executable_file,
    namespace_id,
    view_of,
};

/// The records of a scope and the membership verdict (split out of the control group module).
pub(crate) use crate::control_group_records::{
    Membership,
    Record,
    ScopeState,
    parse_record,
    query,
    recorded_scope_state,
};

/// The end of a run's scope unit after its control group is shown empty (split out of this module).
#[path = "control_group_retire.rs"]
pub(crate) mod retire;

/// The sweep that stops the empty scope units an earlier run of this account left,
/// made before a run asks for a scope of its own (split out of this module).
#[path = "control_group_sweep.rs"]
pub(crate) mod sweep;

/// The reads of `cgroup.events` and `pids.peak` for the stop of a scope and for the end of its run (split out of the control
/// group module).
pub(crate) use crate::control_group_stop::{
    pids_peak_at,
    populated_at,
};

/// The scope of one run.
/// The fields are `pub(crate)` because the stop of a scope lives in `control_group_stop.rs`.
#[derive(Debug)]
pub(crate) struct ControlGroup {
    /// The unit name without the `.scope` suffix.
    name: String,
    /// The directory the scope has once it runs.
    pub(crate) directory: PathBuf,
    /// The directory that holds it.
    pub(crate) parent: PathBuf,
    /// How that directory was seen when the scope was planned.
    pub(crate) parent_view: View,
    /// The inode of this process's cgroup namespace.
    pub(crate) namespace: u64,
}

/// What:
/// `fn random_token() -> io::Result<String>` is 128 random bits as hexadecimal text.
/// Why:
/// A scope name must never repeat while any journal can reference it,
/// so it carries no process id and no clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function randomToken(): string
/// ```
fn random_token() -> io::Result<String> {
    let mut bytes: [u8; TOKEN_BYTES] = [0; TOKEN_BYTES];
    fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    let mut text: String = String::with_capacity(TOKEN_BYTES * 2);
    for byte in bytes {
        text.push_str(&format!("{byte:02x}"));
    }
    return Ok(text);
}

/// What:
/// `fn escaped(argument: &std::ffi::OsStr) -> std::ffi::OsString` doubles every dollar sign of an argument.
/// Why:
/// `systemd-run` reads the command it is given like the command line of a unit:
/// it turns two dollar signs into one and replaces a braced variable name by the value of the variable (probed on 2026-11-04),
/// so an argument is encoded for that grammar at the point where it is handed over (STB),
/// and the program receives the bytes it was
/// given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escaped(argument: string): string
/// ```
fn escaped(argument: &std::ffi::OsStr) -> std::ffi::OsString {
    /// The byte views of an operating-system string,
    /// so escaping never assumes the argument is UTF-8.
    use std::os::unix::ffi::{
        OsStrExt,
        OsStringExt,
    };
    let mut bytes: Vec<u8> = Vec::with_capacity(argument.len());
    for byte in argument.as_bytes() {
        bytes.push(*byte);
        if *byte == b'$' {
            bytes.push(b'$');
        }
    }
    return std::ffi::OsString::from_vec(bytes);
}

/// The largest deadline the manager's own parser holds for `RuntimeMaxSec=`,
/// as microseconds.
/// Why:
/// The property is text on a command line,
/// and the manager refuses a span it cannot hold
/// (probed here on 2026-11-30,
/// systemd 262.2-1-arch,
/// with `systemd-run --user --scope --property=RuntimeMaxSec=<value>` and no other change):
/// `9223372036854775807us` was accepted and `9223372036854775808us` answered
/// `Failed to parse RuntimeMaxSec= value '9223372036854775808us': Numerical result out of range`,
/// and `18446744073709s` was refused the same way.
/// So the ceiling is the largest `i64` count of microseconds,
/// and a call whose bound plus the stop's wait does not fit is clamped to it here
/// rather than failing every start it takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGEST_RUNTIME_MAX_MICROSECONDS = 9223372036854775807;  // the manager's own parser ceiling
/// ```
const LARGEST_RUNTIME_MAX: std::time::Duration = std::time::Duration::from_micros(i64::MAX as u64);

/// What:
/// `pub(crate) const THE_DEADLINE_PROPERTY: &str = "RuntimeMaxSec";` is the name of the one scope option that carries a
/// call's deadline:
/// the name alone,
/// without the `=` or the value.
/// Why:
/// The launcher builds the argument from it,
/// and the reading of a manager's refusal of that argument builds the sentence the launcher answers from it
/// (`bounded_run_deadline_refusal`),
/// so a host that renames the setting moves both at once instead of leaving a reading that no longer matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theDeadlineProperty = 'RuntimeMaxSec'
/// ```
pub(crate) const THE_DEADLINE_PROPERTY: &str = "RuntimeMaxSec";

/// What:
/// `pub(crate) fn runtime_max_property(runtime_max: std::time::Duration) -> String` is the launcher's
/// `--property=` argument that gives the manager this scope's deadline.
/// Why:
/// `RuntimeMaxSec=` is the one scope option that ends a scope the manager would otherwise keep for ever,
/// and it is armed when the scope starts,
/// so it reaches a unit whose empty notification was lost as well as one that never held a process.
/// The text is a span with a unit:
/// whole seconds as `<n>s`,
/// and microseconds as the fraction (`1810.500000s`),
/// both of which this manager's parser took in the probes above (`1810s`,
/// `1810.000000s`,
/// `500000us`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeMaxProperty(milliseconds: number): string
/// ```
pub(crate) fn runtime_max_property(runtime_max: std::time::Duration) -> String {
    // What:     `.min(LARGEST_RUNTIME_MAX)` takes the smaller of the wanted deadline and the manager's ceiling.
    // Why:      A span past the ceiling is refused by the manager, and every start would fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = Math.min(runtimeMax, LARGEST_RUNTIME_MAX);
    // ```
    let parsed: std::time::Duration = runtime_max.min(LARGEST_RUNTIME_MAX);
    // What:     `as_secs()` and `subsec_micros()` split the span into whole seconds and the rest.
    // Why:      The two halves are written differently below, and the split keeps every microsecond.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Math.floor(parsed / 1000);
    // const micros = (parsed % 1000) * 1000;
    // ```
    let seconds: u64 = parsed.as_secs();
    let micros: u32 = parsed.subsec_micros();
    if micros == 0 {
        // What:     `format!("--property=RuntimeMaxSec={seconds}s")` is the argument for a whole number of seconds.
        // Why:      Nearly every bound is whole seconds, and `1810s` is what a reader expects in a process listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `--property=${theDeadlineProperty}=${seconds}s`;
        // ```
        return format!("--property={THE_DEADLINE_PROPERTY}={seconds}s");
    }
    // What:     `{micros:06}` pads the fraction to six digits, and the whole is the tail expression.
    // Why:      `1.5s` and `1.000005s` must not be confused, so the fraction is always six digits wide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `--property=${theDeadlineProperty}=${seconds}.${String(micros).padStart(6, '0')}s`;
    // ```
    return format!("--property={THE_DEADLINE_PROPERTY}={seconds}.{micros:06}s");
}

/// The methods of the type above.
impl ControlGroup {
    /// What:
    /// `pub(crate) fn plan(route: &Route) -> io::Result<ControlGroup>` names the scope of one run before anything starts.
    /// Why:
    /// The path is known before the program exists,
    /// so the record can be forced to disk first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static plan(route: Route): ControlGroup
    /// ```
    pub(crate) fn plan(route: &Route) -> io::Result<ControlGroup> {
        let name: String = format!("cargo-shadow-{}", random_token()?);
        let directory: PathBuf = route.slice_dir.join(format!("{name}.scope"));
        return Ok(ControlGroup {
            name,
            directory,
            parent: route.slice_dir.clone(),
            parent_view: route.slice_view,
            namespace: route.namespace,
        });
    }

    /// What:
    /// `#[cfg(test)] pub(crate) fn made_in(parent: PathBuf, name: String) -> io::Result<ControlGroup>` is a scope whose
    /// directory a control made and filled itself.
    /// Why:
    /// What the files of a group answer while the group is removed,
    /// and what a write into its `cgroup.kill` answers then,
    /// cannot be staged inside a real scope:
    /// the manager removes a group's directory the moment its last member leaves,
    /// and no path of this host answers the error a removed group's own control file answers
    /// (`doc/what-enodev-on-a-control-group-file-says-and-whether-descriptor-200-survives-a-scope-start-2026-12-01.md`,
    /// "Fresh opens raced against removals").
    /// The view and the namespace are this process's own,
    /// so the check that makes an absence readable as emptiness answers for a made directory as it does for a planned scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static madeIn(parent: string, name: string): ControlGroup
    /// ```
    #[cfg(test)]
    pub(crate) fn made_in(
        parent: PathBuf,
        name: String,
    ) -> io::Result<ControlGroup> {
        // What:     `view_of(&parent)?` asks the kernel for the mount id and inode of the directory the scope sits in.
        // Why:      The absence check compares that view with the one the scope was planned in, and a control's directory is
        //           planned here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parentView = viewOf(parent)
        // ```
        let parent_view: View = view_of(&parent)?;
        // What:     `Ok(ControlGroup { ... })` builds the scope, with the directory the manager would have made under that name.
        // Why:      The stop reads and writes the files of `directory`, so a control points it at the directory it filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { name, directory: `${parent}/${name}.scope`, parent, parentView, namespace: namespaceId() }
        // ```
        return Ok(ControlGroup {
            directory: parent.join(format!("{name}.scope")),
            name,
            parent,
            parent_view,
            namespace: namespace_id()?,
        });
    }

    /// What:
    /// `pub(crate) fn directory(&self) -> &Path` is the scope's directory.
    /// Why:
    /// Tests and the record name it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// directory(): string
    /// ```
    pub(crate) fn directory(&self) -> &Path {
        return &self.directory;
    }

    /// What:
    /// `pub(crate) fn unit(&self) -> String` is the scope's unit name as the manager knows it:
    /// the token and the `.scope` suffix.
    /// Why:
    /// The stop of a unit after its run ended names it to `systemctl`,
    /// and only this type holds the name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unit(): string
    /// ```
    pub(crate) fn unit(&self) -> String {
        return format!("{}.scope", self.name);
    }

    /// What:
    /// `pub(crate) fn record(&self) -> Record` is what a journal keeps of this scope.
    /// Why:
    /// The journal line is written and forced to disk before the program starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record(): Record
    /// ```
    pub(crate) fn record(&self) -> Record {
        return Record::Scope {
            namespace: self.namespace,
            parent_view: self.parent_view,
            path: self.directory.clone(),
        };
    }

    /// What:
    /// `pub(crate) fn launcher(&self, route: &Route, original: &Command, clean_environment: bool, runtime_max: Duration) -> Command` is the command that
    /// starts `original` in this scope.
    /// Why:
    /// `systemd-run --scope` asks the manager to move its own process into the scope and then becomes the program,
    /// so the program runs in the scope from its first instruction and no thread of this program touches a `cgroup.procs`.
    /// The working directory and the variables of the original are given to the launcher;
    /// a command that clears the environment runs through `env --ignore-environment`.
    /// So the manager is still reachable by the launcher,
    /// and the program sees only the variables it was given.
    /// The scope carries the limits of the caller's control group that the route read (`inherited_limits.rs`):
    /// the manager makes the
    /// scope under its own slice,
    /// so without them a capped caller would get an uncapped run.
    /// It also carries `runtime_max` as `RuntimeMaxSec=`,
    /// the deadline the manager itself enforces on the scope (`runtime_max_property`),
    /// because a scope whose last process exits is ended by a notification the manager can lose,
    /// and one whose launcher never became a member is never ended at all.
    /// What else it carries:
    /// the marker program,
    /// when the caller made a channel for the start's mark
    /// (`crate::scope_start_mark`),
    /// so the launcher starts the marker first and the marker starts the program:
    /// the byte that mark is comes before the program's own first instruction,
    /// and the program never holds the descriptor it is written on.
    /// The launcher is given the descriptor's number as a character string,
    /// since that is what a program reads off its command line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// launcher(route: Route, original: Command, cleanEnvironment: boolean, runtimeMaxMs: number, scopeStartMark?: number): Command
    /// ```
    pub(crate) fn launcher(
        &self,
        route: &Route,
        original: &Command,
        clean_environment: bool,
        runtime_max: std::time::Duration,
        scope_start_mark: Option<std::os::fd::RawFd>,
    ) -> Command {
        let mut launch: Command = Command::new(&route.systemd_run);
        launch.args([
            "--user",
            "--scope",
            "--quiet",
            "--collect",
            "--property=Delegate=yes",
        ]);
        // The manager's own end for this scope, so an empty unit no notification reached cannot stay active for ever.
        // It stands after the caller's limits because it is the scope's own property and not one of them.
        for property in route.limits.properties() {
            launch.arg(format!("--property={property}"));
        }
        launch.arg(runtime_max_property(runtime_max));
        launch.arg(format!("--unit={}", self.name));
        launch.arg(format!("--slice={}", route.slice));
        launch.arg("--");
        if let Some(directory) = original.get_current_dir() {
            launch.current_dir(directory);
        }
        if clean_environment {
            launch.arg("env").arg("--ignore-environment");
            for (name, value) in original.get_envs() {
                if let Some(set) = value {
                    let mut assignment: std::ffi::OsString = name.to_os_string();
                    assignment.push("=");
                    assignment.push(set);
                    launch.arg(escaped(&assignment));
                }
            }
        } else {
            for (name, value) in original.get_envs() {
                match value {
                    Some(set) => launch.env(name, set),
                    None => launch.env_remove(name),
                };
            }
        }
        // What:     `if let Some(descriptor)` puts the marker of the start in front of the program, and the program and its
        //           arguments follow as the shell's own arguments, so nothing of them is quoted into a script.
        // Why:      The mark has to be written before the program's first instruction and on a descriptor the program does not
        //           hold, and only a program in between can do both.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (scopeStartMark !== undefined) launch.args(['/bin/sh', '-c', theMarkerScript(scopeStartMark), 'sh'])
        // ```
        if let Some(descriptor) = scope_start_mark {
            launch.arg(escaped(std::ffi::OsStr::new(
                crate::scope_start_mark::THE_MARKERS_PROGRAM,
            )));
            launch.arg(escaped(std::ffi::OsStr::new("-c")));
            launch.arg(escaped(std::ffi::OsStr::new(
                &crate::scope_start_mark::the_marker_script(descriptor),
            )));
            // The name the shell gives itself: what `$0` holds and nothing else.
            launch.arg(escaped(std::ffi::OsStr::new("sh")));
        }
        launch.arg(escaped(original.get_program()));
        for argument in original.get_args() {
            launch.arg(escaped(argument));
        }
        return launch;
    }

    /// What:
    /// `pub(crate) fn members(&self) -> io::Result<Vec<i32>>` lists the processes in the scope (the leader of each thread group).
    /// Why:
    /// A thread group whose leader exited is still listed while another of its threads lives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// members(): number[]
    /// ```
    pub(crate) fn members(&self) -> io::Result<Vec<i32>> {
        #[cfg(test)]
        if crate::failpoints::fires(crate::failpoints::Point::ContainmentInspection) {
            return Err(io::Error::other("injected failure to list the members"));
        }
        let text: String = match fs::read_to_string(self.directory.join("cgroup.procs")) {
            Ok(found) => found,
            // A scope that was removed has no members; `ENODEV` is what a read of a removed group's file says.
            Err(error)
                if error.kind() == io::ErrorKind::NotFound
                    || error.raw_os_error() == Some(Errno::NODEV.raw_os_error()) =>
            {
                return Ok(Vec::new());
            }
            Err(error) => return Err(error),
        };
        let mut found: Vec<i32> = Vec::new();
        for line in text.lines() {
            match line.trim().parse::<i32>() {
                Ok(number) => found.push(number),
                Err(error) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("cgroup.procs holds {line:?} ({error})"),
                    ));
                }
            }
        }
        return Ok(found);
    }

    /// What:
    /// `pub(crate) fn populated(&self) -> io::Result<bool>` says whether any thread of the scope lives.
    /// Why:
    /// This is the kernel's own statement of quiescence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// populated(): boolean
    /// ```
    #[cfg(test)]
    pub(crate) fn populated(&self) -> io::Result<bool> {
        return populated_at(&self.directory);
    }
}
