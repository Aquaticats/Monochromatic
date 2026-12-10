//! What:
//!  The marker that every start of the real Git carries,
//! and the check that stops a monochromatic-git-policy-cli executable which finds it was
//!  started as that Git.
//! Why:
//!  Which file the wrapper selected as Git can be a launcher,
//! a link,
//! a copy or another release of the wrapper,
//! and no test
//!  of that file can recognise every one of them.
//! What no spelling hides is the start itself:
//! the wrapper that starts
//!  "Git" puts its own process number,
//! that process's birth identity and the way it starts the program (replacing itself or
//!  as a child) in the environment of the start.
//! A monochromatic-git-policy-cli executable that finds itself in the very process,
//! or the child,
//!  that a wrapper started as Git has been started as Git,
//! whatever stood in between,
//! and stops at once.
//!  Anything started further down (a hook,
//! an alias,
//! an editor a real Git started) has another process in between and
//!  passes:
//! running `git` there through an installed wrapper stays legitimate.
//! That shape cannot see every way back to the wrapper,
//! because a script between two wrappers puts as many processes
//!  in between as it likes;
//! so the marker also counts the starts of one chain,
//! and a wrapper stops once the chain
//!  holds more than `MOST_STARTS_IN_ONE_CHAIN`,
//! whatever stood between two of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // child_process.spawn(realGit, args, { env: { ...env, CLI_GIT_STARTED_AS_GIT: `${process.pid}\x1f${identity}\x1fchild\x1f${starts}` } });
//! // if (marker && (marker.starts > MOST_STARTS_IN_ONE_CHAIN || marker.pid === process.ppid && sameBirth(marker))) { stop('started as Git by a monochromatic-git-policy-cli process'); }
//! ```

/// What:
///  The start a chain's descendants still see through the descriptor they inherit,
/// which a launcher that clears
///  the environment and replaces itself with the wrapper cannot hide.
/// Why:
///   The environment marker and the environment of the process above are both records a launcher can
/// destroy;
/// an open descriptor survives `exec` and every environment clearing.
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::chain_starts_record::ChainRecord;
/// The one lookup of a named variable in an injected environment.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    FORWARD_TARGET_VARIABLE,
    environment_value,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::MOST_STARTS_IN_ONE_CHAIN;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::STARTED_AS_GIT_VARIABLE;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::StartMarker;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::StartMode;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::marker_of;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::marker_value;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::parse_marker;
/// What:
///  The birth identity of this process,
/// which its own start is marked with.
/// Why:
///   A process number alone could name a later process after the first one ended;
/// the identity cannot.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity;
/// What:
///  The chain of process records above this one,
/// and the walk over them that finds the start a launcher tried to hide.
/// Why:
///   The decision below reads what those processes hold,
/// and none of them reads anything of this file.
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::started_as_git_the_process_chain::{
    ancestor_environments,
    ancestor_marker,
    chain_ancestors,
    live_identity_of,
    parent_pid,
    record_continues,
};
/// What:
///  `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes (siblings `&str`/`String` must be UTF-8).
/// Why:
///   Environment values and paths need not be UTF-8.
use std::ffi::{
    OsStr,
    OsString,
};
/// `Path` is a borrowed filesystem path of raw bytes (owned sibling `PathBuf`).
use std::path::Path;
/// The child-process builder that receives the marker.
use std::process::Command;

///  The birth identity of this process,
/// or empty text where none can be read.
/// Why:
///   A start is marked even where the platform cannot name a birth;
/// the check then compares process numbers alone.
///  Only Linux reads it here,
/// from one small file that stays cached for the life of the process;
/// the other platforms
///  would start a program to ask,
/// which every real-Git start must not pay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = process.platform === 'linux' ? readBirth(process.pid) ?? '' : '';
/// ```
fn own_identity() -> String {
    #[cfg(target_os = "linux")]
    {
        // `.unwrap_or_default()` substitutes empty text when the identity cannot be read.
        return current_birth_identity().unwrap_or_default();
    }
    #[cfg(not(target_os = "linux"))]
    {
        return String::new();
    }
}

