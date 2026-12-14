//! What:
//! The declared Rust parts a `rustup-toolchain` row's toolchain lacks,
//! and the one place both commands ask for them:
//! `install` adds each missing part,
//! and `list` counts a toolchain that lacks one as drift.
//! Why:
//! A toolchain another program installed at the locked version never reaches the installing function,
//! so the lock's `rustComponents` and `rustTargets` rows need a second place that applies them;
//! asking `rustup` what the toolchain holds keeps a sync on a complete machine free of any add,
//! and one question answers for both commands.
//! Both questions are the component listing:
//! a target is the `rust-std-<triple>` line of it
//! (`list_targets` in rustup 1.29.3's `src/cli/rustup_mode.rs` keeps exactly those components),
//! and `rustup target add` installs that component.
//! `install_rust_android.rs` keeps the two installing routes and this file the parts question.
//! A `rustup-components` row reads the same answer through `read_a_components_row`,
//! because its toolchain belongs to another row and its declared parts are all it acts on.
//! This question ends at `THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS`:
//! an answer that never comes stops the install or the listing with a failure saying the toolchain's parts could not be read,
//! and it is never read as a toolchain that holds nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function reconcileRustParts(ctx: Context, tool: LockedTool, added: string[]): void  // throws
//! export function missingRustParts(ctx: Context, tool: LockedTool): string[]  // throws
//! ```

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `run_checked` from `super::super::install_support`,
/// which starts `rustup` and turns a non-zero exit into an error naming the step.
use super::super::install_support::run_checked;
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports what this file uses from `super::super::runner`:
/// the request a question is asked with,
/// and what `rustup` answered.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};

/// What:
/// The names one option row of the lock declares,
/// or an empty list when the row is absent.
/// Why:
/// Both loops below treat "absent" and "empty" the same,
/// which is the row the sync has nothing to ask `rustup` about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaredNames(row: string[] | undefined): string[]
/// ```
fn declared_names(row: &Option<Vec<String>>) -> Vec<String> {
    // What: `.clone()` copies the declaration's list out of the lock entry; `.unwrap_or_default()` then
    // substitutes an empty list when the row is absent (its sibling `.unwrap_or(value)` takes a value).
    // Why: the loops move each name out of the list, so they cannot borrow the lock entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...(row ?? [])];
    // ```
    return row.clone().unwrap_or_default();
}

/// What:
/// The names `rustup component list --installed --toolchain <channel>` prints,
/// asked for by this tool,
/// or the failure of that question.
/// Why:
/// Asking `rustup` what it holds is what lets a sync on a complete machine add nothing,
/// and the components are the one listing that answers both questions:
/// `rustup target list --installed` prints exactly the targets whose `rust-std-<target>` component it
/// holds (`list_targets` in rustup 1.29.3's `src/cli/rustup_mode.rs` keeps the components whose
/// `short_name()` is `rust-std`),
/// and `rustup target add` installs that component.
/// So a toolchain's targets are read from its component lines and the second listing is not asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installedComponents(ctx: Context, tool: LockedTool): string[]
/// ```
fn installed_components(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Vec<String>, ToolchainError> {
    // What:
    // the second of the two read-only questions,
    // which carries the deadline,
    // built from a `rustup_query` so it cannot install the toolchain it asks about.
    // Why:
    // See `Context::rustup_query`,
    // whose request sets `RUSTUP_AUTO_INSTALL=0`:
    // a query that installs answers as if the parts were always there.
    // See `Context::the_parts_the_toolchain_holds` for why this one question ends at the deadline.
    let request: RunRequest = ctx.the_parts_the_toolchain_holds(tool.rustup_channel());
    let what: String = "rustup component list --installed".to_string();
    // What:
    // `run_checked` starts `rustup` and turns a non-zero exit into an error naming this step,
    // and a question this command ended at its deadline into the deadline's own sentence.
    // Why:
    // a listing that fails,
    // or that never came,
    // cannot prove which parts are installed,
    // so the tool is reported as failed rather than as unchanged,
    // and an ended question is never read as a toolchain that holds no parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = runChecked(ctx, request, what, tool.declaration.id);
    // ```
    let outcome: RunOutcome = run_checked(ctx, &request, &what, &tool.declaration.id)?;
    // What: the answer's lines read as component names,
    // wrapped as the success of a question that was answered.
    // Why: the caller compares these names with the lock's declarations,
    // and the question's own failure `?` already returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theComponentsOnEachLine(outcome.stdout);
    // ```
    return Ok(the_components_on_each_line(&outcome.stdout));
}

/// What:
/// The component names a `rustup component list --installed` answer holds:
/// one trimmed name per line,
/// with the empty lines dropped.
/// Why:
/// The answer is text from another program,
/// so the reader of it stands apart from the question that produced it:
/// the `rustup-components` route reads the same answer without an install behind it.
/// A line that is not a bare component name is no name at all:
/// `rustup component list --installed` prints the bare names,
/// while the listing without `--installed` decorates each one
/// (`clippy-x86_64-unknown-linux-gnu (installed)`),
/// which is not the form this reader accepts
/// (measured 2026-11-30 against this machine's `rustup 1.29.3`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theComponentsOnEachLine(stdout: string): string[]
/// ```
pub(crate) fn the_components_on_each_line(stdout: &str) -> Vec<String> {
    // What: `Vec<String>` is a growable list of owned strings
    // (the siblings a reader might expect are `&[String]`, a borrowed slice, and `[String; N]`, a fixed-size array).
    // Why: `Vec` because the number of printed names is only known at run time;
    // owned `String` because each one outlives the borrowed line it was cut from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    for line in stdout.lines() {
        // What: `.trim()` returns the line without surrounding whitespace as a borrowed `&str`.
        // Why: a trailing space would make a name that is present look different from the lock's spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = line.trim();
        // ```
        let name: &str = line.trim();
        if !name.is_empty() {
            // What: `.push(name.to_string())` adds an owned copy of the borrowed name to the list.
            // Why: the copy outlives this loop's borrow of the answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // names.push(name);
            // ```
            names.push(name.to_string());
        }
    }
    // What: `names` is the tail expression of this function,
    // so the list is what it returns.
    // Why: the caller wants the names,
    // and an empty answer is a list with no names in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names;
    // ```
    return names;
}

