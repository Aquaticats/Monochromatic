//! What:
//! What a manager answers when it is asked what it holds for one recorded install,
//! and how each manager's listing is read into that answer.
//! Why:
//! The record says what this tool installed,
//! and only the manager can say what is there now;
//! an answer this tool could not read proves nothing,
//! so it is reported as a question that could not be asked and nothing is removed on the strength of it.
//! The reading of a listing therefore stands beside the question,
//! and the removal's read-back asks the same question the install did.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ManagerAnswer = { kind: 'absent' } | { kind: 'listed'; version: string } | { kind: 'cannot-ask'; why: string };
//! export function askTheManager(ctx: Context, entry: Entry): ManagerAnswer;
//! ```

/// The sorted map a listing is read into.
use std::collections::BTreeMap;

/// Imports `Context` from `super::super::context`,
/// and what a run learned when it asked rustup for the host tuple.
use super::super::context::{
    Context,
    TheRustupHostTuple,
};
/// Imports `ToolchainError` from `super::super::error`,
/// which carries the failure of a question this command ended at its deadline.
use super::super::error::ToolchainError;
/// Imports what an answer is read from.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports `find_bin_under` from `super::super::layout`.
use super::super::layout::find_bin_under;
/// Imports the channel a listed rustup toolchain's name stands for,
/// the channel text rustup settles a version on,
/// and the directory name rustup resolves a channel to on this host.
use super::what_a_rustup_name_names::{
    the_channel_a_listed_toolchain_names,
    the_channel_rustup_settles_on,
    the_directory_a_channel_resolves_to,
    the_host_tuple_rustup_prints,
};
/// Imports uv's own name rule.
use super::the_uv_name::the_uv_name;
/// Imports what this file reads a listing with.
use super::super::parse_output::{
    global_pnpm_versions,
    parse_bin_list,
    parse_uv_tool_list,
};
/// Imports the entry and the managers.
use super::the_record::{
    Entry,
    Manager,
};

/// What a manager answered when it was asked what it holds for one recorded install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagerAnswer = { kind: 'absent' } | { kind: 'listed'; version: string } | { kind: 'cannot-ask'; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManagerAnswer {
    /// The manager lists nothing under that name.
    Absent,
    /// The manager lists it at this version (for rustup,
    /// at this channel).
    Listed {
        /// The version text the manager printed.
        version: String,
    },
    /// The manager could not be asked,
    /// so nothing is known and nothing is removed.
    CannotAsk {
        /// The program's own words,
        /// or the sentence naming what is missing.
        why: String,
    },
}

/// What:
/// The program this manager is run as,
/// from the toolchain when a row still declares it,
/// else from its own folder,
/// else by the name `PATH` resolves.
/// Why:
/// The row that installed a package may itself have left the lock,
/// and the manager is still on the machine:
/// the removal question is the manager's to answer wherever it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theManagerProgram(ctx: Context, manager: Manager): string  // throws when the question ended
/// ```
pub fn the_manager_program_of(
    ctx: &Context,
    manager: Manager,
) -> Result<String, ToolchainError> {
    let name: &str = manager.program();
    // What:
    // the manager's program under its row's directories,
    // with a `rustup` question this command ended at its deadline reported as a failure.
    // Why:
    // The caller asks this to run the manager's own listing,
    // and a question nobody answered must not be answered by a bare name that `PATH` might resolve to something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = findBinOf(ctx, name, name, []);  // throws the deadline failure
    // if (found !== undefined) return found;
    // ```
    if let Some(found) = ctx.find_bin_of(name, name, &[])? {
        return Ok(found.to_string_lossy().to_string());
    }
    // What: the `bin` CLI's own folder,
    //  which is where its route installs it when no row declares the `bin` tool itself.
    // Why: a plan need not declare `bin`,
    //  so the folder is searched before the name is left to `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (manager === 'bin' && findBinUnder(ctx.scope.toolchain_bin_dir, name)) return found;
    // ```
    if manager == Manager::Bin
        && let Some(found) = find_bin_under(&ctx.scope.toolchain_bin_dir, name)
    {
        return Ok(found.to_string_lossy().to_string());
    }
    // What:
    // the bare name, wrapped as the success of a lookup that found no program under a row.
    // Why:
    // `PATH` resolution is the last answer this can give,
    // and the manager's own listing is what decides whether it could be run at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return name;
    // ```
    return Ok(name.to_string());
}

