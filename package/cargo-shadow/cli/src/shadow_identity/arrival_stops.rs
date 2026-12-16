//! What:
//! The stops a shadow decides on from the arrival marker it inherited:
//! whether this process acts on that marker at all,
//! why it stops,
//! and the one line it prints.
//! Why:
//! The marker names the process one start began and that process's direct child,
//! while the count in it belongs to the whole chain of starts,
//! so the two questions are asked separately:
//! a marker written for this process decides on the name it holds,
//! and a count at its cap decides for any process that inherits it,
//! which is what ends a ring a program the starter ran makes by running this shadow as a child of its own.
//! The line names which of the two it was,
//! because the process such a marker names is not the starter of this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function arrivalAtThisProcess(): Arrival | undefined { /* the marker meant for this process */ }
//! function arrivalHandedOnAtItsCap(): Arrival | undefined { /* the marker a program in between passed on */ }
//! function arrivalStop(arrival: Arrival, ownTool: string): ArrivalStop | undefined { /* the name, the cap, or an older release */ }
//! function arrivalLine(tool: string, arrival: Arrival, stop: ArrivalStop): string { /* one line, and what repairs it */ }
//! ```
//!
//! The stops read the marker,
//! and the process identities it names,
//! from `arrival_marker.rs`,
//! the part of the rule that writes and parses the marker,
//! and from `identity_text.rs`,
//! which says what this program is.

/// Imports the borrowed and owned operating-system text types,
/// `OsStr` and `OsString`:
/// their siblings are `String` and `&str`,
/// which are always valid UTF-8 and so cannot hold a path the kernel allows.
/// Why:
/// A `PATH` entry is bytes that may be no text at all.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports the file-system module that asks whether a `PATH` entry is a program.
use std::fs;
/// Imports the Unix view of an operating-system text as the bytes it is made of:
/// `as_bytes` is the method it adds.
/// Why:
/// A `PATH` is split at the colon byte.
use std::os::unix::ffi::OsStrExt;
/// Imports the trait that gives a file's permissions their Unix mode number.
/// Why:
/// Whether a file can be started is a question about that number's execute bits.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types the line's list of programs is built from:
/// `Path` is a borrowed view of the bytes of a path,
/// and `PathBuf` an owned one.
/// Why:
/// The programs the line names are collected as owned paths and the helpers here take them borrowed.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the parts of the marker this file decides on:
/// the value a marker holds,
/// the two ways a start can leave a process,
/// the exit status a stop ends with,
/// the cap on a chain of starts,
/// the marker this process inherited,
/// the reading of a process's birth identity,
/// and the question of who a marker was written for.
use super::arrival_marker::{
    ARRIVAL_EXIT_CODE,
    ARRIVAL_VARIABLE,
    Arrival,
    MAX_ARRIVAL_HOPS,
    StartMode,
    arrival_in_this_environment,
    process_birth,
};
/// What:
/// `const EXECUTE_BITS: u32 = 0o111;` is the three execute bits of a Unix mode number:
/// the owner's,
/// the group's and everyone's,
/// written in base eight so that each digit is one of the three.
/// Why:
/// A file can be started when at least one of them is set,
/// and a mode is read as a `u32`
/// (the siblings are `u16`,
/// which a mode is never too wide for,
/// and `u64`,
/// which would need a conversion at the comparison below for no gain).
const EXECUTE_BITS: u32 = 0o111;

/// Imports what this program says it is,
/// which the line names as its own subject.
use super::identity_text::own_identity;

/// What:
/// `pub enum ArrivalStop { SameTool, TooManyHops, TooManyHopsThroughAnotherProcess, NoToolName }` declares a type whose
/// value is exactly one of the four listed cases (a TS union of four string literals).
/// Why:
/// An arrival is stopped for four different reasons,
/// and the one line the shadow prints names the repair each of them needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ArrivalStop = 'same-tool' | 'too-many-hops' | 'too-many-hops-through-another-process' | 'no-tool-name';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrivalStop {
    /// The name this shadow runs as is the name the marker holds:
    /// looking the real tool up again would reach this very program once more.
    SameTool,
    /// The chain has made as many shadow starts as `MAX_ARRIVAL_HOPS` allows,
    /// and its names keep changing.
    TooManyHops,
    /// The marker reached this process through a program in between,
    /// and the chain it counts has made as many shadow starts as one chain may.
    /// The marker names the process the starter began,
    /// which is this process's parent or further up,
    /// so the count is what says this start is the one that ends the ring.
    TooManyHopsThroughAnotherProcess,
    /// The marker was written by a release that did not say which tool it looked up,
    /// so this shape of it cannot be told apart from a loop.
    NoToolName,
}

