//! What:
//! The marker a shadow puts in the environment of the program it starts,
//! and the rule that reads it at the next shadow's start.
//! Why:
//! What no test of a file can recognize (a script that runs a shadow,
//! a launcher with no record)
//! is stopped by the start itself:
//! the marker names the starting process and its birth identity,
//! the name of the tool that start looked up,
//! and how many shadow starts this chain has made.
//! That process or its direct child decides on the name the marker holds,
//! and the count decides for any process that inherits the marker:
//! a count at its cap stops the start whoever the marker was written for,
//! which is what ends a ring a program the starter ran makes by running this shadow as a child of its own
//! (measured 2026-11-30T21:12:10-05:00:
//! such a `cargo` started this shadow 62 times before the scope refused another process,
//! and every start's marker counted `hop=1`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function arrivalAtThisProcess(): Arrival | undefined { /* env marker + own/parent pid and birth */ }
//! function arrivalStop(arrival: Arrival, ownTool: string): ArrivalStop | undefined {
//!   /* the same name, or a chain too long */
//! }
//! ```
//!
//! The rule a release that adds a field has to keep.
//! The marker grows by appending named fields after the ones a release already writes,
//! as this release appended `hop=` and `tool=` after the starting shadow's identity text.
//! Whose releases it covers.
//! Two readers of this marker are installed,
//! and the rule below covers one of them:
//! a reader that finds each field by its name,
//! and one that cuts the tail at its last ` tool=`,
//! and then at its last ` hop=`.
//! Only the first kind is covered.
//! The by-name reader is this release (`cargo-shadow` `0.1.5-alpha.28`) and `mpm-shadow` `0.2.7-alpha.31`.
//! The tail-cutting reader is what the other three installed tools answer with:
//! `mpm-shadow` `0.2.7-alpha.30`,
//! `pnpm-shadow` `0.1.3-alpha.3` and `search-shadow` `0.2.3-alpha.3`,
//! each of which cuts ` tool=` and ` hop=` from the end of the marker.
//! For those three,
//! a field written after `tool=` becomes part of the tool's name
//! (so the same-tool stop never fires there and only the hop cap of eight ends a chain),
//! and a field written between the two makes the count unreadable
//! (so a start under them stops as one an older release made).
//! Nothing writes a third field today,
//! which is why nothing misreads now.
//! When `pnpm-shadow` and `search-shadow` release a by-name reader,
//! this passage names their first such release too,
//! and the three tail-cutting releases age out of the installed set.
//! A later field keeps every release that reads by name working when it holds to four things:
//! it is written as one word of the shape ` name=value`,
//! after every field that release already wrote,
//! with no space in its name;
//! its value holds no ` hop=` and no ` tool=`,
//! because a release that predates the field reads those two names anywhere after the identity text,
//! and it holds no word that looks like `name=value` unless that word is meant as another field;
//! its value may hold spaces,
//! because a field's value ends where the next word of that shape begins,
//! so a plain word after a named field continues that field's value;
//! and the order of the fields is the one thing a later field may change,
//! because a by-name reader finds them wherever they sit,
//! so ` hop=1 epoch=2 tool=pnpm` and ` hop=1 tool=pnpm epoch=2` name the same tool and the same count.
//! A release that writes a field must not put a bare word where a value is expected,
//! and must not change the meaning of a field already written,
//! because a release that predates the change will still read it by that name.
/// Imports the borrowed and owned operating-system text types,
/// `OsStr` and `OsString`:
/// their siblings are `String` and `&str`,
/// which are always valid UTF-8 and so cannot hold a path the kernel allows.
/// Why:
/// A `PATH` entry and a path the kernel hands out are bytes,
/// not characters.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports the file-system module that reads `/proc/<pid>/stat`.
use std::fs;
/// Imports the Unix view of an operating-system text as the bytes it is made of,
/// and the way back from those bytes to the text:
/// `as_bytes` and `from_bytes` are the two methods it adds.
/// Why:
/// A `PATH` is split at the colon byte,
/// and one entry the person wrote may be no text at all.
use std::os::unix::ffi::OsStrExt;
/// Imports the trait that gives a file's permissions their Unix mode number.
/// Why:
/// Whether a file can be started is a question about that number's execute bits.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types:
/// `Path` is a borrowed view of the bytes of a path,
/// and `PathBuf` an owned one.
/// Why:
/// The programs the stop line names are collected as owned paths,
/// and the helpers here take them borrowed.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the command type whose environment gets the marker.
use std::process::Command;

