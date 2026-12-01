//! What:
//! Finds the real `pnpm` on PATH while skipping the shadow itself,
//! and keeps every entry it passed over together with the reason it passed it over.
//! Why:
//! The shadow is first on PATH under the name `pnpm`,
//! so a plain PATH search would find the shadow again and run
//! itself forever.
//! Every candidate that resolves to this executable is skipped,
//! not only the first,
//! because a
//! repository directory and a global directory can both hold a link to it.
//! A search that finds nothing is the state a person cannot read off the machine:
//! a dangling link,
//! a folder and a file with no execute bit all leave the same "nothing found",
//! so the lookup now hands each of them back with its reason (issue 6754).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // real-binary.ts
//! export function findInPath(name: string, pathVariable: Buffer, skip: string): Lookup { ... }
//! ```

/// Imports the process-environment module,
/// whose `split_paths` reads a list of folders from operating-system text.
/// Why:
/// A `PATH` value is a list of folders separated by this platform's own separator,
/// and the standard library's reading of that list is the rule the shadow follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: this is Rust's own reading of the platform's path list.
/// ```
use std::env;

/// What:
/// `use std::ffi::OsStr;` imports the borrowed operating-system text type (siblings:
/// `&str`,
/// which must be valid UTF-8,
/// and `&[u8]`,
/// which carries no path meaning),
/// and `impl AsRef<OsStr>` in the signature below accepts any type that can lend itself in that form.
/// Why:
/// A `PATH` value may hold bytes that are not valid UTF-8,
/// and a `&str` cannot carry them (issue 6751).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: every Node string is text.
/// ```
use std::ffi::OsStr;

/// Imports the file-system module,
/// which resolves a candidate's symbolic links.
use std::fs;

/// Imports the borrowed and owned path types (the owned sibling is `PathBuf`).
use std::path::{
    Path,
    PathBuf,
};

/// Imports what the file system says about one candidate and the reason each passed-over entry carries.
use crate::lookup_skip::{
    Judgement,
    PassedOver,
    SkipReason,
    judge,
};
/// Imports the check that tells a shadow,
/// of any version,
/// from a real tool.
use crate::shadow_identity::shadow_behind;

/// What:
/// `pub struct Lookup` is the whole answer of one search:
/// the program it found,
/// or nothing,
/// and every entry it passed over on the way with the reason for each.
/// Why:
/// The missing program and the reasons it is missing are one answer to one question,
/// and a caller that printed "nothing found" alone left the person with no entry to remove or repair
/// (issue 6754).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Lookup = { found: string | undefined; passedOver: PassedOver[] };
/// ```
pub struct Lookup {
    /// What:
    /// `found: Option<PathBuf>` is the real program,
    /// `Some(path)` when the search found one and `None` when it did not
    /// (the borrowed sibling of `Option` is a `T | undefined` in TS,
    /// and `PathBuf`'s borrowed sibling is `&Path`).
    /// Why:
    /// A search that found a program prints nothing of what it passed over,
    /// so the caller needs the found program on its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// found: string | undefined;
    /// ```
    pub found: Option<PathBuf>,
    /// What:
    /// `passed_over: Vec<PassedOver>` is every entry the search passed over,
    /// in `PATH` order,
    /// and its borrowed view is `&[PassedOver]`.
    /// Why:
    /// The line names each of them,
    /// and the order is the order of the `PATH` the person wrote,
    /// so a reader can follow it against their own list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// passedOver: PassedOver[];
    /// ```
    pub passed_over: Vec<PassedOver>,
}