/// What:
/// `pub fn chain_at_its_cap(arrival: &Arrival) -> bool` says whether the marker counts as many shadow starts as one
/// chain of starts may make.
/// Why:
/// The count is the one thing in the marker that bounds a chain whose names never repeat,
/// and a hand-off through a program the starter began first runs this shadow as that program's child:
/// the name the marker holds is not this process's to stop on,
/// and only the count ends that ring.
/// A marker that names no count is read as no count at all,
/// which is the smallest number rather than a stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chainAtItsCap(arrival: Arrival): boolean {
///   return (arrival.hops ?? 0) >= MAX_ARRIVAL_HOPS;
/// }
/// ```
pub fn chain_at_its_cap(arrival: &Arrival) -> bool {
    // What:     `.unwrap_or(0)` takes the count out of its `Option` and substitutes `0` for the absent case, and the
    // comparison answers whether the chain has made as many starts as `MAX_ARRIVAL_HOPS` allows.
    // Why:      A marker written before the count existed carries none, and its chain is then read as the first start
    // rather than as one at its cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (arrival.hops ?? 0) >= MAX_ARRIVAL_HOPS;
    // ```
    return arrival.hops.unwrap_or(0) >= MAX_ARRIVAL_HOPS;
}

/// What:
/// `pub fn is_meant_for(arrival: &Arrival, own: (u32, &str), parent: (u32, &str)) -> bool` says whether this process is the one the marker was left for.
/// Why:
/// A shadow that replaced itself is the very process the marker names (same number,
/// same birth);
/// a shadow that started a child is that child's parent.
/// Anyone else,
/// such as a script the real tool runs,
/// passes.
pub fn is_meant_for(
    arrival: &Arrival,
    own: (u32, &str),
    parent: (u32, &str),
) -> bool {
    let (pid, birth): (u32, &str) = match arrival.mode {
        StartMode::Exec => own,
        StartMode::Spawn => parent,
    };
    return arrival.pid == pid && arrival.birth == birth;
}

/// What:
/// `pub fn arrival_stop(arrival: &Arrival, own_tool: &str) -> Option<ArrivalStop>` says whether this shadow stops the
/// run the marker describes,
/// and why.
/// Why:
/// The process the marker names is in one chain of starts:
/// it stops when the name it runs as is the name the marker holds,
/// because looking the real tool up again would reach this very program once more;
/// when the chain has made as many starts as `MAX_ARRIVAL_HOPS` allows,
/// because a chain that changes names never repeats one;
/// and when the marker is too old to say which tool was looked up.
/// A name that differs under the limit is a script that runs another tool of the family,
/// which must run.
pub fn arrival_stop(
    arrival: &Arrival,
    own_tool: &str,
) -> Option<ArrivalStop> {
    let Some(tool) = &arrival.tool else {
        return Some(ArrivalStop::NoToolName);
    };
    // `tool.as_str()` borrows the same text as a `&str`, the shape `own_tool` has.
    if tool.as_str() == own_tool {
        return Some(ArrivalStop::SameTool);
    }
    // What:     `chain_at_its_cap(arrival)` asks the marker whether its chain has made as many starts as one may.
    // Why:      A marker that names a tool but no count is not one this release wrote; it gets the smallest count
    // rather than a stop, because the name is already known to differ.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (chainAtItsCap(arrival)) return 'too-many-hops';
    // ```
    if chain_at_its_cap(arrival) {
        return Some(ArrivalStop::TooManyHops);
    }
    return None;
}