/// What:
/// What the manager lists for one recorded install.
/// Why:
/// The record says what this tool installed,
/// and only the manager can say what is there now;
/// an answer this tool cannot get proves nothing,
/// so it is reported as a question that could not be asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function askTheManager(ctx: Context, entry: Entry): ManagerAnswer
/// ```
pub fn ask_the_manager(
    ctx: &Context,
    entry: &Entry,
) -> ManagerAnswer {
    // What:
    // the manager's program, or the answer that it could not be asked at all.
    // Why:
    // The question below is the manager's listing, and without a program there is no listing to read;
    // `CannotAsk` is the answer the removal already treats as "nothing is known and nothing is removed".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let program: string; try { program = theManagerProgram(ctx, entry.manager); } catch (error) { return { kind: 'cannot-ask', why: error.message }; }
    // ```
    let program: String = match the_manager_program_of(ctx, entry.manager) {
        Ok(program) => program,
        Err(error) => {
            return ManagerAnswer::CannotAsk {
                why: error.message,
            };
        }
    };
    let outcome: RunOutcome = match entry.manager {
        Manager::Pnpm => ctx.run(&ctx.pnpm_request(
            &program,
            &["list", "--global", "--depth=0", "--json"],
        )),
        Manager::Uv => ctx.run(&ctx.request(&program, &["tool", "list"])),
        // What: the whole list of installed toolchains, not a question about one of them.
        // Why: `rustup which --toolchain <channel> rustc` exits 1 both for a channel that is not installed and for a
        //  settings file it cannot read, so its failure cannot tell "absent" from "could not be asked";
        //  the listing exits 0 whenever rustup can answer at all (`src/cli/rustup_mode.rs` `list_toolchains`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'rustup': return ctx.run(ctx.rustupQuery(['toolchain', 'list']));
        // ```
        Manager::Rustup => ctx.run(&ctx.rustup_query(&["toolchain", "list"])),
        Manager::Bin => {
            let mut request: RunRequest = ctx.request(&program, &["list"]);
            let mut env: BTreeMap<String, String> = ctx.path_env();
            env.insert(
                "BIN_CONFIG".to_string(),
                ctx.scope.bin_config_file.to_string_lossy().to_string(),
            );
            request.env = Some(env);
            ctx.run(&request)
        }
    };
    return the_answer_from(ctx, entry, &outcome);
}

/// What:
/// The sentence a listing that failed earns,
/// naming the program and its own words.
/// Why:
/// The message is the one a person acts on,
/// and the manager's own error says what to fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFailedQuestion(manager: Manager, outcome: RunOutcome): string
/// ```
fn the_failed_question(
    manager: Manager,
    outcome: &RunOutcome,
) -> String {
    if outcome.stderr.trim().is_empty() {
        return format!("{} exited with status {}", manager.program(), outcome.code);
    }
    return format!(
        "{} exited with status {}: {}",
        manager.program(),
        outcome.code,
        outcome.stderr.trim()
    );
}

/// What:
/// The warning a listing printed on standard error,
/// or `None` when it printed none.
/// Why:
/// uv and the `bin` CLI put diagnostics on standard error and their ordinary answers on standard output,
/// and a program that exits 0 while saying it skipped something has not answered about everything it holds;
/// a line that is not a warning is no such sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWarningIn(stderr: string): string | undefined {
///   const line = stderr.split('\n').find((row) => row.trim().toLowerCase().startsWith('warning:'));
///   return line?.trim();
/// }
/// ```
fn the_warning_in(stderr: &str) -> Option<String> {
    for row in stderr.split('\n') {
        let trimmed: &str = row.trim();
        if trimmed.to_lowercase().starts_with("warning:") {
            return Some(trimmed.to_string());
        }
    }
    return None;
}