/// What:
/// The target triples whose standard library this toolchain holds,
/// read from the `rust-std-<triple>` lines of `rustup component list --installed`.
/// Why:
/// `rustup target list --installed` prints exactly those triples
/// (`list_targets` in rustup 1.29.3's `src/cli/rustup_mode.rs` keeps the installed components whose
/// `short_name()` is `rust-std`),
/// and `rustup target add` installs the `rust-std-<triple>` component,
/// so the component lines already answer the target question and one listing is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTargetsWhoseStandardLibraryItHolds(components: string[]): string[]
/// ```
pub(crate) fn the_targets_whose_standard_library_it_holds(components: &[String]) -> Vec<String> {
    // What:
    // the prefix every such component line starts with,
    // and the triples being collected.
    // Why:
    // The triple is the rest of the line,
    // and a component of another name installs no standard library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = 'rust-std-';
    // const targets: string[] = [];
    // ```
    let prefix: &str = "rust-std-";
    let mut targets: Vec<String> = Vec::new();
    for component in components {
        // What:
        // `.strip_prefix` is the text after the prefix as an `Option`, present only for such a line.
        // Why:
        // Every other component name is not a target, and the present branch is the one to keep.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const triple = component.startsWith(prefix) ? component.slice(prefix.length) : undefined;
        // ```
        let Some(triple) = component.strip_prefix(prefix) else {
            continue;
        };
        // What:
        // `.push(triple.to_string())` adds an owned copy of the borrowed triple.
        // Why:
        // The answer outlives this loop's borrow of the listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // targets.push(triple);
        // ```
        targets.push(triple.to_string());
    }
    return targets;
}