/// What:
/// `pub fn find_in_path(name: &str, path_variable: impl AsRef<OsStr>, skip: &[PathBuf]) -> Lookup` takes three
/// borrowed inputs and answers a [`Lookup`]:
/// the program it found,
/// and the entries it passed over with the reason for each.
/// `&[PathBuf]` is a borrowed view of a list of owned paths (siblings:
/// `Vec<PathBuf>`,
/// the owned list).
/// `impl AsRef<OsStr>` is a trait bound,
/// a promise the caller's type meets:
/// the list may arrive as `&OsStr`,
/// `&OsString`,
/// `&str` or `&String`,
/// and every one of them can lend itself as operating-system text.
/// Why:
/// `own` is the shadow's own resolved executable,
/// which the loop must never return and must never name either:
/// it stands on `PATH` by design,
/// so a line that told the person to remove it would tell them to remove the shadow.
/// `skip` holds the resolved paths an earlier start in the same chain already picked (`guard.rs`),
/// which the loop must never return and must name,
/// because a program that leads back to the shadow under another name is an entry the person can remove.
/// `PathBuf` (owned) and not `&Path` (borrowed) because the result outlives the borrowed inputs.
/// The list is not `&str` because a value the environment holds may carry bytes that are not valid UTF-8,
/// and `&str` cannot carry them (issue 6751);
/// a bound and not `&OsStr` alone so a caller holding text (`&str`) or owned bytes (`&OsString`) calls it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findInPath(name: string, pathVariable: Buffer, own: string, skip: string[]): Lookup
/// ```
pub fn find_in_path(
    name: &str,
    path_variable: impl AsRef<OsStr>,
    own: &Path,
    skip: &[PathBuf],
) -> Lookup {
    // What:     `Vec::new()` starts an empty growable list of the entries this search passes over.
    // Why:      Each reason below adds the entry it passed over, and the caller prints them all when nothing was found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passedOver: PassedOver[] = [];
    // ```
    let mut passed_over: Vec<PassedOver> = Vec::new();
    // What:     `path_variable.as_ref()` takes the loan the bound promises and answers it as `&OsStr`;
    // `env::split_paths(...)` splits it at this platform's own separator (`:` on Linux)
    // and answers one entry at a time as an owned `PathBuf`, with each entry's bytes handed over untouched,
    // so a value that is not valid UTF-8 splits into the same entries a shell would read.
    // Why:      The list's separator is the platform's rule, and its reading is the standard library's rather than a
    // second rule of ours (issue 6751).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of splitPaths(pathVariable)) {
    // ```
    for directory in env::split_paths(path_variable.as_ref()) {
        // What:     `directory.as_os_str().is_empty()` asks whether this entry holds no bytes at all; `.as_os_str()`
        // lends the entry in the borrowed form, and `.is_empty()` answers the question in one word.
        // Why:      An empty PATH entry means the current directory in a shell; the shadow ignores it on purpose,
        // because the folder a command is run from would then choose the program that runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (directory.length === 0) { passedOver.push({ path: '', reason: { kind: 'empty-entry' } }); continue; }
        // ```
        if directory.as_os_str().is_empty() {
            // What:     `passed_over.push(PassedOver { path: directory.clone(), reason: SkipReason::EmptyEntry })`
            // appends one entry to the list: the empty path itself, and the reason it was passed over.
            // Why:      The person wrote that entry, and only the line can tell them it is never searched.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // passedOver.push({ path: '', reason: { kind: 'empty-entry' } });
            // ```
            passed_over.push(PassedOver {
                path: directory.clone(),
                reason: SkipReason::EmptyEntry,
            });
            continue;
        }
        // What:     `directory.join(name)` appends the file name to the entry, giving an owned `PathBuf`.
        // Why:      This is the full path of the candidate program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate: string = path.join(directory, name);
        // ```
        let candidate: PathBuf = directory.join(name);
        // What:     `judge(&candidate)` asks the file system what stands at that path and answers one of three things:
        // a program could stand there, nothing stands there at all, or the path is passed over for a reason it carries
        // (`lookup_skip.rs`).
        // Why:      A folder, a link that leads nowhere, a file without an execute bit and a path the system will not
        // describe are four different things to a person, and the line has to say which one it found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const judgement = judge(candidate);
        // ```
        let judgement: Judgement = judge(&candidate);
        // What:     `match judgement { ... }` takes the judgement apart by its case; the arm for a path with nothing
        // at it records nothing and goes on, and the arm for a passed-over path records it and goes on.
        // Why:      A `PATH` folder that holds no program of the tool's name is the ordinary case and must stay quiet;
        // a path that holds something which is no program must be named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (judgement.kind === 'nothing-there') continue;
        // if (judgement.kind === 'passed-over') { passedOver.push({ path: candidate, reason: judgement.reason }); continue; }
        // ```
        match judgement {
            // What:     `Judgement::Runnable` is the case that leaves the checks below to be made.
            // Why:      Only a file's bytes can say whether it is a shadow, and that is the next question.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // go on to the shadow checks
            // ```
            Judgement::Runnable => {}
            // What:     `Judgement::NothingStandsThere` is the case of a `PATH` folder with no `pnpm` in it.
            // Why:      Nothing is recorded: the entry names no `pnpm`, so there is nothing for the line to name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            Judgement::NothingStandsThere => continue,
            // What:     `Judgement::PassedOver { reason }` is the case that carries the reason; the arm records the
            // candidate with it and goes on to the next `PATH` entry.
            // Why:      This is the entry the person has to remove or repair.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // passedOver.push({ path: candidate, reason }); continue;
            // ```
            Judgement::PassedOver {
                reason,
            } => {
                passed_over.push(PassedOver {
                    path: candidate,
                    reason,
                });
                continue;
            }
        }

        // What:     `fs::canonicalize(&candidate)` resolves every symlink to the final path, so every link to the
        // shadow resolves to the one executable and is recognized under whatever name it was found. The `&&` joins two
        // conditions inside one `if let`.
        // Why:      A link to this shadow stands on `PATH` as a `pnpm` like any other candidate, and running it would
        // start the shadow again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resolved = realpathSync(candidate);
        // if (resolved === own) continue;
        // ```
        if let Ok(resolved) = fs::canonicalize(&candidate)
            && resolved == own
        {
            // What:     `continue` leaves this candidate out of the answer entirely: no record, no line.
            // Why:      This is the shadow's own link on `PATH`, which is how the shadow got here and what the person
            // must keep, so the line says nothing about it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:     `skip.contains(&resolved)` asks whether an earlier start in this chain already picked this very
        // path; `&&` joins it to the resolution inside one `if let`.
        // Why:      A program that leads back to the shadow under another name cannot be told from a real tool by its
        // bytes, and an earlier start has already learned it, so this start passes it over and names it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (skip.includes(resolved)) { passedOver.push({ path: candidate, reason: { kind: 'passed-over-by-an-earlier-start' } }); continue; }
        // ```
        if let Ok(resolved) = fs::canonicalize(&candidate)
            && skip.contains(&resolved)
        {
            passed_over.push(PassedOver {
                path: candidate,
                reason: SkipReason::PassedOverByAnEarlierStart,
            });
            continue;
        }

        // What:     `shadow_behind(&candidate)` answers `Some(identity)` when the file carries the shadow identity
        // text, or when a launcher record beside it leads to a file that does, and `None` when it is no shadow.
        // Why:      A candidate that is a shadow of any version, or a launcher that leads to one, is passed over
        // without being started: what a file is does not depend on its path (`shadow_identity.rs`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shadow = shadowBehind(candidate);
        // if (shadow !== undefined) { passedOver.push({ path: candidate, reason: { kind: 'shadow', identity: shadow } }); continue; }
        // ```
        let shadow: Option<String> = shadow_behind(&candidate);
        if let Some(identity) = shadow {
            passed_over.push(PassedOver {
                path: candidate,
                reason: SkipReason::Shadow {
                    identity,
                },
            });
            continue;
        }

        // What:     `Lookup { found: Some(candidate), passed_over }` is the tail expression of this arm: the found path
        // in the present case of `Option`, and the list of what was passed over before it.
        // Why:      The first real pnpm in PATH order wins, and a search that found one prints nothing of the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { found: candidate, passedOver };
        // ```
        return Lookup {
            found: Some(candidate),
            passed_over,
        };
    }
    // What:     `Lookup { found: None, passed_over }` is the answer of a loop that found no program: the absent case
    // of `Option`, and every entry it passed over.
    // Why:      The caller prints the reason line for each of those entries and exits 127.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { found: undefined, passedOver };
    // ```
    return Lookup {
        found: None,
        passed_over,
    };
}