/// What:
/// The host tuple rustup resolves a channel with,
/// as `rustup show` printed it,
/// or nothing when rustup could not be asked or printed none.
/// Why:
/// Which installed directory a channel names is rustup's answer alone:
/// `rustup toolchain uninstall <channel>` resolves the name with `cfg.default_host_tuple()`
/// (`src/cli/rustup_mode.rs`,
/// `toolchain_remove`),
/// and `rustup show` prints that same tuple as its first line
/// (the same file,
/// `show`).
/// So this is the one answer that tells the host's toolchain of a channel from the same channel installed for
/// another target,
/// which `uninstall` never takes away.
/// A `rustup show` this release cannot read leaves the channel text as the only answer here,
/// and the plan never asks this question for an entry that answer would have decided about:
/// it keeps every such entry instead,
/// because by channel text alone a toolchain another lock spells another way reads
/// as absent (F2 of the second-pass read of `0.2.7-alpha.29`).
/// `RUSTUP_AUTO_INSTALL=0` is what the request carries,
/// because `rustup show` looks for the active toolchain and rustup installs a missing default toolchain it is asked
/// for (`src/cli/common.rs`,
/// `list_toolchains`,
/// which the record of the alpha.26 read measured).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHostTuple(ctx: Context): string | undefined {
///   const outcome = ctx.run(ctx.rustupQuery(['show']));
///   if (!outcome.succeeded()) return undefined;
///   return theHostTupleRustupPrints(outcome.stdout);
/// }
/// ```
pub(super) fn the_host_tuple(ctx: &Context) -> TheRustupHostTuple {
    // What: the question, asked only when no earlier caller in this run has asked it.
    // Why: one `rustup show` answers every entry and every read-back of the run, and a caller that meets an answer
    //  already in hand starts nothing (the second-pass read of `0.2.7-alpha.28`, L5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ctx.host.rustupHostOrAsk(() => {
    //   const outcome = ctx.run(ctx.rustupQuery(['show']));
    //   if (!outcome.succeeded()) return { kind: 'unreadable', why: failedQuestion('rustup', outcome) };
    //   const tuple = theHostTupleRustupPrints(outcome.stdout);
    //   return tuple ? { kind: 'answered', tuple } : { kind: 'unreadable', why: '...' };
    // });
    // ```
    return ctx.host.the_rustup_host_tuple(|| {
        let outcome: RunOutcome = ctx.run(&ctx.rustup_query(&["show"]));
        if !outcome.succeeded() {
            return TheRustupHostTuple::Unreadable {
                why: the_failed_question(Manager::Rustup, &outcome),
            };
        }
        let Some(tuple) = the_host_tuple_rustup_prints(&outcome.stdout) else {
            return TheRustupHostTuple::Unreadable {
                why: "`rustup show` printed no line beginning `Default host: `, so the tuple it resolves a \
                      channel with cannot be read"
                    .to_string(),
            };
        };
        return TheRustupHostTuple::Answered {
            tuple,
        };
    });
}