/// What:
///  Put the marker in the environment of a real-Git start.
///       `&mut Command` lends the builder for changing.
/// Why:
///   Every place that starts the real Git calls this,
/// so a wrapper that arrives as Git can tell.
/// `Command::env` overrides
///  an earlier value of the same name,
/// so a start that replaces the process can override the child marker that the shared
///  builder put there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.env.CLI_GIT_STARTED_AS_GIT = markerValue(mode, process.pid, ownIdentity());
/// ```
pub fn mark_real_git_start(
    command: &mut Command,
    mode: StartMode,
) {
    let starts: u32 = own_start_count().saturating_add(1);
    let marker: OsString = marker_value(mode, std::process::id(), own_identity().as_str(), starts);
    // The record keeps what this start is, so a launcher that clears the environment of the wrapper it starts cannot
    //  hide it (`chain_starts_record.rs`).
    crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::chain_starts_record::remember_marker(marker.as_os_str());
    command.env(STARTED_AS_GIT_VARIABLE, marker);
}

/// What:
///  How many marked starts of real Git this process's chain records,
/// read from its own environment or,
///  when that
///  carries none,
/// from the nearest process above it that does.
/// Why:
///   Every builder that starts Git calls `mark_real_git_start` with nothing but its command,
/// so the count of the chain is read from this
///  process's environment,
/// which is where a start carries it.
/// A launcher that clears the environment of the wrapper it
///  starts removes it there,
/// and the environment of the launcher itself is the record that survives
///  (`a_launcher_that_clears_the_environment_ends_the_chain`);
/// without it the chain of such a launcher never ends.
/// No policy input is
///  read here;
/// the one variable is the wrapper's own trace of its starts.
/// An environment of another program's making
///  reads as no start,
/// which is what a first start is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const starts = ownMarker()?.starts ?? nearestAncestorMarker()?.starts ?? 0;
/// ```
fn own_start_count() -> u32 {
    if let Some(value) = std::env::var_os(STARTED_AS_GIT_VARIABLE)
        && let Some(marker) = parse_marker(value.as_os_str())
    {
        return marker.starts;
    }
    // The own environment carries none: the nearest ancestor that does, and the record a launcher cannot erase, say
    //  which chain this start continues; the longer of the two is the one that counts.
    let from_above: u32 = ancestor_marker().map_or(0, starts_of);
    let from_record: u32 = record_marker().map_or(0, starts_of);
    return from_above.max(from_record);
}

/// The number of starts a marker records,
/// for the callers that only need that.
fn starts_of(marker: StartMarker) -> u32 {
    return marker.starts;
}

/// The marker of a chain,
/// where the caller has no use for the environment it was read from.
fn marker_of_pair(found: (StartMarker, Vec<(OsString, OsString)>)) -> StartMarker {
    let (marker, environment) = found;
    drop(environment);
    return marker;
}

/// The marker of a chain and the borrowed environment it was read from,
/// for the callers that only need the marker.
fn marker_of_borrowed_pair<'a>(found: (StartMarker, &'a [(OsString, OsString)])) -> StartMarker {
    let (marker, _environment) = found;
    return marker;
}

/// What:
///  The marker the start above this one wrote into the chain record,
/// when that start is this process or the one that started it.
/// Why:
///   A record names the last start of Git of this process tree,
/// and only a start of this very process (a launcher that
///  replaced itself with the wrapper) or of the process that started this one (a launcher that started it as a child)
///  belongs to this chain;
/// a record naming any other process is a command that has ended,
/// and its count starts
///  again at one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordMarker(): StartMarker | undefined { const marker = parseMarker(record.marker); return continuesHere(marker) ? marker : undefined; }
/// ```
fn record_marker() -> Option<StartMarker> {
    let record: &ChainRecord = crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::chain_starts_record::this_chain()?;
    let marker: StartMarker = parse_marker(OsStr::new(record.marker()?))?;
    if !continues_this_start(&marker) {
        return None;
    }
    return Some(marker);
}