/// What:
/// `pub fn arrival_at_this_process() -> Option<Arrival>` is the marker left for this process,
/// when there is one.
/// Why:
/// It reads the environment and the two process identities once;
/// the shim asks whether to stop on the answer and whether this shadow sits inside a chain of starts.
pub fn arrival_at_this_process() -> Option<Arrival> {
    // What:     `arrival_in_this_environment()?` reads the marker this process inherited and answers `None` from this
    // function when there is none.
    // Why:      The count and the two process identities are read from the same value, so the stop and the count can
    // never disagree about which marker they came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = arrivalInThisEnvironment();
    // if (arrival === undefined) return undefined;
    // ```
    let arrival: Arrival = arrival_in_this_environment()?;
    let own_pid: u32 = std::process::id();
    let parent_pid: u32 = std::os::unix::process::parent_id();
    // What:     `is_meant_for(...)` answers whether the marker was written for this very process (after `exec`) or for
    // its direct parent (after a child start).
    // Why:      A marker left further up the chain was inherited by a process this shadow did not start, and the name it
    // holds is not this process's to stop on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meant = isMeantFor(arrival, [ownPid, birthOf(ownPid)], [parentPid, birthOf(parentPid)]);
    // ```
    let meant: bool = is_meant_for(
        &arrival,
        (own_pid, &process_birth(own_pid)),
        (parent_pid, &process_birth(parent_pid)),
    );
    return if meant { Some(arrival) } else { None };
}

/// What:
/// `pub fn arrival_handed_on_at_its_cap() -> Option<Arrival>` is the marker this process inherited through a program in
/// between,
/// when its chain has made as many shadow starts as one chain may,
/// or nothing.
/// Why:
/// The name the marker holds stops only the process the marker was written for.
/// The shadow a program the starter ran begins as its own child is a third process the marker does not name,
/// so the count is the one thing that can end the ring such a program makes,
/// and this is where the rule reads it.
pub fn arrival_handed_on_at_its_cap() -> Option<Arrival> {
    // What:     `arrival_in_this_environment()?` reads the marker this process inherited and answers `None` from this
    // function when there is none.
    // Why:      A process with no marker is the first start of its chain and has nothing to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = arrivalInThisEnvironment();
    // if (arrival === undefined) return undefined;
    // ```
    let arrival: Arrival = arrival_in_this_environment()?;
    let own_pid: u32 = std::process::id();
    let parent_pid: u32 = std::os::unix::process::parent_id();
    // What:     `is_meant_for(...)` answers whether the marker was left for this process or its direct parent.
    // Why:      A marker that was left for this process is decided by `arrival_stop`, which names a tighter reason when
    // the name itself repeats, so that marker is not this function's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isMeantFor(arrival, [ownPid, birthOf(ownPid)], [parentPid, birthOf(parentPid)])) return undefined;
    // ```
    let meant: bool = is_meant_for(
        &arrival,
        (own_pid, &process_birth(own_pid)),
        (parent_pid, &process_birth(parent_pid)),
    );
    if meant {
        return None;
    }
    // What:     `chain_at_its_cap(&arrival)` asks whether the count has reached the limit.
    // Why:      Below the limit a chain is one a program handed on legitimately (a script the real tool runs), and it
    // runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return chainAtItsCap(arrival) ? arrival : undefined;
    // ```
    return if chain_at_its_cap(&arrival) {
        Some(arrival)
    } else {
        None
    };
}

/// What:
/// `fn own_file_that_cannot_be_read(own: &Path) -> Option<PathBuf>` is this program's own file when the account that
/// runs it cannot open that file for reading,
/// and nothing when it can.
/// Why:
/// The lookup that chose the candidate before this start could not read a file like this one,
/// which is no verdict,
/// so a search meets it and cannot see what it is;
/// the copy has to say that from what it can learn about itself.
/// The question asked here is the call the lookup itself makes on a candidate,
/// `fs::File::open` on its path (`launcher_chain.rs`),
/// never the mode bits,
/// so the sentence and the lookup cannot answer differently.
/// A file that does not exist any more is not this case:
/// a program that is running can be unlinked,
/// and a search that meets nothing there is no way to reach this stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownFileThatCannotBeRead = (own: string): string | undefined => {
///   try { openSync(own, 'r'); return undefined; } catch (error) {
///     return error.code === 'ENOENT' ? undefined : own;
///   }
/// };
/// ```
fn own_file_that_cannot_be_read(own: &Path) -> Option<PathBuf> {
    // What:     `fs::File::open(own)` is the call the lookup makes on a candidate, and `match` picks the arm for its two
    // answers.
    // Why:      The one question this sentence rests on is that exact call, so a shadow whose file the account may read
    // never gains the sentence.
    return match fs::File::open(own) {
        // The file was opened only to ask, and it is closed here rather than left to the kernel at exit.
        Ok(_) => None,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => Some(own.to_path_buf()),
    };
}

