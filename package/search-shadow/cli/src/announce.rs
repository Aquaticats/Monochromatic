//! What:
//! The "say that this is a shadow" feature:
//! when a shadowed tool is started with exactly one argument that asks for its version or its help,
//! the real tool runs as usual and the shadow then adds one line (version) or
//! one short section (help) on standard error that names the shadow,
//! its version and the real binary's path.
//! Why:
//! A shadow is invisible by design,
//! so `rg --version` printed only ripgrep's version and nobody could tell that `rg` was a shadow.
//! The convention follows the `hub` wrapper,
//! which prints git's version line and then its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // announce.ts
//! export function announcementFor(name: string, args: string[]): 'version' | 'help' | undefined { ... }
//! export function runAnnounced(name: string, real: string, args: string[], kind: 'version' | 'help'): number { ... }
//! ```

/// Imports the owned operating-system text type,
/// the shape of an argument that may not be valid UTF-8.
use std::ffi::OsString;

/// Imports `Write` (the trait that adds `write_all` and `flush` to standard error).
use std::io::{
    self,
    Write,
};

/// Imports `Path` (a borrowed read-only path).
use std::path::{
    self,
    Path,
};

/// Imports `Command` (the builder that starts the real tool) and `ExitStatus` (how it ended).
use std::process::{
    Command,
    ExitStatus,
};

/// Imports the shell's exit code for a child that ended,
/// which the announcement reports after adding its own line or section.
use crate::child_exit::shell_exit_code;

/// Imports the parts a refused start prints,
/// and the reason they describe.
use crate::refused_start::{
    RefusedStart,
    StartFault,
};
/// Imports the check of the chosen program and the arrival marker of its start.
use crate::shadow_identity::{
    StartMode,
    Vetted,
    mark_start,
    vet,
};

/// Imports the escape-hatch variable name (printed in the help section),
/// the cap and the status a capped run ends with (printed there too),
/// and the exit code for a real tool that cannot start.
use crate::constants::{
    ALLOW_WIDE_VARIABLE,
    CAPPED_EXIT_CODE,
    EXEC_FAILED_EXIT_CODE,
    MAX_OUTPUT_BYTES,
};

/// Imports the question the cap turns on for one name,
/// so the help section says what the shipped decision does,
/// instead of repeating it in words of its own.
use crate::output_cap::cap_never_applies_to;

/// What:
/// `pub enum Announcement { Version, Help }` declares a type whose value is exactly one of the two listed
/// variants (a TS union of string literals).
/// Why:
/// The two requests add different text,
/// so the caller says which one it saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Announcement = 'version' | 'help';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Announcement {
    /// The tool was asked for its version;
    /// the shadow adds one line.
    Version,
    /// The tool was asked for its help;
    /// the shadow adds one section.
    Help,
}

/// What:
/// `pub struct AnnouncedFlags { ... }` declares a record of two lists of borrowed texts that live for the whole
/// program (`&'static`).
/// Why:
/// Each tool spells its version and help flags differently:
/// `-h` is help for `rg` but "human-readable" for `du`,
/// and `-V` is version for `rg` but an error for `find`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AnnouncedFlags { version: readonly string[]; help: readonly string[] }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnnouncedFlags {
    /// The single arguments that make the tool print its version.
    pub version: &'static [&'static str],
    /// The single arguments that make the tool print its help.
    pub help: &'static [&'static str],
}