/// What:
///  Whether the marker the record names wrote for a start of this process or of the process that started it.
/// Why:
///   Those are the two ways a launcher can hide a start:
/// in its own process by replacing itself with the wrapper,
/// or in a
///  child it started and waits for.
/// Another process's start is no part of this chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continuesThisStart(marker) { const candidate = marker.starterPid === process.pid ? process.pid : (marker.starterPid === process.ppid ? process.ppid : undefined); return candidate !== undefined && identityAgrees(candidate, marker); }
/// ```
fn continues_this_start(marker: &StartMarker) -> bool {
    return record_continues(marker, chain_ancestors().as_slice());
}

/// The file the start above chose as Git,
/// as the record this process inherited keeps it.
fn chosen_file(record: &ChainRecord) -> Option<&str> {
    return record.chosen();
}

/// What:
///  The environment a refusal is written from,
/// with the file the start chose as Git added to it.
/// Why:
///   The record names that file and this process's environment does not,
/// and the message a person reads names both
///  the file and the `PATH` that offered it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withTheChosenFile(environment) { const chosen = record.chosen; return chosen ? [...environment, [FORWARD_TARGET, chosen]] : environment; }
/// ```
fn with_the_chosen_file(environment: &[(OsString, OsString)]) -> Vec<(OsString, OsString)> {
    // `mut` allows the chosen file to be added after the caller's variables.
    let mut said_in: Vec<(OsString, OsString)> = environment.to_vec();
    let chosen: Option<&str> =
        crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::chain_starts_record::this_chain().and_then(chosen_file);
    if let Some(target) = chosen {
        said_in.push((
            OsString::from(FORWARD_TARGET_VARIABLE),
            OsString::from(target),
        ));
    }
    return said_in;
}

/// What:
///  The words a person reads when a monochromatic-git-policy-cli executable stops because it was started as Git.
///       `&Path` borrows this executable's path for the message.
/// Why:
///   The message names the executable,
/// the process that started it and how,
/// the Git that process chose when the
///  environment says so,
/// the `PATH` this process saw,
/// why stopping is right,
/// and every way out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalText(marker, ownExecutable, environment): string;
/// ```
pub fn refusal_text(
    marker: &StartMarker,
    own_executable: &Path,
    environment: &[(OsString, OsString)],
) -> String {
    let how: String = if marker.mode == StartMode::Query {
        format!(
            "this is the program that a monochromatic-git-policy-cli wrapper that runs as process {} started as Git to read the repository itself, so the `git` that wrapper chose leads back to monochromatic-git-policy-cli",
            marker.starter_pid
        )
    } else if marker.starts > MOST_STARTS_IN_ONE_CHAIN {
        format!(
            "this is start {} of one chain of monochromatic-git-policy-cli starts, so a `git` on the PATH of each of them leads back to monochromatic-git-policy-cli, however many processes stand between two starts",
            marker.starts
        )
    } else if marker.mode == StartMode::Replace {
        format!(
            "this is process {}, which a monochromatic-git-policy-cli wrapper replaced with this program",
            marker.starter_pid
        )
    } else {
        format!(
            "this is a child of the monochromatic-git-policy-cli wrapper that runs as process {} and waits for its answer",
            marker.starter_pid
        )
    };
    let chosen: String = match environment_value(environment, FORWARD_TARGET_VARIABLE) {
        Some(target) => format!(
            " The file that process chose as Git is {}.",
            Path::new(&target).display()
        ),
        None => String::new(),
    };
    let search_path: String = match environment_value(environment, "PATH") {
        Some(value) => format!(" PATH here is {}.", Path::new(&value).display()),
        None => String::from(" PATH is not set here."),
    };
    return format!(
        "this monochromatic-git-policy-cli executable ({}) was started as Git by a monochromatic-git-policy-cli wrapper: {how}.{chosen}{search_path} {WAYS_OUT_TEXT}",
        own_executable.display()
    );
}