/// What:
/// `pub fn unreadable_file_sentence(tool: &str, own: &Path) -> String` is the sentence the stop line adds when the account
/// that ran this shadow cannot read this program's own file.
/// Why:
/// A person who reads the line has to know why the start before it could not see what this file is,
/// and no other sentence on the line says so.
/// The sentence says only what this copy can know:
/// that its own file cannot be read by the account that ran it,
/// and that a search meeting a file it cannot read cannot see what that file is,
/// which is one way to reach this stop.
/// It never says that a search chose this copy,
/// because a wrapper script that narrows `PATH` and starts the tool by name reaches the same stop with no search
/// having chosen anything (issue 6766).
/// It names the repairs that fit this case first:
/// one of them is on the file itself.
/// The path goes through `path_text` and the name through `name_text`,
/// so the line stays one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadableFileSentence = (tool: string, own: string): string =>
///   ` This program's own file cannot be read by the account that ran it, and a search that meets a file it cannot` +
///   ` read cannot see what that file is, which is one way to reach this stop: make the file readable with` +
///   ` \`chmod u+r ${quote(own)}\`, remove it, or put the real \`${name}\` before it on PATH.`;
/// ```
pub fn unreadable_file_sentence(
    tool: &str,
    own: &Path,
) -> String {
    // What:     `name_text(tool)` is the tool's name as the line shows it, escaped by the rule every name on the line uses.
    // Why:      The repair names the real tool, and a character that reorders or hides text would make it read as another
    // name.
    let tool_shown: String = name_text(tool);
    return format!(
        " This program's own file cannot be read by the account that ran it, and a search that meets a file it cannot read cannot see what that file is, which is one way to reach this stop: make the file readable with `chmod u+r {own}`, remove it, or put the real `{tool}` before it on PATH.",
        own = path_text(own),
        tool = tool_shown,
    );
}

