//! What:
//! The programs a manager put on the machine for a name no row of the lock declares,
//! which this tool has no record of installing.
//! Why:
//! The record of manager installs began with this release,
//! so a package an earlier release installed for a row that has since left is not in it,
//! and nothing may remove it:
//! the tool cannot tell it from one a person installed by hand.
//! What it can do is name it,
//! where the person already looks:
//! the exposure folder's link for that name is the one link to the program,
//! and the sentence that removes the link says where the program is and how to take it away.
//! A route whose manager's own listing maps a program to the thing that installed it
//! (`uv tool list`,
//! a rustup toolchain's directory,
//! the `bin` CLI's folder) gets the exact command;
//! pnpm's listing maps packages to versions and never to the programs they place,
//! so that sentence names the listing that does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function leftoversNothingRecords(ctx: Context): string[];
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports the managers' own directories from `super::super::layout`.
use super::super::layout::{
    pnpm_home_dir,
    uv_tool_bin_dir,
};
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports the record and the file it lives in,
/// so a program an entry already covers is not called one nothing records.
use super::the_record::{
    HeldRecord,
    held_records,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The rustup home:
/// `$RUSTUP_HOME`,
/// default `~/.rustup`.
/// Why:
/// A rustup toolchain lives in that directory,
/// and its path is what tells a program that a toolchain put there from one the toolchain root holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustupHome(ctx: Context): string
/// ```
fn rustup_home(ctx: &Context) -> PathBuf {
    return match ctx.env.get("RUSTUP_HOME") {
        Some(directory) => PathBuf::from(directory),
        None => ctx.scope.home.join(".rustup"),
    };
}

/// What:
/// Whether a row of the lock declares this name.
/// Why:
/// A declared name belongs to a row,
/// and the install behind it is the row's:
/// the record's retirement is what decides about that one,
/// never this scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRowDeclares(tools: LockedTool[], name: string): boolean
/// ```
fn a_row_declares(
    tools: &[LockedTool],
    name: &str,
) -> bool {
    for tool in tools {
        for bin in &tool.declaration.bins {
            if bin == name {
                return true;
            }
        }
    }
    return false;
}

/// What:
/// The sentence for one program no record names,
/// or `None` when the program is not in a manager's own directory.
/// Why:
/// Only a program a manager placed outside the toolchain root is the case this scan is about;
/// an archive the tool unpacked itself is a directory the tool's own install made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSentenceOf(ctx: Context, name: string, target: string): string | undefined
/// ```
fn the_sentence_of(
    ctx: &Context,
    name: &str,
    target: &Path,
) -> Option<String> {
    let nothing_recorded: &str = "this tool keeps no record of installing it, so it is not removed";
    // What: the uv tool that owns this program, from `uv tool list`'s rows.
    // Why: that listing names each tool's programs,
    //  so the removal command can name the tool exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = uvOwners(ctx).find((tool) => tool.bins.includes(name));
    // ```
    if target.starts_with(uv_tool_bin_dir(ctx.env, &ctx.scope.home)) {
        let owner: Option<String> = the_uv_owner_of(ctx, name);
        let command: String = match &owner {
            Some(tool) => format!("`uv tool uninstall {tool}` removes it"),
            None => "`uv tool list` names the tool that owns it, and `uv tool uninstall <tool>` removes that tool"
                .to_string(),
        };
        let whose: String = match &owner {
            Some(tool) => format!("it belongs to the uv tool {tool}"),
            None => {
                "it is in the folder uv links a tool's programs into, and no tool of its own lists it".to_string()
            }
        };
        return Some(format!(
            "left the program {name} at {} that the exposure link pointed at ({whose}): {nothing_recorded}; {command}",
            shown_in_a_sentence(target)
        ));
    }
    if target.starts_with(pnpm_home_dir(ctx.env, &ctx.scope.home)) {
        return Some(format!(
            "left the program {name} at {} that the exposure link pointed at (it is in pnpm's global folder): \
             {nothing_recorded}; `pnpm list --global` names the package that owns it and \
             `pnpm remove --global <package>` removes that package",
            shown_in_a_sentence(target)
        ));
    }
    // What: the toolchain directory below rustup's `toolchains` folder, which is also the name `rustup toolchain uninstall` takes.
    // Why: rustup names a toolchain's directory after the toolchain itself,
    //  so no guess is needed to spell the removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relative = path.relative(rustupHome + '/toolchains', target);
    // const toolchain = relative.split('/')[0];
    // ```
    let toolchains: PathBuf = rustup_home(ctx).join("toolchains");
    if let Ok(relative) = target.strip_prefix(&toolchains) {
        let toolchain: Option<String> = relative
            .components()
            .next()
            .map(|component| return component.as_os_str().to_string_lossy().to_string());
        if let Some(name_of_it) = toolchain {
            return Some(format!(
                "left the program {name} at {} that the exposure link pointed at (it belongs to the rustup toolchain {name_of_it}): \
                 {nothing_recorded}; `rustup toolchain uninstall {name_of_it}` removes that toolchain",
                shown_in_a_sentence(target)
            ));
        }
    }
    if target.starts_with(&ctx.scope.toolchain_bin_dir) {
        return Some(format!(
            "left the program {name} at {} that the exposure link pointed at (the bin CLI installed it there): \
             {nothing_recorded}; `bin remove {name}` removes it",
            shown_in_a_sentence(target)
        ));
    }
    return None;
}

/// What:
/// The uv tool that lists `name` among its programs,
/// from the same `uv tool list` the uv route is read with.
/// Why:
/// uv's listing is the one manager listing that maps a program to the unit that installed it,
/// so this sentence can name the exact command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUvOwnerOf(ctx: Context, name: string): string | undefined
/// ```
fn the_uv_owner_of(
    ctx: &Context,
    name: &str,
) -> Option<String> {
    // What:
    // `uv`'s program, or nothing named when a `rustup` question this command ended at its deadline stopped the lookup.
    // Why:
    // This sentence only says which tool owns a program found on `PATH`;
    // a question nobody answered leaves that unreported rather than pointing a person at a command that was not chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let program: string; try { program = theManagerProgram(ctx, 'uv'); } catch { return undefined; }
    // ```
    let program: String = match super::the_manager_answer::the_manager_program_of(
        ctx,
        super::the_record::Manager::Uv,
    ) {
        Ok(program) => program,
        Err(_) => return None,
    };
    let outcome = ctx.run(&ctx.request(&program, &["tool", "list"]));
    if !outcome.succeeded() {
        return None;
    }
    return the_tool_above(&outcome.stdout, name);
}

/// What:
/// The tool whose block in `uv tool list` holds the program row `- <name>`.
/// Why:
/// The listing prints a tool's name and version,
/// then its programs indented below,
/// so the owner is the last unindented row above the program's row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theToolAbove(output: string, name: string): string | undefined
/// ```
fn the_tool_above(
    output: &str,
    name: &str,
) -> Option<String> {
    let mut owner: Option<String> = None;
    for row in output.split('\n') {
        if row.starts_with(char::is_whitespace) || row.starts_with('-') {
            let program: &str = row.trim().trim_start_matches('-').trim();
            if program == name {
                return owner;
            }
            continue;
        }
        let word: Option<&str> = row.split_whitespace().next();
        if let Some(tool_name) = word {
            owner = Some(tool_name.to_string());
        }
    }
    return None;
}

/// What:
/// One sentence per program a manager placed for a name no row of the lock declares,
/// ahead of the rebuild that removes those names' links.
/// Why:
/// Those programs stay,
/// so a person reading `install` or `list` has to meet them there,
/// with the command that takes each away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leftoversNothingRecords(ctx: Context): string[]
/// ```
pub fn leftovers_nothing_records(ctx: &Context) -> Vec<String> {
    let held: Vec<HeldRecord> = held_records(ctx).unwrap_or_default();
    return leftovers_nothing_records_from(ctx, &held);
}

/// What:
/// One sentence per program a manager placed for a name no row of the lock declares,
/// using the records this run already read.
/// Why:
/// The retirement reads the same records,
/// so reading them once answers both scans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leftoversNothingRecordsFrom(ctx: Context, held: HeldRecord[]): string[]
/// ```
pub fn leftovers_nothing_records_from(
    ctx: &Context,
    held: &[HeldRecord],
) -> Vec<String> {
    let entries = match fs::read_dir(&ctx.scope.exposure_dir) {
        Ok(entries) => entries,
        // Nothing is linked yet, so nothing of a manager's can stand behind a link of this scope's.
        Err(_) => return Vec::new(),
    };
    // What: every program a record already speaks for, the run's own record and each worktree's.
    // Why: an entry of this tool's own says what was installed and why it is still there,
    //  and this scan is only about the programs no entry can speak for.
    // Why: an install a worktree made is this tool's install as much as the checkout's,
    //  so saying the tool keeps no record of it would be false, and a person would be sent to remove by hand
    //  what a later run of this tool retires.
    //  A record that cannot be read is left to the retirement, which fails the run with the file and both ways out;
    //  this scan says nothing about a file it could not read rather than calling every program unrecorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const one of heldRecords(ctx) ?? []) for (const entry of [...one.record.installs.values(), ...one.record.superseded]) recorded.push(...entry.programs);
    // ```
    let mut recorded: Vec<String> = Vec::new();
    for one in held {
        for entry in one
            .record
            .installs
            .values()
            .chain(one.record.superseded.iter())
        {
            recorded.extend(entry.programs.iter().cloned());
        }
    }
    let mut sentences: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || a_row_declares(ctx.tools, &name) || recorded.contains(&name) {
            continue;
        }
        // Only a symbolic link is a name this tool wrote; anything else at the name is a person's.
        if !entry
            .file_type()
            .map(|kind| return kind.is_symlink())
            .unwrap_or(false)
        {
            continue;
        }
        let Ok(target) = fs::read_link(entry.path()) else {
            continue;
        };
        if let Some(sentence) = the_sentence_of(ctx, &name, &target) {
            sentences.push(sentence);
        }
    }
    sentences.sort();
    return sentences;
}