/// What:
/// The answer `rustup toolchain list` gave:
/// whether the toolchain the entry's channel resolves to on this host is one of the toolchains it holds.
/// Why:
/// The listing names each toolchain by the name rustup installed it as,
/// which carries the host triple the channel does not (`nightly-2026-10-30-x86_64-unknown-linux-gnu`),
/// and `rustup toolchain uninstall <channel>` resolves that channel against the host and removes the one directory
/// that names (`src/cli/rustup_mode.rs`,
/// `toolchain_remove`),
/// so the entry's install is the directory `rustup show`'s default host tuple completes the channel to.
/// A listing row of the same channel for another target is another toolchain:
/// read as listed,
/// the removal ran,
/// took nothing,
/// and every later `install` ended non-zero on a read-back that still
/// found the sibling (the second-pass read of `0.2.7-alpha.27`,
/// M1).
/// A row that merely begins with the channel is another toolchain (a dated nightly beside the bare `nightly`,
/// `1.80.0-beta.1` beside `1.80.0`),
/// and a listing that fails is a question that could not be asked rather than an absent toolchain.
/// An entry whose name is a custom toolchain's has no directory rustup resolves,
/// so it is compared by its own text,
/// which is the name rustup keeps a linked toolchain under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRustupAnswer(ctx: Context, entry: Entry, outcome: RunOutcome): ManagerAnswer {
///   if (!outcome.succeeded()) return { kind: 'cannot-ask', why: failedQuestion(Manager.Rustup, outcome) };
///   const names = rows(outcome.stdout);
///   const resolved = theHostTuple(ctx) ? theDirectoryAChannelResolvesTo(entry.package, host) : undefined;
///   const listed = resolved ? names.includes(resolved) : names.some((name) => theChannelAListedToolchainNames(name) === entry.package);
///   return listed ? { kind: 'listed', version: entry.package } : { kind: 'absent' };
/// }
/// ```
fn the_rustup_answer(
    ctx: &Context,
    entry: &Entry,
    outcome: &RunOutcome,
) -> ManagerAnswer {
    if !outcome.succeeded() {
        return ManagerAnswer::CannotAsk {
            why: the_failed_question(Manager::Rustup, outcome),
        };
    }
    let mut names: Vec<&str> = Vec::new();
    for row in outcome.stdout.split('\n') {
        if let Some(name) = row.split_whitespace().next() {
            names.push(name);
        }
    }
    // What: the directory this entry's channel names on this host, when rustup says which tuple it calls the host.
    // Why: that directory is the only toolchain `rustup toolchain uninstall <channel>` can take away, so it is the
    //  one whose presence answers this question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = (() => { const host = theHostTuple(ctx); return host ? theDirectoryAChannelResolvesTo(entry.package, host) : undefined; })();
    // ```
    // What: what rustup answered about the host tuple this run compares the channel with.
    // Why: the answer decides whether a listing row is this row's toolchain, and the plan never asks this question for
    //  an entry whose toolchain that answer would have decided about and could not: it keeps those before they reach
    //  this read (F2 of the second-pass read of `0.2.7-alpha.29`), so an answer that could not be read only means the
    //  channel has no directory here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = theHostTuple(ctx);
    // ```
    if let TheRustupHostTuple::Answered {
        tuple: host,
    } = the_host_tuple(ctx)
        && let Some(wanted) = the_directory_a_channel_resolves_to(&entry.package, &host)
    {
        if names.contains(&wanted.as_str()) {
            return ManagerAnswer::Listed {
                version: entry.package.clone(),
            };
        }
        return ManagerAnswer::Absent;
    }
    // What: the comparison this release had before it could ask rustup for the host tuple.
    // Why: a `rustup show` whose first line this release cannot read leaves the channel text as the only answer;
    //  refusing here would make a night of successful installs fail on a question the listing already answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of names) if (theChannelAListedToolchainNames(name) === entry.package) return { kind: 'listed', version: entry.package };
    // return { kind: 'absent' };
    // ```
    // What: the channel text the entry's own name stands for, with rustup's rewrite of `1.0` to `1.8` applied.
    // Why: a listing row of `1.8.0` was printed from the channel rustup settled `1.8` on, so the two texts are one
    //  channel only after the same rewrite (the second-pass read of `0.2.7-alpha.28`, L4).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = theChannelRustupSettlesOn(entry.package);
    // ```
    let wanted: String = the_channel_rustup_settles_on(&entry.package);
    for name in names {
        if the_channel_a_listed_toolchain_names(name).as_deref() == Some(wanted.as_str()) {
            return ManagerAnswer::Listed {
                version: entry.package.clone(),
            };
        }
    }
    return ManagerAnswer::Absent;
}