/// What:
/// `pub fn arrival_line(tool: &str, arrival: &Arrival, stop: ArrivalStop) -> String` is the one line printed when a
/// shadow was started by a shadow.
/// Why:
/// It names the stopped shadow,
/// the program file that shadow is (by its own path) and the name it runs as,
/// the shadow that started it,
/// the tool the marker was written for,
/// the programs of that name and of this shadow's own name the `PATH` it was given holds,
/// the reason this arrival is a loop,
/// and what to do,
/// so a reader who knows nothing about shadows can act.
/// A stop at the cap says as well that a count of starts reached the cap,
/// which variable carries the count,
/// and what a chain a person meant to run does about it (findings M2 and M3 of
/// `package/pnpm-shadow/cli/doc/second-pass-read-of-0.1.3-alpha.4-of-2026-12-01.md`).
/// When this account cannot read this program's own file,
/// the line adds one sentence saying so,
/// which is the state a search that meets an execute-only candidate leaves behind
/// (`unreadable_file_sentence`).
pub fn arrival_line(
    tool: &str,
    arrival: &Arrival,
    stop: ArrivalStop,
) -> String {
    // What:     `name_text(tool)` is the tool's name as the line shows it, escaped by the rule the paths beside it use.
    // Why:      The name is the last segment of a path on `PATH`, so a character of it that a terminal reorders, hides or
    // acts on would make the line name a tool that is not the one on disk.
    let tool_shown: String = name_text(tool);
    // What:     `escape_for_the_line(&arrival.starter)` is the identity text the marker carries, escaped by that same
    // rule.
    // Why:      The marker is written by whatever started this shadow, and a program that is no shadow can write one, so
    // this text is not the crate-and-version text of a shadow this program already trusts.
    let starter_shown: String = escape_for_the_line(&arrival.starter);
    // What:     `arrival.tool.as_deref()` lends the tool name the marker holds, and `.unwrap_or(tool)` puts this shadow's
    // own name in its place for a marker that names none.
    // Why:      The marker names the tool the start before this one looked up, which is not always the name this shadow
    // runs as: a chain that changes names reaches its last start under the name of the start before it, and a line that
    // put this shadow's own name there named the wrong end of the chain (finding M3).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookedUp = arrival.tool ?? tool;
    // ```
    let looked_up: &str = arrival.tool.as_deref().unwrap_or(tool);
    // What:     `name_text(looked_up)` is that name shown by the same escaping as the own name beside it.
    // Why:      Both names are file names on `PATH`, and the line shows them the one way.
    let looked_up_shown: String = name_text(looked_up);
    // What:     `match stop { ... }` picks the opening for what happened; each arm is a `String`, text built at run time
    // from the marker's own fields (the borrowed sibling is `&str`).
    // Why:      A marker written for this process started this very process, while one handed on through a program in
    // between names a process further up, and a line that said "started by" for that one would name the wrong process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opening = stop === 'too-many-hops-through-another-process'
    //   ? `because a program in between handed it the marker written by ${starter} (process ${pid}) for the real \`${lookedUp}\``
    //   : `because it was started by ${starter} (process ${pid}) as the real \`${lookedUp}\``;
    // ```
    let opening: String = match stop {
        ArrivalStop::TooManyHopsThroughAnotherProcess => format!(
            "because a program in between handed it the marker written by {starter} (process {pid}) for the real `{tool}`",
            starter = starter_shown,
            pid = arrival.pid,
            tool = looked_up_shown,
        ),
        _ => format!(
            "because it was started by {starter} (process {pid}) as the real `{tool}`",
            starter = starter_shown,
            pid = arrival.pid,
            tool = looked_up_shown,
        ),
    };
    // What:     `match stop { ... }` picks the sentence for the reason; each arm is a `&'static str`, text baked into
    // the program (the owned sibling is `String`).
    // Why:      The repair differs: one names the program on PATH, the other names a chain of programs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = stop === 'same-tool' ? '...' : stop === 'too-many-hops' ? '...' : '...';
    // ```
    let reason: &str = match stop {
        ArrivalStop::SameTool => {
            "the program on PATH that runs it leads back to this shadow under the same name"
        }
        ArrivalStop::TooManyHops => {
            "this chain of starts has made as many shadow starts as one chain of starts may"
        }
        ArrivalStop::TooManyHopsThroughAnotherProcess => {
            "this chain of starts has made as many shadow starts as one chain of starts may, and a program between its shadows handed the marker on"
        }
        ArrivalStop::NoToolName => {
            "the shadow that started it is an older release, whose marker does not say which name it looked up"
        }
    };
    // What:     `match stop { ... }` picks the sentence that fits the reason; the `.to_string()` on the first arm
    // makes an owned `String` of text built at run time, and `""` is the empty text for the two reasons that need no
    // extra sentence.
    // Why:      Only a marker with no tool name can have come from a shadow of another tool, and for that source the
    // repair is to update that shadow rather than to touch `PATH` (finding 4 of the second pass read of
    // `0.1.3-alpha.3`, `doc/second-pass-read-of-0.1.3-alpha.3-of-2026-11-30.md`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const older = stop === 'no-tool-name' ? ' When the shadow that started it ...' : '';
    // ```
    let older: String = match stop {
        ArrivalStop::NoToolName => " When the shadow that started it is a shadow of another tool, updating that shadow to a release that names the tool it looked up lets this chain run.".to_string(),
        ArrivalStop::SameTool
        | ArrivalStop::TooManyHops
        | ArrivalStop::TooManyHopsThroughAnotherProcess => String::new(),
    };
    // What:     `match stop { ... }` picks the sentences a stop at the cap adds: the count this chain has made, the cap
    // itself, the variable the count rides in, and the two ways past it; every other reason adds no text.
    // Why:      The count is what stopped a deep honest chain, and neither the figure, the variable that carries it nor a
    // way past it was on the line (finding M2).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cap = stop === 'too-many-hops' || stop === 'too-many-hops-through-another-process'
    //   ? ` This chain has already made ${arrival.hops ?? 0} shadow starts, and one chain of starts may make ${MAX_ARRIVAL_HOPS}: ...`
    //   : '';
    // ```
    let cap: String = match stop {
        ArrivalStop::TooManyHops | ArrivalStop::TooManyHopsThroughAnotherProcess => format!(
            " This chain has already made {count} shadow starts, and one chain of starts may make {cap}: the count rides in the environment variable `{variable}`, which every shadow of this family writes into the environment of the program it starts. When the chain is one you meant to run, start the inner command with that variable unset, as `env --unset={variable} <the command>`, or run the real `{tool}` by its own path, where no shadow stands in front of it.",
            count = arrival.hops.unwrap_or(0),
            cap = MAX_ARRIVAL_HOPS,
            variable = ARRIVAL_VARIABLE,
            tool = tool_shown,
        ),
        ArrivalStop::SameTool | ArrivalStop::NoToolName => String::new(),
    };
    // What:     `std::env::var_os("PATH")` answers the `PATH` as operating-system text, and `.unwrap_or_default()`
    // puts the empty text in its place when this program was started with none.
    // Why:      The list of programs has to be read from the `PATH` this shadow was given, which is not the same one the
    // person's shell holds when a wrapper narrowed it.
    let path_variable: OsString = std::env::var_os("PATH").unwrap_or_default();
    let programs: Vec<PathBuf> = programs_on_path(&path_variable, looked_up);
    // What:     Give the search result for each distinct name, starting with the one the marker names.
    // Why:      A shadow launched by its own path need not have any program of its name on PATH.
    // The empty search is an answer the person following that end of the chain needs.
    let programs_sentence: String = if looked_up == tool {
        programs_text(looked_up, &programs)
    } else {
        let own_programs: Vec<PathBuf> = programs_on_path(&path_variable, tool);
        format!(
            "{} {}",
            programs_text(looked_up, &programs),
            programs_text(tool, &own_programs)
        )
    };
    // What:     `std::env::current_exe().ok()` asks the system for this program's own path and turns the answer into
    // `Some(path)` or, when the system refused, into `None`; `.as_deref()` lends that path as the borrowed `&Path` the
    // helper takes.
    // Why:      `/proc/self/exe` names the file that is running, which is this program and not the shell's idea of what
    // it typed.
    let own: Option<PathBuf> = std::env::current_exe().ok();
    // What:     `own.as_deref().and_then(own_file_that_cannot_be_read)` asks whether this account can open this
    // program's own file, and the `match` builds the sentence that says so or the empty text when it can.
    // Why:      A copy whose read bit is clear is still started, and when a shadow started it the line is the one thing
    // that says why the start before it could not see what this file is; a readable copy's line must not change.
    let unreadable: String = match own.as_deref().and_then(own_file_that_cannot_be_read) {
        Some(path) => unreadable_file_sentence(tool, &path),
        None => String::new(),
    };
    return format!(
        "{own}: stopped at once, before doing anything, {opening}; a shadow never starts a shadow, and {reason}. {own_program} {programs} Put the real `{tool}` before the shadows on PATH, or remove the program on PATH that leads back to a shadow.{cap}{older}{unreadable} Exit status {ARRIVAL_EXIT_CODE} means this stop.",
        own = own_identity(),
        own_program = own_program_text(own.as_deref(), tool),
        programs = programs_sentence,
        tool = tool_shown,
    );
}