/// What:
/// Whether `installed` holds `name` as that exact text.
/// Why:
/// The targets are the `rust-std-<triple>` component lines,
/// so a longer name that merely starts with a declared one
/// (`wasm32-wasip1-threads` for a declared `wasm32-wasip1`)
/// is a different standard library and must not count as the declared target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsExactly(installed: string[], name: string): boolean
/// ```
fn lists_exactly(
    installed: &[String],
    name: &str,
) -> bool {
    for listed in installed {
        if listed == name {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether `long` is `short` plus a hyphen and one of `targets`.
/// Why:
/// It is the one test both directions of `lists_component` need:
/// the listing's spelling of the declared name,
/// and the declared name's spelling of the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spelledWithOneOfTheTargets(long: string, short: string, targets: string[]): boolean
/// ```
fn spelled_with_one_of_the_targets(
    long: &str,
    short: &str,
    targets: &[String],
) -> bool {
    // What: `let Some(leftover) = ... else { return false }` binds the text after the prefix and leaves the
    // function with `false` when `long` does not start with it (the sibling is a plain `match`).
    // Why: `long` need not carry the prefix at all, which is the common case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!long.startsWith(short + '-')) return false;
    // ```
    let Some(leftover) = long.strip_prefix(&format!("{short}-")) else {
        return false;
    };
    return lists_exactly(targets, leftover);
}

/// What:
/// Whether `installed` holds the component `name`,
/// either as that bare name (`rust-src`)
/// or as that name plus one of the toolchain's target triples
/// (`clippy` is installed when the listing shows `clippy-x86_64-unknown-linux-gnu`),
/// and in either spelling:
/// a run that already added the bare name covers a declaration that names the triple.
/// Why:
/// `rustup component list --installed` spells a component with the target triple it was built for,
/// while the lock declares the bare name,
/// and only a suffix that is one of the toolchain's own targets names the same component:
/// `rustc-dev-x86_64-unknown-linux-gnu` is not the component `rustc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsComponent(installed: string[], name: string, targets: string[]): boolean
/// ```
fn lists_component(
    installed: &[String],
    name: &str,
    targets: &[String],
) -> bool {
    for listed in installed {
        if listed == name {
            return true;
        }
        if spelled_with_one_of_the_targets(listed, name, targets)
            || spelled_with_one_of_the_targets(name, listed, targets)
        {
            return true;
        }
    }
    return false;
}

/// What:
/// Runs `rustup <listing> add <name> --toolchain <channel>` and records the sentence the report prints.
/// Why:
/// Both rows add a part the same way,
/// and the sentence has to name the part and the listing that missed it.
/// Every part is judged against the one listing an install asks for,
/// `rustup component list --installed`,
/// so the sentence names that listing for a component and the `rust-std-<triple>` line of it for a target:
/// naming `rustup target list --installed` would send a person to a command this run never made,
/// whose own answer then differs from what the sentence says about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addPart(ctx: Context, tool: LockedTool, listing: 'component' | 'target', name: string, added: string[]): void
/// ```
fn add_part(
    ctx: &Context,
    tool: &LockedTool,
    listing: &str,
    name: &str,
    added: &mut Vec<String>,
) -> Result<(), ToolchainError> {
    let request: RunRequest = ctx.request(
        "rustup",
        &[listing, "add", name, "--toolchain", tool.rustup_channel()],
    );
    let what: String = format!("rustup {listing} add ({name})");
    run_checked(ctx, &request, &what, &tool.declaration.id)?;
    // What:
    // the listing the part was looked for in and found missing,
    // which is the component listing for both kinds of part, and for a target its `rust-std-<triple>` line.
    // Why:
    // The reader has to learn which part was added to a toolchain that was already at its version,
    // and which question said it was absent,
    // so the sentence names the command this run asked and, for a target, the line of the answer it read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const looked = listing === 'target'
    //   ? `the \`rust-std-${name}\` line of \`rustup component list --installed\``
    //   : '`rustup component list --installed`';
    // added.push(`${id}: ${version} was already installed; added the declared ${listing} ${name}, which ${looked} did not show`);
    // ```
    let looked: String = match listing {
        "target" => format!("the `rust-std-{name}` line of `rustup component list --installed`"),
        _ => "`rustup component list --installed`".to_string(),
    };
    added.push(format!(
        "{}: {} was already installed; added the declared {listing} {name}, which {looked} did not show",
        tool.declaration.id, tool.version
    ));
    return Ok(());
}

/// What:
/// Adds every declared component and target `rustup` does not have for this toolchain,
/// one sentence per part added into `added`,
/// and returns the error of the first listing or add that failed.
/// Why:
/// A toolchain another program installed at the locked version never reaches `install_tool`,
/// so the lock's `rustComponents` and `rustTargets` rows need a second place that applies them;
/// asking `rustup` first keeps a sync on a complete machine free of any add.
/// The sentences stay with the caller when a later add fails,
/// so parts this run did add are still reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconcileRustParts(ctx: Context, tool: LockedTool, added: string[]): void  // throws
/// ```
pub fn reconcile_rust_parts(
    ctx: &Context,
    tool: &LockedTool,
    added: &mut Vec<String>,
) -> Result<(), ToolchainError> {
    let components: Vec<String> = declared_names(&tool.declaration.options.rust_components);
    let targets: Vec<String> = declared_names(&tool.declaration.options.rust_targets);
    if components.is_empty() && targets.is_empty() {
        return Ok(());
    }
    // What: `?` returns early with the error when the listing fails.
    // Why: a toolchain whose listing cannot be read is a failed tool, not an unchanged one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let heldComponents = heldComponents(ctx, tool);  // throws
    // let heldTargets = theTargetsWhoseStandardLibraryItHolds(heldComponents);
    // ```
    let mut held_components: Vec<String> = installed_components(ctx, tool)?;
    let mut held_targets: Vec<String> =
        the_targets_whose_standard_library_it_holds(&held_components);
    let mut added_component: bool = false;
    for name in components {
        if lists_component(&held_components, &name, &held_targets) {
            continue;
        }
        add_part(ctx, tool, "component", &name, added)?;
        // A successful add leaves that component installed, so a later declaration naming the same
        // component (the same text, or the same part under another spelling) is not added again.
        held_components.push(name.clone());
        added_component = true;
    }
    // A component add can bring a target's standard library with it (`rust-std-<triple>`), so the listing is
    // read again, and the targets derived from it again, before any target is judged missing.
    if added_component && !targets.is_empty() {
        held_components = installed_components(ctx, tool)?;
        held_targets = the_targets_whose_standard_library_it_holds(&held_components);
    }
    for name in targets {
        if lists_exactly(&held_targets, &name) {
            continue;
        }
        add_part(ctx, tool, "target", &name, added)?;
        // Same reason as the components above: the triple's standard library is installed now, and a
        // duplicate declaration of it must not add it twice.
        held_targets.push(name.clone());
    }
    return Ok(());
}

/// What:
/// The declared Rust parts `rustup` does not list as installed for this row's toolchain:
/// one sentence per missing component and per missing target,
/// or an empty list when the toolchain holds every declared part.
/// Why:
/// `install` adds such a part and `list` said the toolchain was in sync without it
/// (issue 6634's Low point 5),
/// so one question answers for both:
/// `list` counts a toolchain that lacks a declared part as drift,
/// and names what the next `install` would add.
/// A row that declares no part asks `rustup` nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function missingRustParts(ctx: Context, tool: LockedTool): string[]  // throws
/// ```
pub fn missing_rust_parts(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Vec<String>, ToolchainError> {
    let components: Vec<String> = declared_names(&tool.declaration.options.rust_components);
    let targets: Vec<String> = declared_names(&tool.declaration.options.rust_targets);
    if components.is_empty() && targets.is_empty() {
        return Ok(Vec::new());
    }
    // What:
    // the component names `rustup component list --installed` prints for this toolchain,
    // and the target triples whose standard library those lines hold.
    // Why:
    // One question answers both:
    // the targets are the `rust-std-<triple>` lines,
    // and the component check needs the targets to read a component spelled with one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heldComponents = heldComponents(ctx, tool);
    // const heldTargets = theTargetsWhoseStandardLibraryItHolds(heldComponents);
    // ```
    let held_components: Vec<String> = installed_components(ctx, tool)?;
    let held_targets: Vec<String> = the_targets_whose_standard_library_it_holds(&held_components);
    // What: the sentences for the declared parts those two lists do not hold,
    // wrapped as the success of this question.
    // Why: the comparison stands apart from the question,
    // so the `rustup-components` route reads one answer the same way without an install behind it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return thePartsAToolchainLacks(tool, heldComponents, heldTargets);
    // ```
    return Ok(the_parts_a_toolchain_lacks(
        tool,
        &held_components,
        &held_targets,
    ));
}

/// What:
/// The sentences for the parts `tool` declares and these held names do not answer:
/// one per missing component,
/// and one per missing target.
/// Why:
/// Two commands read one answer:
/// `list` names each sentence in the row's drift line,
/// and `install` records a sentence for each part it adds;
/// keeping the comparison here is what makes both read a held name the same way,
/// and what lets the `rustup-components` route use it without asking `rustup` a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePartsAToolchainLacks(tool: LockedTool, heldComponents: string[], heldTargets: string[]): string[]
/// ```
pub(crate) fn the_parts_a_toolchain_lacks(
    tool: &LockedTool,
    held_components: &[String],
    held_targets: &[String],
) -> Vec<String> {
    let components: Vec<String> = declared_names(&tool.declaration.options.rust_components);
    let targets: Vec<String> = declared_names(&tool.declaration.options.rust_targets);
    // What:
    // the sentences being collected, one per part the toolchain lacks.
    // Why:
    // A person acts on each name, and there may be more than one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing: string[] = [];
    // ```
    let mut missing: Vec<String> = Vec::new();
    for name in components {
        if lists_component(held_components, &name, held_targets) {
            continue;
        }
        missing.push(format!("the toolchain lacks the declared component {name}"));
    }
    for name in targets {
        if lists_exactly(held_targets, &name) {
            continue;
        }
        missing.push(format!("the toolchain lacks the declared target {name}"));
    }
    return missing;
}