/// What:
/// The answer one listing gave,
/// read the way the route's own observer reads it.
/// Why:
/// The removal is verified with the same reading the install was verified with,
/// so a listing this tool cannot read never counts as "gone".
/// A manager that exits 0 and prints something this tool cannot read is a question that could not be asked,
/// not an empty listing:
/// reporting a record as forgotten on the strength of a banner would erase the only memory of an install
/// that is still there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAnswerFrom(entry: Entry, outcome: RunOutcome): ManagerAnswer
/// ```
fn the_answer_from(
    ctx: &Context,
    entry: &Entry,
    outcome: &RunOutcome,
) -> ManagerAnswer {
    if entry.manager == Manager::Rustup {
        return the_rustup_answer(ctx, entry, outcome);
    }
    if !outcome.succeeded() {
        return ManagerAnswer::CannotAsk {
            why: the_failed_question(entry.manager, outcome),
        };
    }
    let listed: BTreeMap<String, String> = match entry.manager {
        Manager::Pnpm => match serde_json::from_str(&outcome.stdout) {
            Ok(parsed) => global_pnpm_versions(&parsed),
            Err(_) => {
                return ManagerAnswer::CannotAsk {
                    why: format!(
                        "{} printed a listing this release cannot read as JSON, so whether it holds the {} \
                         cannot be told",
                        entry.manager.program(),
                        entry.package
                    ),
                };
            }
        },
        Manager::Uv => parse_uv_tool_list(&outcome.stdout),
        Manager::Bin => parse_bin_list(&outcome.stdout),
        Manager::Rustup => BTreeMap::new(),
    };
    if entry.manager == Manager::Uv && !listed.contains_key(&the_uv_name(&entry.package)) {
        // What: a uv listing that exits 0, warns on stderr and prints no row for the tool.
        // Why: `uv tool list` skips a tool whose environment or receipt is broken and says so on stderr
        //  (`crates/uv-tool-commands/src/list.rs`), so a missing row after a warning is not proof the tool is gone.
        //  Only a warning counts: a listing that prints something else there is no sign of a missing row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const warning = theWarningIn(outcome.stderr);
        // if (warning) return { kind: 'cannot-ask', why: warning };
        // ```
        if let Some(warning) = the_warning_in(&outcome.stderr) {
            return ManagerAnswer::CannotAsk {
                why: warning,
            };
        }
    }
    if entry.manager == Manager::Bin {
        // What: the first of the row's programs the listing still holds, and the version it holds it at.
        // Why: the `bin` CLI installs one program per row's declaration and removes them one by one,
        //  so an entry is gone only when none of its programs is listed any more;
        //  asking about the first one alone would forget a row whose second program is still installed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const program of entry.programs) if (listed.has(program)) return { kind: 'listed', version: listed.get(program) };
        // return { kind: 'absent' };
        // ```
        for program in &entry.programs {
            if let Some(version) = listed.get(program) {
                return ManagerAnswer::Listed {
                    version: version.clone(),
                };
            }
        }
        if let Some(warning) = the_warning_in(&outcome.stderr) {
            return ManagerAnswer::CannotAsk {
                why: warning,
            };
        }
        return ManagerAnswer::Absent;
    }
    let key: String = match entry.manager {
        // A uv tool is keyed by the name uv knows it by: every run of `-`, `_` and `.` is one hyphen.
        Manager::Uv => the_uv_name(&entry.package),
        Manager::Pnpm => entry.package.clone(),
        Manager::Bin | Manager::Rustup => String::new(),
    };
    return match listed.get(&key) {
        Some(version) => ManagerAnswer::Listed {
            version: version.clone(),
        },
        None => ManagerAnswer::Absent,
    };
}