/// What:
/// `fn path_text(path: &Path) -> String` is one path as the one stop line spells it:
/// quoted,
/// with every character of it that could end the line or change how the rest of it reads escaped.
/// Why:
/// A path is text the kernel lets hold a newline,
/// a quote and any control character,
/// and the line goes to a terminal that acts on all three;
/// a folder named with a newline would otherwise turn one message into two,
/// the second of which reads as the shadow's own words.
/// The escaping is the one `{:?}` gives the standard library's path:
/// `"` and `\\` escaped,
/// a newline,
/// a carriage return and a tab named,
/// every other control character as `\u{..}`,
/// and a byte that is no text as `\xNN`.
/// That rule was measured rather than assumed:
/// one run of `format!("{:?}", Path)` on 2026-11-30 printed `"/tmp/one\\ntwo"` for a path with a newline,
/// `"/tmp/pn\\\"q"` for one with a quote,
/// `"/tmp/esc\\u{1b}[31m"` for one with an escape character,
/// and `"/tmp/bad\\xFFbyte"` for one whose byte is no text.
pub fn path_text(path: &Path) -> String {
    return format!("{path:?}");
}

/// What:
/// `fn escape_for_the_line(text: &str) -> String` is a text this program was handed,
/// shown with the escaping the line gives a path:
/// the one `path_text` writes,
/// without the pair of quote characters that delimits a path.
/// Why:
/// Two texts on the line do not come from this program's own code:
/// the identity text the arriving marker carries,
/// which is shown unquoted,
/// and the name of the tool the start looked up,
/// which is shown between backticks.
/// Neither is a path,
/// so the quotes a path is shown between would read as part of it,
/// while the characters that reorder or hide text are the same problem for all three:
/// a newline ends the one line,
/// a direction override reorders the words after it,
/// and a zero-width space hides itself between them.
/// The shown text maps back to exactly one text,
/// because the escape's own backslash is escaped first,
/// so the text `gre\u{202e}p` cannot read like a name holding a direction override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escapeForTheLine = (text: string): string => JSON.stringify(text).slice(1, -1);
/// ```
fn escape_for_the_line(text: &str) -> String {
    // What:     `path_text(Path::new(text))` renders the text by the one rule this folder shows a path with, quoted.
    // Why:      The rule is written once, so a text and a path beside it can never be escaped two different ways.
    let quoted: String = path_text(Path::new(text));
    // What:     `&quoted[1..quoted.len() - 1]` is that text without its first and last byte, the two quote characters;
    // the brackets take a byte range of a text, which is `slice` in TS.
    // Why:      A quote inside the text is escaped as `\"`, so the only unescaped quotes are the two ends.
    let inner: &str = &quoted[1..quoted.len() - 1];
    // What:     `.to_string()` copies the borrowed piece into an owned text, the sibling of `&str` here.
    // Why:      `inner` borrows `quoted`, which is dropped when this function returns.
    return inner.to_string();
}