/// What:
///  The last part of every refusal:
/// what the wrapper never does,
/// what the shape means,
/// and the ways out.
/// Why:
///   Every refusal ends the same way,
/// so a person who reads one has read them all,
/// and a second wording cannot drift
///  from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAYS_OUT_TEXT = 'A monochromatic-git-policy-cli wrapper never runs itself as Git, ...';
/// ```
const WAYS_OUT_TEXT: &str = "A monochromatic-git-policy-cli wrapper never runs itself as Git, so it stops here instead of starting one more wrapper, which would \
     repeat without end. This happens when the first `git` that PATH offers after the wrapper leads back to monochromatic-git-policy-cli: \
     a link to it, a copy of it, its toolchain launcher, or another release of it. To fix it, put the directory of the \
     real Git (for example /usr/bin) on the PATH of the program that started the first monochromatic-git-policy-cli, or remove the entry that \
     leads back to monochromatic-git-policy-cli from that PATH.";

/// What:
///  Whether this process was started as Git by a monochromatic-git-policy-cli wrapper,
/// read from the live process,
/// and if so the words to
///  say so.
///       `Option<String>` is "the message,
/// or nothing when this process was not started as Git".
/// Why:
///   The executable calls it once,
/// before it plans anything.
/// It reads the parent's number and,
/// only when the marker's
///  number matches,
/// one small process file for the birth identity,
/// so an ordinary start costs a variable lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalWhenStartedAsGit(environment, ownExecutable): string | undefined;
/// ```
pub fn refusal_when_started_as_git(
    environment: &[(OsString, OsString)],
    own_executable: &Path,
) -> Option<String> {
    return refusal_when_started_as_git_among(
        environment,
        own_executable,
        ancestor_environments().as_slice(),
    );
}

/// What:
///  `refusal_when_started_as_git` with the environments of the processes above this one given,
/// and what the
///  chain marker says there.
/// Why:
///   A launcher that clears the environment of the wrapper it starts is found through the
/// environment
///  the launcher itself was started with,
/// so the control of that shape hands the check made-up ancestors instead of
///  reading a process table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalWhenStartedAsGitAmong(environment, ownExecutable, ancestors): string | undefined;
/// ```
pub fn refusal_when_started_as_git_among(
    environment: &[(OsString, OsString)],
    own_executable: &Path,
    ancestors: &[Vec<(OsString, OsString)>],
) -> Option<String> {
    let facts: ProcessFacts<'_> = ProcessFacts {
        own_pid: std::process::id(),
        parent_pid: parent_pid(),
        identity_of: &live_identity_of,
    };
    if let Some((marker, said_in)) = chain_marker_and_where(environment, ancestors)
        && started_as_git(&marker, &facts)
    {
        // The environment the marker was read from is the one that names the `git` that led back and the PATH that
        //  offered it; a chain's later levels have no marker of their own to read them from.
        return Some(refusal_text(&marker, own_executable, said_in));
    }
    // What: The record is read whatever a marker above says, including one that matches nothing here.
    // Why:  A launcher that clears the environment and replaces itself with the wrapper leaves the marker of that start
    //       only in the record, while the environment above still holds the chain's older marker, which names the outer
    //       start and matches nothing; returning there skipped the record and the wrapper replaced itself with the
    //       launcher without end (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
    //       findings 1 and 2 of the round-3 review).
    let marker: StartMarker = record_marker()?;
    if !started_as_git(&marker, &facts) {
        return None;
    }
    // The record also names the file that start chose as Git, which is the one a person can remove from PATH.
    return Some(refusal_text(
        &marker,
        own_executable,
        with_the_chosen_file(environment).as_slice(),
    ));
}

/// What:
///  The chain marker this start continues:
/// the one in this process's own environment,
/// or else the one held by the nearest
///  process above it that holds any.
/// Why:
///   The count of a chain and the identity of the start it began are one record,
/// and a launcher that clears the
///  environment of the wrapper it starts removes it from that wrapper only
/// (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
/// finding 2 of the round-1
///  review).
/// The nearer record wins,
/// so a wrapper that carries its own says nothing about the processes above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chainMarkerAmong(environment, ancestors) { return parseMarker(environment.CLI_GIT_STARTED_AS_GIT) ?? ancestors.map(parseMarker).find(Boolean); }
/// ```
pub fn chain_marker_among(
    environment: &[(OsString, OsString)],
    ancestors: &[Vec<(OsString, OsString)>],
) -> Option<StartMarker> {
    return chain_marker_and_where(environment, ancestors).map(marker_of_borrowed_pair);
}