/// Imports what this program says it is.
use super::identity_text::own_identity;

/// The environment variable that carries the arrival marker from a shadow to the program it starts.
pub const ARRIVAL_VARIABLE: &str = "MONOCHROMATIC_SHADOW_STARTED_BY";

/// The exit status of a shadow that was started by a shadow.
pub const ARRIVAL_EXIT_CODE: i32 = 2;

/// What:
/// `pub const MAX_ARRIVAL_HOPS: u32 = 8;` is how many shadow starts one chain of starts may make,
/// counted as `u32` (the sibling widths a reader might expect are `u16` and `u64` for counting,
/// and `i32` for a signed count).
/// Why:
/// A chain whose programs keep leading to one another under other names never reaches a program that runs no shadow,
/// so a count of starts is what ends it;
/// it is `u32` because it is written into the marker as decimal text and parsed back,
/// and a narrower width would need a conversion at each side while a wider one buys nothing.
/// Where eight comes from,
/// and what it does not rest on:
/// a chain of this tool's own name mapping was run on 2026-11-30,
/// by running the installed `search-shadow` under its `egrep` name with `PATH` holding its own `grep` shadow and the system's `/usr/bin/egrep`,
/// a script whose work ends in `exec grep`,
/// and it made two shadow starts:
/// one under `egrep`,
/// and one under `grep` that the system's own script handed it.
/// What the run printed is the second start's refusal by the same-name rule,
/// "it was started by ...
/// as the real `grep`",
/// so the real tool was never started and no marker naming the real tool exists in that run;
/// the count of two is read from that line and not from a marker,
/// and the release that ran it predates the marker field that counts starts (`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// the section "The longest honest chain,
/// two starts").
/// Eight is four times that,
/// which leaves room for two more hand-overs of the same shape before a stop that would have been a loop.
/// It is not a measurement of a longer chain nobody has written:
/// no record of one was found in `package/search-shadow`,
/// this package's `doc/` or its README,
/// and `MAX_LAUNCHER_HOPS` in `launcher_chain.rs` is the same figure,
/// written there as a delegated pick under the owner's rule that nothing waits without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ARRIVAL_HOPS = 8; // four times the two starts an honest chain of the family makes
/// ```
pub const MAX_ARRIVAL_HOPS: u32 = 8;

/// What:
/// The longest chain of shadow starts this tool's own name mapping was run to make:
/// two,
/// under the name `egrep` and then under the name `grep` that the system's own script handed it.
/// Why:
/// `MAX_ARRIVAL_HOPS` is a limit someone has to be able to judge against what real chains do,
/// and the figure is what one run printed rather than a reading of the code:
/// the run,
/// and the line its count is read from,
/// are in `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// and that line is a refusal and not a marker naming the real tool.
/// A control holds the shipped bound above four times this,
/// so a bound that shrank toward a real chain would fail the suite rather than only the sentence beside it.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LONGEST_HONEST_CHAIN_MEASURED = 2;
/// ```
pub const THE_LONGEST_HONEST_CHAIN_MEASURED: u32 = 2;

/// How a shadow starts the program it chose.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartMode {
    /// The shadow replaces itself with the program:
    /// the process number stays.
    Exec,
    /// The shadow runs the program as a child and waits:
    /// the child's parent is the shadow.
    Spawn,
}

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