/// What:
/// `fn name_text(name: &str) -> String` is a tool's name as the line shows it between two backticks:
/// `escape_for_the_line`,
/// with a backtick of the name's own escaped.
/// Why:
/// A name is a file's name on `PATH`,
/// and the backticks around it are what delimits it;
/// a name holding a backtick would otherwise end the name the line points at and leave the rest of it reading as the
/// line's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameText = (name: string): string => escapeForTheLine(name).replaceAll('`', '\\`');
/// ```
pub fn name_text(name: &str) -> String {
    // What:     `.replace('`', "\\`")` puts one backslash before every backtick: the replacement text is a backslash and
    // a backtick, written with the backslash doubled in the Rust literal.
    // Why:      The backtick is the delimiter the sentence around the name already uses.
    return escape_for_the_line(name).replace('`', "\\`");
}

/// What:
/// `fn is_a_program(path: &Path) -> bool` says whether a path names something a person could run:
/// a file,
/// or a symbolic link that leads to one,
/// with at least one execute bit set.
/// Why:
/// The stop line names the programs of the tool's name that `PATH` holds,
/// and a folder of that name,
/// a file without an execute bit,
/// and a link that leads nowhere are none of them programs a shell would start.
fn is_a_program(path: &Path) -> bool {
    // What:     `fs::metadata(path)` asks the file system about the path, following a symbolic link, and answers
    // `Ok(metadata)` or the system's error; `let Ok(...) = ... else` takes the metadata out and runs the `else` block
    // for the error.
    // Why:      A path that is not there, or leads nowhere, is not a program.
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    // What:     `.permissions()` gives the file's permissions, and `.mode()` that set as the mode number `u32`.
    // Why:      The execute bits of that number are the whole question.
    return metadata.is_file() && (metadata.permissions().mode() & EXECUTE_BITS) != 0;
}

/// What:
/// `fn is_path_list_separator(byte: &u8) -> bool` answers whether one byte of `PATH` is the colon between two entries.
/// A `u8` is the unsigned 8-bit byte,
/// with `u16`,
/// `u32` and `usize` as wider siblings;
/// a byte is the unit `PATH` is read in.
/// Why:
/// `[u8]::split` asks a predicate over each byte by reference,
/// and naming the test keeps the loop that walks `PATH` readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPathListSeparator(byte: number): boolean {
///   return byte === 0x3a;
/// }
/// ```
fn is_path_list_separator(byte: &u8) -> bool {
    // What: `*byte` reads the byte the reference points at, and `b':'` is the ASCII colon byte literal.
    // Why: `PATH` lists its folders between colons, and a borrowed byte must be dereferenced to compare it.
    return *byte == b':';
}