/// What:
///  `chain_marker_among` and the environment the marker was read from.
/// Why:
///   The message a person reads names the file that start chose as Git and the PATH that offered it,
/// and those are
///  recorded beside the marker,
/// so a chain whose later levels carry none of their own still says where it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chainMarkerAndWhere(environment, ancestors): [StartMarker, [string, string][]] | undefined;
/// ```
pub fn chain_marker_and_where<'a>(
    environment: &'a [(OsString, OsString)],
    ancestors: &'a [Vec<(OsString, OsString)>],
) -> Option<(StartMarker, &'a [(OsString, OsString)])> {
    if let Some(marker) = marker_of(environment) {
        return Some((marker, environment));
    }
    for ancestor in ancestors {
        if let Some(marker) = marker_of(ancestor.as_slice()) {
            return Some((marker, ancestor.as_slice()));
        }
    }
    return None;
}

/// What:
///  What the check asks of the live process.
///       `&dyn Fn(u32) -> Option<String>` borrows any function from a process number to its birth identity.
/// Why:
///   A control hands the check made-up numbers and identities;
/// production hands it the process's own facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessFacts = { ownPid: number; parentPid: number; identityOf: (pid: number) => string | undefined };
/// ```
pub struct ProcessFacts<'a> {
    /// This process's number.
    pub own_pid: u32,
    /// The number of this process's parent.
    pub parent_pid: u32,
    /// The birth identity of the process with a number;
    /// `None` when it cannot be read.
    pub identity_of: &'a dyn Fn(u32) -> Option<String>,
}

/// What:
///  Whether the marker names the process this one was started by,
/// in the way its mode says,
/// or says this
///  start is one of a chain too long to be anything but the wrapper leading back to itself.
/// Why:
///   `Replace`:
/// the starter replaced itself,
/// so this is that very process (same number,
/// same birth).
/// `Child`:
/// the starter
///  ran this program as its child,
/// so the starter is this process's parent.
/// In both a identity the platform can read must
///  agree,
/// so a later process that reuses the number is not taken for the starter.
/// A process further down has another
///  process in between and is not the start;
/// a chain longer than `MOST_STARTS_IN_ONE_CHAIN` reached this process whatever stood between
///  its starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startedAsGit(marker: StartMarker, facts: ProcessFacts): boolean {
///   return marker.starts > MOST_STARTS_IN_ONE_CHAIN || sameStarter(marker, facts);
/// }
/// ```
pub fn started_as_git(
    marker: &StartMarker,
    facts: &ProcessFacts<'_>,
) -> bool {
    // A start the wrapper made to read the repository runs nothing of the person's, so whatever stands between it and this
    //  process, a wrapper here came from the file that start chose as Git.
    if marker.mode == StartMode::Query {
        return true;
    }
    if marker.starts > MOST_STARTS_IN_ONE_CHAIN {
        return true;
    }
    let candidate: u32 = if marker.mode == StartMode::Replace {
        facts.own_pid
    } else {
        facts.parent_pid
    };
    if candidate != marker.starter_pid {
        return false;
    }
    if marker.starter_identity.is_empty() {
        return true;
    }
    // What: `match` on the identity read: a readable identity must be the recorded one; an unreadable one cannot
    //       contradict it, so the numbers decide.
    // Why:  Stopping one start too many is repaired by the person who reads the message; missing a start is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = facts.identityOf(candidate); return found === undefined || found === marker.starterIdentity;
    // ```
    match (facts.identity_of)(candidate) {
        Some(found) => return found == marker.starter_identity,
        None => return true,
    }
}

/// Disposable-fact controls of the marker and the check stay out of the release executable.
#[cfg(test)]
#[path = "started_as_git_tests.rs"]
mod tests;