/// What an arrival marker says,
/// taken apart.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Arrival {
    /// How the starting shadow started the program.
    pub mode: StartMode,
    /// The process number of the starting shadow.
    pub pid: u32,
    /// The birth identity of that process,
    /// which changes when its number is reused.
    pub birth: String,
    /// The crate name and version of the starting shadow.
    pub starter: String,
    /// What:
    ///     `tool` is the name of the tool the starting shadow looked up,
    ///     such as `grep` or `egrep`,
    ///     held as `Option<String>`.
    ///     Its siblings are `String`,
    ///     which cannot say "this marker does not name one",
    ///     and `&str`,
    ///     which would borrow text the environment does not keep.
    /// Why:
    ///     A shadow reached under a name other than this one got there through a script of the family,
    ///     as GNU's `egrep` does with its last line `exec grep`,
    ///     and that is not a loop and must run.
    ///     `None` means the marker was written by a release before this field existed.
    pub tool: Option<String>,
    /// What:
    ///     `hops` is how many shadow starts this chain of starts has made,
    ///     the first one counted as one,
    ///     held as `Option<u32>`.
    ///     Its siblings are `u32`,
    ///     which cannot say "this marker does not count",
    ///     and `u64`,
    ///     which would need a conversion for no reachable gain.
    /// Why:
    ///     A chain that changes its name at every start never repeats one,
    ///     and only a count ends it.
    ///     `None` means the marker was written by a release before this field existed.
    pub hops: Option<u32>,
}

/// What:
/// `pub fn birth_in(stat_text: &str) -> String` is the start time in clock ticks since boot that a `/proc/<pid>/stat` text names (field 22),
/// or `?` when the text has no such field.
/// Why:
/// The name field of that file may hold spaces and brackets,
/// so the fields are counted after its last closing bracket.
pub fn birth_in(stat_text: &str) -> String {
    let Some((_, after_name)) = stat_text.rsplit_once(')') else {
        return "?".to_string();
    };
    return after_name
        .split_whitespace()
        .nth(19)
        .unwrap_or("?")
        .to_string();
}

/// What:
/// `pub fn process_birth(pid: u32) -> String` is the birth identity of a process,
/// or `?` when it cannot be read.
/// Why:
/// A process number alone can name a later process once the first has ended;
/// the start time cannot.
pub fn process_birth(pid: u32) -> String {
    return match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(text) => birth_in(&text),
        Err(_) => "?".to_string(),
    };
}

/// What:
/// `pub fn arrival_value(mode: StartMode, tool: &str, hops: u32) -> String` is the marker a shadow puts in the
/// environment of the program it starts:
/// the start mode,
/// the process number and birth identity of this shadow,
/// its identity text,
/// the number of shadow starts of this chain
/// and the name of the tool this start looked up.
/// Why:
/// The program,
/// if it is a shadow,
/// finds that a shadow started it,
/// and whether the name it runs as is the one this start looked up;
/// the two named fields sit at the end,
/// where a release that predates them reads them as part of the starter's identity and still stops,
/// and the module doc above says what a release that adds a field after them has to keep true.
pub fn arrival_value(
    mode: StartMode,
    tool: &str,
    hops: u32,
) -> String {
    let word: &str = match mode {
        StartMode::Exec => "exec",
        StartMode::Spawn => "spawn",
    };
    let pid: u32 = std::process::id();
    return format!(
        "{word} {pid} {} {} hop={hops} tool={tool}",
        process_birth(pid),
        own_identity()
    );
}

/// What:
/// `fn keyed_field(token: &str) -> Option<(&str, &str)>` says whether one space-separated word of the marker is a
/// named field,
/// and answers its name and its text when it is,
/// or nothing when it is a plain word.
/// Why:
/// The appended fields are told apart from the identity text of the starting shadow,
/// which is plain words,
/// by their shape alone:
/// a name,
/// one equals sign,
/// and a text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyedField(token: string): [string, string] | undefined { /* the part before the first '=', or undefined */ }
/// ```
fn keyed_field(token: &str) -> Option<(&str, &str)> {
    // What:     `token.split_once('=')` cuts the word at its FIRST equals sign and answers `Some([before, after])`,
    // or `None` when the word holds no equals sign; the `?` returns `None` from this function in that case.
    // Why:      A plain word of the identity text is answered as "not a field" instead of being read as one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = firstSplit(token, '=');
    // if (cut === undefined) return undefined;
    // ```
    let (key, value): (&str, &str) = token.split_once('=')?;
    // What:     `key.is_empty()` asks the name part whether it holds no character at all.
    // Why:      A word that starts with an equals sign names nothing, so it is not a field.
    if key.is_empty() {
        return None;
    }
    // What:     `Some((key, value))` is the present case of `Option`, wrapping the two borrowed halves of the word.
    // Why:      The caller needs the name to look its field up and the text to keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [key, value];
    // ```
    return Some((key, value));
}