/// What:
/// `pub fn programs_on_path(path_variable: &OsStr, tool: &str) -> Vec<PathBuf>` is every program called `tool`
/// that one `PATH` text holds,
/// in the order that text lists its folders.
/// Why:
/// A person who reads the stop line has to know which entries on `PATH` can lead back to a shadow,
/// and the commands that would list them are not everywhere:
/// `type -a` answers in bash and in zsh,
/// where a POSIX shell need not have the option,
/// and this machine's `sh` is bash (checked on 2026-11-30),
/// so which shell a person reads the line in is not this shadow's to know.
/// The `PATH` the shadow itself was given is at hand,
/// so the list is built from it here instead.
pub fn programs_on_path(
    path_variable: &OsStr,
    tool: &str,
) -> Vec<PathBuf> {
    // What:     `Vec::new()` is an empty growable list of owned paths; its borrowed sibling is `&[PathBuf]`.
    // Why:      The candidates are found one at a time and the line names all of them.
    let mut found: Vec<PathBuf> = Vec::new();
    // What:     `.as_bytes()` lends the `PATH` as the bytes it is made of, and
    // `split(is_path_list_separator)` walks those bytes in the pieces between colons using the named predicate,
    // each piece borrowed and none of them copied.
    // Why:      A `PATH` entry need not be text, and a walk over characters would have to put something in place of a
    // byte that is none first.
    for directory in path_variable.as_bytes().split(is_path_list_separator) {
        // What:     `directory.is_empty()` asks whether this piece holds no byte at all.
        // Why:      An empty entry means the current directory to a shell, and a directory that changes with where the
        // program is started is not one the line can tell a person to act on.
        if directory.is_empty() {
            continue;
        }
        // What:     `OsStr::from_bytes(directory)` turns one borrowed piece of those bytes back into
        // operating-system text, and `.join(tool)` appends the tool's name to it as a path.
        // Why:      That path is what the file system is asked about on the next line.
        let candidate: PathBuf = Path::new(OsStr::from_bytes(directory)).join(tool);
        if !is_a_program(&candidate) {
            continue;
        }
        found.push(candidate);
    }
    return found;
}

/// What:
/// `fn own_program_text(own: Option<&Path>, tool: &str) -> String` is the sentence that names the program this line is
/// about by its own path and the name it runs as,
/// or says that this system would not name it.
/// Why:
/// The two identities on the line can be the same crate and the same version on both sides,
/// which is what a wrapper script that execs the tool by name produces (issue 6766);
/// the stopped program's own path is then the one thing that says which file a person is dealing with.
/// The name it runs as says which end of a chain that changed names this shadow is,
/// because the marker names the tool of the start before it.
/// `None` is this system refusing to name its own running program,
/// which no repair of `PATH` answers,
/// so the sentence says that instead of naming a path that would be wrong.
fn own_program_text(
    own: Option<&Path>,
    tool: &str,
) -> String {
    // What:     `name_text(tool)` is the name this shadow runs as, shown by the rule every name on the line is shown by.
    // Why:      The sentence and the name are both read by a person, and a character that reorders or hides text would
    // make the name read as another one.
    let tool_shown: String = name_text(tool);
    // What:     `match own { Some(path) => ..., None => ... }` picks the arm for the case at hand and binds the path
    // in the first one; the two arms are the same `String` type, so both give the sentence.
    // Why:      A path that was not read has nothing to print.
    return match own {
        Some(path) => format!(
            "This shadow is the program at {} and runs as `{tool_shown}`.",
            path_text(path)
        ),
        None => format!(
            "This shadow is the program at a path this system would not name, and it runs as `{tool_shown}`."
        ),
    };
}

/// What:
/// `fn programs_text(tool: &str, found: &[PathBuf]) -> String` is the sentence that names the programs called `tool`
/// that `PATH` holds,
/// or says that it holds none.
/// Why:
/// The reason a shadow stopped is an entry on `PATH`,
/// and a person can act only on entries they can see;
/// a `PATH` that holds no program of that name is said as well,
/// because the lookup that chose the program this shadow was started as then went through something that is gone.
pub fn programs_text(
    tool: &str,
    found: &[PathBuf],
) -> String {
    // What:     `name_text(tool)` is the tool's name as the line shows it, escaped by the rule the listed paths use.
    // Why:      The sentence names the entry a person has to remove or reorder on `PATH`, so that name has to read back
    // as the one name on disk.
    let tool_shown: String = name_text(tool);
    if found.is_empty() {
        return format!("No program called `{tool_shown}` is on the PATH it was given.");
    }
    // What:     `Vec::with_capacity(found.len())` makes a growable list that can hold one text per path without
    // growing, and its borrowed sibling is `&[String]`.
    // Why:      The count is known here, and each path becomes one piece of the list the sentence joins.
    let mut texts: Vec<String> = Vec::with_capacity(found.len());
    for path in found {
        texts.push(path_text(path));
    }
    // `.join(", ")` puts the pieces into one owned `String` with a comma and a space between them.
    return format!(
        "The programs called `{tool_shown}` on the PATH it was given are {}.",
        texts.join(", ")
    );
}