/// What:
/// `pub fn announced_flags(name: &str) -> Option<AnnouncedFlags>` declares a public function that returns the
/// flags of one shadowed tool,
/// or nothing for a name that is not shadowed.
/// Why:
/// Each row was read off the real tool's own `--version`,
/// `--help` and short flags (ripgrep,
/// GNU grep,
/// ugrep,
/// ag,
/// ack,
/// GNU find,
/// fd,
/// bfs,
/// tree,
/// GNU du and uutils du,
/// ncdu,
/// tokei,
/// cloc),
/// so a short flag that means something else in one tool (`du -h`,
/// `tree -h`,
/// `grep -h`,
/// `ack -h`) is never taken for help.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function announcedFlags(name: string): AnnouncedFlags | undefined { switch (name) { ... } }
/// ```
pub fn announced_flags(name: &str) -> Option<AnnouncedFlags> {
    // What:     `match name { "rg" | "fd" => ..., _ => ... }` picks the branch whose pattern equals `name`; `|` joins
    // alternatives and `_` is the catch-all.
    // Why:      One row per group of tools that share a spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) { case 'rg': case 'fd': return {...}; default: return undefined; }
    // ```
    return match name {
        "rg" | "fd" | "fdfind" | "ag" | "tokei" => Some(AnnouncedFlags {
            version: &["--version", "-V"],
            help: &["--help", "-h"],
        }),
        "ncdu" => Some(AnnouncedFlags {
            version: &["--version", "-V"],
            help: &["--help", "-h", "-?"],
        }),
        "grep" | "egrep" | "fgrep" => Some(AnnouncedFlags {
            version: &["--version", "-V"],
            help: &["--help"],
        }),
        "ugrep" | "ug" => Some(AnnouncedFlags {
            version: &["--version", "-V"],
            help: &["--help", "-?"],
        }),
        "find" | "bfs" => Some(AnnouncedFlags {
            version: &["--version", "-version"],
            help: &["--help", "-help"],
        }),
        "ack" | "tree" | "cloc" => Some(AnnouncedFlags {
            version: &["--version"],
            help: &["--help"],
        }),
        // `du` is two programs: GNU's rejects `-V`, and uutils', which Ubuntu 26.04 ships as `du`, prints its
        // version for it. After GNU's refusal the added line only names the shadow.
        "du" => Some(AnnouncedFlags {
            version: &["--version", "-V"],
            help: &["--help"],
        }),
        _ => None,
    };
}

/// What:
/// `pub fn announcement_for(name: &str, arguments: &[OsString]) -> Option<Announcement>` declares a public
/// function that decides whether this run asks for a version or a help.
/// Why:
/// Only a top-level request counts:
/// the whole argument list is exactly one of the tool's version or help flags.
/// Anything else (`rg --version foo`,
/// `grep -h x`,
/// a pattern,
/// no arguments) runs untouched,
/// because only the lone flag is certainly a request for the tool itself and not for a sub-feature of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function announcementFor(name: string, args: Buffer[]): Announcement | undefined {
///   const flags = announcedFlags(name);
///   if (flags === undefined || args.length !== 1) return undefined;
///   ...
/// }
/// ```
pub fn announcement_for(
    name: &str,
    arguments: &[OsString],
) -> Option<Announcement> {
    let flags: AnnouncedFlags = announced_flags(name)?;
    if arguments.len() != 1 {
        return None;
    }
    // `arguments[0] == *flag` compares an operating-system text with a `&str` byte for byte, so an argument that is
    // not valid UTF-8 never equals a flag.
    let only: &OsString = &arguments[0];
    for flag in flags.version {
        if *only == **flag {
            return Some(Announcement::Version);
        }
    }
    for flag in flags.help {
        if *only == **flag {
            return Some(Announcement::Help);
        }
    }
    return None;
}

/// What:
/// `fn absolute(real: &Path) -> String` declares a private function returning the real binary's path as text,
/// made absolute without following symlinks.
/// Why:
/// A relative PATH entry would otherwise print a path that means something else from another directory.
/// The symlinks stay unresolved so the line shows the PATH entry that won,
/// which is what `command -v` would show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absolute = (real: string) => path.resolve(real);
/// ```
fn absolute(real: &Path) -> String {
    // `match` picks the branch for the success or the failure of making the path absolute; on failure the path is used as given.
    return match path::absolute(real) {
        Ok(resolved) => resolved.display().to_string(),
        Err(_) => real.display().to_string(),
    };
}

/// What:
/// `pub fn version_line(name: &str, real: &Path) -> String` declares a public function returning the one line
/// the shadow adds on standard error after the real tool's version output,
/// newline included.
/// Why:
/// The exact text is part of the contract (`search-shadow <version>, shadowing <tool> at <path>`),
/// so tests and the README can quote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const versionLine = (name: string, real: string) => `search-shadow ${version}, shadowing ${name} at ${real}\n`;
/// ```
pub fn version_line(
    name: &str,
    real: &Path,
) -> String {
    return format!(
        "search-shadow {}, shadowing {name} at {}\n",
        env!("CARGO_PKG_VERSION"),
        absolute(real),
    );
}