/// What:
/// `fn new_fields(text: &str) -> Option<(String, u32, String)>` reads the fields this release and any later one appends
/// to the marker (the number of starts,
/// the tool name,
/// and any field a later release adds),
/// or answers nothing when the text does not carry both of the two this release knows.
/// Why:
/// The appended fields are found by their name wherever they sit after the identity text,
/// and one field ends where the next named field begins,
/// whatever that field is named:
/// a release that adds one at the end,
/// or between two of these,
/// still leaves the tool name this release needs readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newFields(text: string): [string, number, string] | undefined { /* named fields anywhere, or undefined */ }
/// ```
fn new_fields(text: &str) -> Option<(String, u32, String)> {
    // What:     `Vec::new()` makes an empty growable list; here it holds the plain words of the starting shadow's
    // identity text, borrowed from `text`.
    // Why:      Where the identity text ends and the first named field begins is only known as the words are read,
    // so the words are collected and joined again at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const starterParts: string[] = [];
    // ```
    let mut starter_parts: Vec<&str> = Vec::new();
    // What:     The same list type holds each field as its name and its text, both owned `String`s.
    // Why:      A field's text may run over more than one word (the tool name may hold a space), so it is grown after
    // the first word is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields: [string, string][] = [];
    // ```
    let mut fields: Vec<(String, String)> = Vec::new();
    // What:     This flag says whether the first named field has been met yet.
    // Why:      Every plain word before it belongs to the identity text and every plain word after it continues the
    // text of the field before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inFields = false;
    // ```
    let mut in_fields: bool = false;
    // What:     `text.split(' ')` walks the words of the tail one at a time, without the spaces between them.
    // Why:      A named field is a whole word, and the identity text is the words before the first of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const token of text.split(' ')) { /* ... */ }
    // ```
    for token in text.split(' ') {
        // What:     `if let Some((key, value)) = keyed_field(token)` runs the block only when this word is a named
        // field, and takes its name and text apart on the way.
        // Why:      A named field starts a new field; every other word continues one or belongs to the identity text.
        if let Some((key, value)) = keyed_field(token) {
            in_fields = true;
            // What:     `.to_string()` on each borrowed half allocates an owned `String` copy of it, and the tuple is
            // pushed onto the end of the field list.
            // Why:      The text of a field outlives the loop's borrow of `text`, because words after it are appended.
            fields.push((key.to_string(), value.to_string()));
        } else if in_fields {
            // What:     `fields.last_mut()` borrows the last field for writing, which is the one a plain word here
            // continues; the two `push` calls append a space and then the word to that field's text.
            // Why:      The tool name may hold a space, and a space is what the next word returns to the field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const last = fields[fields.length - 1];
            // if (last !== undefined) last[1] += ' ' + token;
            // ```
            if let Some(last) = fields.last_mut() {
                last.1.push(' ');
                last.1.push_str(token);
            }
        } else {
            // What:     `starter_parts.push(token)` appends the borrowed word to the identity text's words.
            // Why:      These words are what an older release wrote as the whole tail, and the line this release
            // prints names the starting shadow with them.
            starter_parts.push(token);
        }
    }
    // What:     This is the number of starts, absent until a field named `hop` is met.
    // Why:      A marker from a release before that field carries no count, and this release then behaves as it did
    // before the field existed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hopField: number | undefined = undefined;
    // ```
    let mut hop_field: Option<u32> = None;
    // What:     This is the tool name, absent until a field named `tool` is met.
    // Why:      The name is what the reader decides a loop on, and `None` means the marker cannot say it.
    let mut tool_field: Option<String> = None;
    // What:     `for (key, value) in fields` takes each field by value, name and text apart.
    // Why:      Only two names mean anything to this release; every other field is one a later release added and is
    // ignored here instead of being read as part of a value.
    for (key, value) in fields {
        // What:     `match key.as_str()` chooses on the field's name, which `.as_str()` lends as the borrowed text form
        // `match` compares against the literals below.
        // Why:      One arm per name this release knows, and one arm for every name a later release adds.
        match key.as_str() {
            "hop" => {
                // What:     A second field named `hop` makes the marker one nothing here wrote, and `return None`
                // answers "the fields are not readable" instead of picking one of the two.
                // Why:      Picking either would be a guess about a marker written by something unknown, and the
                // caller then stops the start, which is the safe direction.
                if hop_field.is_some() {
                    return None;
                }
                // What:     `value.parse().ok()?` reads the text as a `u32`; `.ok()` turns `Ok(n)` into `Some(n)` and
                // `Err(...)` into `None`, and the `?` answers the absent case with `None` from this function.
                // Why:      A field that is not a number was written by nothing here, and the whole tail is then read
                // as the identity text, which stops the start.
                hop_field = Some(value.parse().ok()?);
            }
            "tool" => {
                // The same duplicate rule as `hop` above, for the same reason.
                if tool_field.is_some() {
                    return None;
                }
                // What:     `Some(value)` is the present case of `Option`, wrapping the owned name text.
                // Why:      The caller compares it with the name this shadow runs as.
                tool_field = Some(value);
            }
            // What:     `_ => {}` is the arm for every other name, and it does nothing.
            // Why:      A field a later release appended is not this release's to interpret, and reading it as part
            // of the tool name is the defect this arm exists to end.
            _ => {}
        }
    }
    // What:     `hop_field?` takes the number out of its `Option` and answers `None` from this function when it is
    // absent.
    // Why:      Both fields are what this release's reader needs together; one alone is read as the older shape.
    let hops: u32 = hop_field?;
    // The same take for the tool name.
    let tool: String = tool_field?;
    if tool.is_empty() {
        return None;
    }
    // What:     `starter_parts.join(" ")` puts the borrowed identity words back into one owned `String`, one space
    // between them, and the tuple of that text, the count and the name is the return value.
    // Why:      The caller needs the identity text unchanged and the two fields apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [tool, hops, starterParts.join(' ')];
    // ```
    return Some((tool, hops, starter_parts.join(" ")));
}