/// What:
/// `fn behaviour_lines(name: &str) -> String` declares a private function returning the bullet lines that say
/// what the shadow adds for this tool.
/// Why:
/// The help section must be honest per tool:
/// a `tree` user is not told about `rg -r`.
/// The refusal groups mirror `refusal_for` in `policy.rs`,
/// and the cap line closes every section,
/// since the cap belongs to the shadow and not to one tool;
/// for `ncdu`,
/// which the cap never stops,
/// the line says that instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function behaviourLines(name: string): string { ... }
/// ```
fn behaviour_lines(name: &str) -> String {
    let escape: String = format!("unless {ALLOW_WIDE_VARIABLE}=1 is set for one deliberate walk");
    // What:     `refusals` is the part that differs per tool: one bullet line (or two) naming what this shadow refuses
    // of that tool's walks, or the one line saying it refuses nothing.
    // Why:      The match is the per-tool half of the section, and naming it keeps the cap line below out of every arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusals: string = refusalsFor(name);
    // ```
    let refusals: String = match name {
        "rg" => format!(
            "- refuses the short flag -r anywhere (in ripgrep it is --replace, not grep's recursive flag)\n\
             - refuses a pipe on standard input beside a named search path (ripgrep reads the path and never the pipe, so the piped lines would be dropped)\n\
             - refuses --hidden, --no-ignore*, -u or -. with no search path and no piped input from a git repository root, {escape}\n",
        ),
        "grep" => format!(
            "- refuses a recursive search with no path or a wide path (a git repository root, the home directory or /), {escape}\n",
        ),
        // GNU installs `egrep` and `fgrep` as short scripts whose last line hands the search to `grep`, so the help a
        // reader of this section asked for is that script's own output and the search runs through this shadow's
        // `grep`.
        "egrep" | "fgrep" => format!(
            "- refuses a recursive search with no path or a wide path (a git repository root, the home directory or /), {escape}\n\
             - runs the real {name} script, whose last line is `exec grep`: the search runs through this shadow's `grep`, and {name} still answers `--version` with one line\n",
        ),
        "find" | "bfs" => format!(
            "- refuses a start at a wide path (a git repository root, the home directory or /) without -maxdepth 3 or less, {escape}\n",
        ),
        _ => String::from("- never refuses a run; it only lowers the disk priority\n"),
    };
    // What:     `cap` is the bullet every section ends with:
    // for a tool the cap can stop, one cap of that many bytes on each of the two streams, the fact that only a stream
    // which is not a terminal is capped, that one line says which stream passed, and the status a stopped run ends
    // with;
    // for the one tool the cap never stops (`cap_never_applies_to`), the bullet says so and names what bounds its answer
    // instead and what the other tools are given;
    // the figures come from the shipped constants, so the text cannot drift from the code.
    // Why:      A person reading `rg --help` learns that a run nothing is watching is cut, at what size, on which
    // stream, and with which status, before they meet it in a script; a person reading `ncdu --help` must not be told
    // that, because that run is left whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cap = capNeverAppliesTo(name)
    //   ? `- is never capped, whatever its standard output is: ...`
    //   : `- caps its standard output and its standard error at ${MAX_OUTPUT_BYTES} bytes each when that stream is not a terminal: ...`;
    // ```
    let cap: String = if cap_never_applies_to(name) {
        format!(
            "- is never capped, whatever its standard output is: what it prints is one export, and an export cut at a byte count is not a valid one, so the number of entries it scans bounds an export instead of the {MAX_OUTPUT_BYTES} bytes every other tool's output is given\n"
        )
    } else {
        format!(
            "- caps its standard output and its standard error at {MAX_OUTPUT_BYTES} bytes each when that stream is not a terminal: past the cap the real tool is stopped, one line says which stream passed, and the run ends with status {CAPPED_EXIT_CODE}\n"
        )
    };
    // What:     This tail joins the two halves: what this shadow refuses of the tool, then the cap every tool shares.
    // Why:      The section is one list, and the cap applies to all of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return refusals + cap;
    // ```
    return format!("{refusals}{cap}");
}

/// What:
/// `pub fn help_section(name: &str, real: &Path) -> String` declares a public function returning the section
/// the shadow adds on standard error after the real tool's help output:
/// a blank separator line,
/// a header line in the same shape as the version line,
/// and the bullet lines.
/// Why:
/// A reader of `rg --help` learns that the tool is a shadow,
/// which version,
/// where the real tool is and what the shadow adds,
/// without leaving the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function helpSection(name: string, real: string): string { ... }
/// ```
pub fn help_section(
    name: &str,
    real: &Path,
) -> String {
    return format!(
        "\n{}The help above is the real {name}'s own. search-shadow starts it at best-effort disk priority 7 and:\n{}Run `search-shadow --help` for the shadow itself.\n",
        version_line(name, real),
        behaviour_lines(name),
    );
}

/// What:
/// `pub fn run_announced(...) -> i32` declares a public function that runs the real tool as a child with the
/// shadow's standard streams,
/// waits for it,
/// then appends the version line or the help section to standard error.
/// Why:
/// Replacing the process (as the normal path does) leaves no code to run afterward,
/// so these two rare requests pay for one extra process to get the last word.
/// The child's output reaches the same descriptors untouched,
/// so the standard output is byte for byte the real tool's and standard error carries the real tool's messages
/// followed by the added text.
/// The added text is written whatever the status,
/// since some tools exit non-zero on a plain help request (`ugrep --help` exits 2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runAnnounced(name, real, args, kind): number {
///   const result = spawnSync(real, args, { stdio: 'inherit' });
///   process.stderr.write(kind === 'version' ? versionLine(name, real) : helpSection(name, real));
///   return result.status ?? 128 + signal;
/// }
/// ```
pub fn run_announced(
    name: &str,
    real: &Path,
    arguments: &[OsString],
    announcement: Announcement,
) -> i32 {
    // What:     `Command::new(real).args(arguments).status()` starts the child (standard streams are inherited by
    // default for `.status()`), waits and returns a `Result` of how it ended. `match` picks the branch.
    // Why:      On a start failure the message and exit code are the same as for the normal path's failed launch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { status = spawnSync(real, args, { stdio: 'inherit' }); } catch (error) { console.error(...); return 126; }
    // ```
    // The program is checked while open and started through that file, under the name the caller used,
    // and the child carries the arrival marker with this tool's name (`shadow_identity.rs`).
    let vetted: Vetted = match vet(real, std::ffi::OsStr::new(name)) {
        Ok(checked) => checked,
        // What:     `Err(refusal)` is the start check's refusal, printed as the parts this crate prints for it.
        // Why:      The announcement needs a child, so this instance is still here to say what it found.
        Err(refusal) => {
            // What:     `RefusedStart { ... }` puts the tool a person typed, the program the lookup chose and the
            // reason together, and `.parts()` is what both start paths print.
            // Why:      The spawn path and the exec path must read the same for the same fault.
            let refused: RefusedStart = RefusedStart {
                tool: name.to_string(),
                program: real.to_path_buf(),
                fault: StartFault::from(refusal),
            };
            // What:     `refused.say()` writes every part of the refused start to standard error, each on its own line.
            // Why:      A start that did not happen speaks in the same parts wherever it is met.
            refused.say();
            return EXEC_FAILED_EXIT_CODE;
        }
    };
    let mut command: Command = vetted.command();
    command.args(arguments);
    mark_start(&mut command, StartMode::Spawn, name, crate::own_identity());
    let status: ExitStatus = match command.status() {
        Ok(status) => status,
        Err(error) => {
            // What:     `StartFault::System { error }` is the system's own answer to the child start.
            // Why:      The same fault as a failed `execve` reads the same way here.
            let refused: RefusedStart = RefusedStart {
                tool: name.to_string(),
                program: real.to_path_buf(),
                fault: StartFault::System {
                    error,
                },
            };
            // What:     `refused.say()` writes every part of the refused start to standard error, each on its own line.
            // Why:      The exec path prints those same parts for the same fault.
            refused.say();
            return EXEC_FAILED_EXIT_CODE;
        }
    };

    let added: String = match announcement {
        Announcement::Version => version_line(name, real),
        Announcement::Help => help_section(name, real),
    };

    // What:     `let _ = ...` deliberately drops the `Result` of each write.
    // Why:      A reader that closed the pipe early (`rg --help | head`) must not turn a finished run into a failure or a
    // panic; the exit code stays the real tool's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { process.stderr.write(added); } catch {}
    // ```
    let mut standard_error = io::stderr().lock();
    let _ = standard_error.write_all(added.as_bytes());
    let _ = standard_error.flush();
    return shell_exit_code(status);
}