/// What:
/// `fn split_tail(text: &str) -> (Option<String>, Option<u32>, String)` splits the part of the marker that follows the
/// birth identity into the named fields it can read and the identity text of the starting shadow.
/// Why:
/// A marker from a release before those fields carries only the identity text,
/// and that whole text is what the older release wrote there;
/// a marker from a later release may carry fields this release has never heard of,
/// which stay out of both parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitTail(text: string): [string | undefined, number | undefined, string] { ... }
/// ```
fn split_tail(text: &str) -> (Option<String>, Option<u32>, String) {
    let Some((tool, hops, starter)) = new_fields(text) else {
        // What:     This tuple is the return value for a marker from an older release: no tool name, no count, and the
        // whole tail as the starter's identity, copied into an owned `String` because the caller keeps it.
        // Why:      A shadow then stops on it as that release intends, instead of running the real tool once more.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [undefined, undefined, text];
        // ```
        return (None, None, text.to_string());
    };
    // What:     `Some(tool)` and `Some(hops)` are the present cases of `Option`; this tuple is the return value for a
    // marker of this release.
    // Why:      Hand the caller the two fields and the identity text apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [tool, hops, starter];
    // ```
    return (Some(tool), Some(hops), starter);
}

/// What:
/// `pub fn parse_arrival(text: &str) -> Option<Arrival>` reads what `arrival_value` wrote;
/// any other text is `None`.
/// Why:
/// A value left by anything else,
/// or a damaged one,
/// is never believed:
/// the shadow behaves as if started fresh.
/// The tool name and the count are absent for a marker a release before them wrote,
/// which is still a marker.
pub fn parse_arrival(text: &str) -> Option<Arrival> {
    let mut fields = text.splitn(4, ' ');
    let mode: StartMode = match fields.next()? {
        "exec" => StartMode::Exec,
        "spawn" => StartMode::Spawn,
        _ => return None,
    };
    let pid: u32 = fields.next()?.parse().ok()?;
    let birth: String = fields.next()?.to_string();
    // What:     `fields.next()?` takes the whole remainder of the text as one borrowed `&str`, the fourth and last
    // piece `splitn(4, ' ')` makes, and answers `None` when the text had only three fields.
    // Why:      The identity text holds a space of its own, so the remainder is one piece and the two appended fields
    // are split off it afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = text.split(' ', 4)[3];
    // if (tail === undefined) return undefined;
    // ```
    let tail: &str = fields.next()?;
    let (tool, hops, starter): (Option<String>, Option<u32>, String) = split_tail(tail);
    return Some(Arrival {
        mode,
        pid,
        birth,
        starter,
        tool,
        hops,
    });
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
/// `pub fn arrival_in_this_environment() -> Option<Arrival>` is the arrival marker this process inherited,
/// whoever the marker names,
/// or nothing when the environment holds none.
/// Why:
/// The count has to survive a hand-off the marker is not meant for:
/// a program this shadow started can run a shadow as a child of its own,
/// and that shadow carries the marker of a chain it is part of.
/// Reading it without asking who it is meant for is what carries the count and what lets the cap end such a ring.
pub fn arrival_in_this_environment() -> Option<Arrival> {
    // What:     `std::env::var(...)` reads the marker as `String` text and answers a `Result`; `.ok()` turns the read
    // into `Option<String>`, and `?` returns `None` from this function when the variable is absent or is not text.
    // Why:      A shadow started with no marker is the first of its chain, and one started with a value that is not
    // text has nothing this rule can read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = process.env[MONOCHROMATIC_SHADOW_STARTED_BY];
    // if (text === undefined) return undefined;
    // ```
    let text: String = std::env::var(ARRIVAL_VARIABLE).ok()?;
    // What:     `parse_arrival(&text)?` reads the marker's fields and answers `None` from this function for text that is
    // not one.
    // Why:      A value anything else wrote is never believed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseArrival(text);
    // ```
    return parse_arrival(&text);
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
    // `split(|byte| return *byte == b':')` walks those bytes in the pieces between colons,
    // each piece borrowed and none of them copied;
    // the `return` is this repository's `clippy::implicit-return` rule, which wants a closure's value handed back by a
    // statement.
    // Why:      A `PATH` entry need not be text, and a walk over characters would have to put something in place of a
    // byte that is none first.
    for directory in path_variable.as_bytes().split(|byte| return *byte == b':') {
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
/// `fn own_program_text(own: Option<&Path>) -> String` is the sentence that names the program this line is about by its
/// own path,
/// or says that this system would not name it.
/// Why:
/// The two identities on the line can be the same crate and the same version on both sides,
/// which is what a wrapper script that execs the tool by name produces (issue 6766);
/// the stopped program's own path is then the one thing that says which file a person is dealing with.
/// `None` is this system refusing to name its own running program,
/// which no repair of `PATH` answers,
/// so the sentence says that instead of naming a path that would be wrong.
fn own_program_text(own: Option<&Path>) -> String {
    // What:     `match own { Some(path) => ..., None => ... }` picks the arm for the case at hand and binds the path
    // in the first one; the two arms are the same `String` type, so both give the sentence.
    // Why:      A path that was not read has nothing to print.
    return match own {
        Some(path) => format!("This shadow is the program at {}.", path_text(path)),
        None => "This shadow is the program at a path this system would not name.".to_string(),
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
    if found.is_empty() {
        return format!("No program called `{tool}` is on the PATH it was given.");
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
        "The programs called `{tool}` on the PATH it was given are {}.",
        texts.join(", ")
    );
}

/// What:
/// `pub fn arrival_line(tool: &str, arrival: &Arrival, stop: ArrivalStop) -> String` is the one line printed when a
/// shadow was started by a shadow.
/// Why:
/// It names the stopped shadow,
/// the program file that shadow is (by its own path),
/// the shadow that started it,
/// the tool,
/// the programs of that name the `PATH` it was given holds,
/// the reason this arrival is a loop
/// and what to do,
/// so a reader who knows nothing about shadows can act.
pub fn arrival_line(
    tool: &str,
    arrival: &Arrival,
    stop: ArrivalStop,
) -> String {
    // What:     `match stop { ... }` picks the opening for what happened; each arm is a `String`, text built at run time
    // from the marker's own fields (the borrowed sibling is `&str`).
    // Why:      A marker written for this process started this very process, while one handed on through a program in
    // between names a process further up, and a line that said "started by" for that one would name the wrong process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opening = stop === 'too-many-hops-through-another-process'
    //   ? `because a program in between handed it the marker written by ${starter} (process ${pid}) for the real \`${tool}\``
    //   : `because it was started by ${starter} (process ${pid}) as the real \`${tool}\``;
    // ```
    let opening: String = match stop {
        ArrivalStop::TooManyHopsThroughAnotherProcess => format!(
            "because a program in between handed it the marker written by {starter} (process {pid}) for the real `{tool}`",
            starter = arrival.starter,
            pid = arrival.pid,
        ),
        _ => format!(
            "because it was started by {starter} (process {pid}) as the real `{tool}`",
            starter = arrival.starter,
            pid = arrival.pid,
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
            "this chain of starts has changed names as many times as one chain of starts may"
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
    // What:     `std::env::var_os("PATH")` answers the `PATH` as operating-system text, and `.unwrap_or_default()`
    // puts the empty text in its place when this program was started with none.
    // Why:      The list of programs has to be read from the `PATH` this shadow was given, which is not the same one the
    // person's shell holds when a wrapper narrowed it.
    let path_variable: OsString = std::env::var_os("PATH").unwrap_or_default();
    let programs: Vec<PathBuf> = programs_on_path(&path_variable, tool);
    // What:     `std::env::current_exe().ok()` asks the system for this program's own path and turns the answer into
    // `Some(path)` or, when the system refused, into `None`; `.as_deref()` lends that path as the borrowed `&Path` the
    // helper takes.
    // Why:      `/proc/self/exe` names the file that is running, which is this program and not the shell's idea of what
    // it typed.
    let own: Option<PathBuf> = std::env::current_exe().ok();
    return format!(
        "{own}: stopped at once, before doing anything, {opening}; a shadow never starts a shadow, and {reason}. {own_program} {programs} Put the real `{tool}` before the shadows on PATH, or remove the program on PATH that leads back to a shadow.{older} Exit status {ARRIVAL_EXIT_CODE} means this stop.",
        own = own_identity(),
        own_program = own_program_text(own.as_deref()),
        programs = programs_text(tool, &programs),
    );
}

/// What:
/// `pub fn mark_start(command: &mut Command, mode: StartMode, tool: &str)` adds the arrival marker to the environment
/// of a command that starts the real program.
/// Why:
/// Every start of a real program carries it,
/// so a shadow among the programs reached (a launcher with no record,
/// a script) decides on arrival;
/// the count continues the one this shadow inherited,
/// whoever that marker was written for,
/// so a chain that changes names,
/// or hands itself on through a program it started,
/// still ends.
pub fn mark_start(
    command: &mut Command,
    mode: StartMode,
    tool: &str,
) {
    // What:     This starts at zero and is overwritten by the count this shadow inherited, when it inherited one.
    // Why:      The first shadow of a chain writes one, and each further start of the same chain writes the next
    // number, so the count never restarts inside a chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hopsIn = 0;
    // ```
    let mut hops_in: u32 = 0;
    // What:     `if let Some(found) = ... && let Some(hops) = found.hops` runs the block when both are present: the
    // environment holds a marker, and that marker counts the starts of its chain.
    // Why:      The count is read whoever the marker was written for, because a program this shadow started can run the
    // next shadow as its own child: that shadow is not the process the marker names, and a count that started again at
    // one there would never reach the cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = arrivalInThisEnvironment();
    // if (found !== undefined && found.hops !== undefined) hopsIn = found.hops;
    // ```
    if let Some(found) = arrival_in_this_environment()
        && let Some(hops) = found.hops
    {
        hops_in = hops;
    }
    // `hops_in + 1` counts this start, and the marker goes into the child's environment only.
    command.env(ARRIVAL_VARIABLE, arrival_value(mode, tool, hops_in + 1));
}
