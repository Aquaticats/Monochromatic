//! What:
//! The artifact row this host installs a tool from,
//! or the refusal that names the tool,
//! the platform,
//! the state that left the row out,
//! and the steps that settle it when the lock holds no row for this machine.
//! Why:
//! A lock is resolved on one machine and installed on another,
//! so the row this host needs may be missing;
//! one function answers with that row or with a message a person can act on,
//! so no installer fails later on an empty URL,
//! and the message names no step that cannot settle the state:
//! which rows a release gets is read from that release's asset names and from the platform id,
//! never from the host the resolution runs on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-artifact-row-of-this-host.ts
//! export function artifactForHost(scope: Scope, tool: LockedTool, platform: string): Artifact;  // throws
//! ```

/// Imports the rule a path inside a printed sentence obeys,
/// so the plan file the version step edits is shown with every character nobody can see escaped.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// Imports the question whether a tool is one this repository publishes,
/// whose releases its own build jobs decide.
use super::super::cargo_installs::is_repository_published;
/// Imports `ToolchainError` from the toolchain error module,
/// the failure a lock with no row for this machine answers with.
use super::super::error::ToolchainError;
/// Imports the route a plan row names,
/// which decides whether its install reads an artifact row at all.
use super::super::model::Route;
/// Imports `Artifact` and `LockedTool` from the toolchain model,
/// the record of a tool the lock names and the one row of it this host installs from.
use super::super::model::{
    Artifact,
    LockedTool,
};
/// Imports the builder of the command a printed remedy names,
/// so the command the refusal prints carries the scope word of the run that printed it.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the kinds of name the release chooser drops,
/// which are the names no release can give this platform a row with.
use super::super::update_github_assets::the_kinds_of_names_the_chooser_drops;
/// Imports the platform ids a lock records,
/// and the readers that say whether one names a `musl` or a macOS machine.
use super::super::update_resolve::{
    PLATFORMS,
    is_macos,
    is_musl,
};
/// Imports the lookup of one plan row by its id,
/// which is how the sentence asks whether a registry form's manager can install here.
use super::super::util::find_tool;

/// What:
/// The artifact row of the host's platform for a tool,
/// or an error naming the tool,
/// the platform and the steps that give this platform a row or an install.
/// Why:
/// A lock without a row for this platform cannot install the tool from an archive here;
/// the message says so rather than failing later on an empty URL,
/// and every step it prints is one a control carries out on a fixture plan and lock
/// (`install_support/the_steps_the_refusal_prints_tests`),
/// which is why it reads the whole plan and not only this tool:
/// a registry form is a step here only where the manager row it starts can install on this platform,
/// and the sentence says which rows those are.
/// Three wordings of it named steps that could not work:
/// no machine writes a row a release does not name,
/// the plan has no field that adds a platform,
/// and a placement outside this toolchain's own version directory is invisible to `install`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function artifactForHost(scope: Scope, tool: LockedTool, platform: string): Artifact  // throws
/// ```
pub fn artifact_for_host<'a>(
    scope: &super::super::scope::Scope,
    tools: &[LockedTool],
    tool: &'a LockedTool,
    platform: &str,
) -> Result<&'a Artifact, ToolchainError> {
    for (row_platform, artifact) in &tool.artifacts {
        if row_platform == platform {
            return Ok(artifact);
        }
    }
    // What: `the_no_row_refusal` builds the whole sentence, and this line hands the caller the failure it made.
    // Why: the sentence has several parts and two shapes, so it lives in a function of its own rather than here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw noRowRefusal(scope, tool, platform);
    // ```
    return Err(the_no_row_refusal(scope, tools, tool, platform));
}

/// What:
/// One form of the plan edit that installs a tool without an artifact row of its own:
/// the request prefix a plan writes,
/// the placeholder the sentence spells under it,
/// the route that reads the request,
/// and the plan row that route starts.
/// Why:
/// A form is a step on a platform only when the manager it starts can install there,
/// and the three managers read that answer from the plan itself,
/// so the forms and the reasons the remaining ones are no steps come from one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ARegistryForm = { prefix: string; placeholder: string; route: string; manager: string };
/// const REGISTRY_FORMS: ARegistryForm[] = [...];
/// ```
struct ARegistryForm {
    /// What the request starts with (`npm:`).
    prefix: &'static str,
    /// What the sentence spells between the prefix and the version (`<package>`).
    placeholder: &'static str,
    /// The route the request is read by (`pnpm`).
    route: &'static str,
    /// The plan row that route runs (`pnpm`).
    manager: &'static str,
}

/// The three forms of the plan edit that start a package manager,
/// in the order the sentence lists them.
const REGISTRY_FORMS: [ARegistryForm; 3] = [
    ARegistryForm {
        prefix: "npm:",
        placeholder: "<package>",
        route: "pnpm",
        manager: "pnpm",
    },
    ARegistryForm {
        prefix: "pipx:",
        placeholder: "<package>",
        route: "uv",
        manager: "uv",
    },
    ARegistryForm {
        prefix: "go:",
        placeholder: "<module>",
        route: "go-install",
        manager: "go",
    },
];

/// What:
/// Whether a plan row's install reads an artifact row of the lock.
/// Why:
/// A row whose route reads one can be installed here only where the lock holds its row for this platform,
/// and a row of the compiling routes installs without one,
/// so this is the question the sentence asks of a manager before it names the form that starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readsAnArtifactRow = (row) => ['archive', 'bin-sourced', 'android-sdk'].includes(row.route);
/// ```
fn reads_an_artifact_row(row: &LockedTool) -> bool {
    return matches!(
        row.declaration.route,
        Route::Archive | Route::BinSourced | Route::AndroidSdk | Route::Deb
    );
}

/// What:
/// What the plan and this platform make of the row one form starts.
/// Why:
/// Three answers are three different sentences:
/// the form is a step,
/// the plan declares no such row,
/// or the row is there and its own install is refused here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AManagerRowState = 'ready' | 'not-declared' | 'no-artifact-here';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
enum AManagerRowState {
    /// The row is declared and can install on this platform,
    /// so the form is a step.
    Ready,
    /// The plan declares no such row at all.
    NotDeclared,
    /// The row is declared and its route reads an artifact row this platform has none of.
    NoArtifactHere,
}

/// What:
/// The state of the row one form starts.
/// Why:
/// A person reads the sentence before the second refusal,
/// so a form is named only where the manager row it starts can install here;
/// every other form is named with the row it needs and what is missing from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRowState(tools, form, platform): AManagerRowState {
///   const row = tools.find((one) => one.id === form.manager);
///   if (row === undefined) return 'not-declared';
///   if (!readsAnArtifactRow(row)) return 'ready';
///   return row.artifacts.some(([key]) => key === platform) ? 'ready' : 'no-artifact-here';
/// }
/// ```
fn the_row_state(
    tools: &[LockedTool],
    form: &ARegistryForm,
    platform: &str,
) -> AManagerRowState {
    let Some(row): Option<&LockedTool> = find_tool(tools, form.manager) else {
        return AManagerRowState::NotDeclared;
    };
    if !reads_an_artifact_row(row) {
        return AManagerRowState::Ready;
    }
    if row.artifacts.iter().any(|(key, _)| return key == platform) {
        return AManagerRowState::Ready;
    }
    return AManagerRowState::NoArtifactHere;
}

/// What:
/// The family a platform id names,
/// read from the id's first segment (`linux-x64-musl` is `linux`).
/// Why:
/// An entry's `os` field is written as families,
/// and the id's first segment is the family the lock and the chooser spell,
/// so a sentence that shows an `os` list names the family this host is in,
/// rather than one a match guessed for every id it did not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFamilyOfTheId(platform: string): string
/// ```
fn the_family_of_the_id(platform: &str) -> &str {
    return platform.split('-').next().unwrap_or("");
}

/// What:
/// The families every platform id the lock records names,
/// read from the table the lock is written from.
/// Why:
/// The `os` example says which machines an entry stays for,
/// and those are the families the lock records rows for,
/// so the list it shows is that list rather than a word spelled here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFamiliesTheLockRecords(): string[]
/// ```
fn the_families_the_lock_records() -> Vec<&'static str> {
    let mut families: Vec<&'static str> = Vec::new();
    for platform in PLATFORMS {
        let family: &str = platform.split('-').next().unwrap_or("");
        if !families.contains(&family) {
            families.push(family);
        }
    }
    return families;
}

/// What:
/// The refusal a lock with no row for this platform answers with,
/// as its parts:
/// the tool and the platform,
/// the platforms a lock records and the rule that left this row out,
/// why no other machine and no asset glob settles it,
/// and the plan edits that do.
/// Why:
/// A person whose platform has no row needs the state named before the steps mean anything,
/// and each step has to be one a control carries out on a fixture plan and lock;
/// the parts are lines of their own because that is how the terminal shows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noRowRefusal(scope: Scope, tool: LockedTool, platform: string): Error {
///   const recorded = PLATFORMS.join(', ');
///   const parts = [`the toolchain lock has no artifact for ${tool.id} on ${platform}.`];
///   if (!PLATFORMS.includes(platform)) parts.push(`... four Linux platforms and macOS arm64 only ...`);
///   else if (isMusl(platform)) parts.push(`... says Linux, this CPU and musl ...`);
///   else if (isMacos(platform)) parts.push(`... says macOS and arm64 ...`);
///   else parts.push(`... says Linux and this CPU ...`);
///   if (PLATFORMS.includes(platform)) parts.push(`... a name that says ${kinds} is dropped ...`);
///   parts.push(`... never from the host the resolution runs on ...`);
///   parts.push(`options.asset ... can let a GPU build's name through ... cannot give this platform a name ...`);
///   if (PLATFORMS.includes(platform)) parts.push(`- update alone ... or name a version ...`);
///   if (ownTool && isMusl(platform)) parts.push(`- a musl archive comes from a release job that lists the target ...`);
///   parts.push(`- set the request and the route together ... or delete the entry ...`);
///   parts.push(`- ... needs cargo and cargo-binstall on PATH ... pnpm, uv or go row ...`);
///   parts.push(`- a program placed elsewhere ... a new entry beside it ...`);
///   return failureLines(parts);
/// }
/// ```
fn the_no_row_refusal(
    scope: &super::super::scope::Scope,
    tools: &[LockedTool],
    tool: &LockedTool,
    platform: &str,
) -> ToolchainError {
    // What: the platform ids a lock records, written as one list between brackets, the way prose quotes them.
    // Why: "why is my platform not in the lock" is answered by that list, and it is read from the one table the
    //  lock is written from, so a platform added to that table is named here without this sentence changing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = PLATFORMS.join(', ');
    // ```
    let recorded: String = PLATFORMS.join(", ");
    // What: `Vec<String>` is a growable list, held on the heap, whose items are owned `String`s (the sibling of
    //  `&[String]`, a borrowed list, and of `[String; N]`, a fixed-length array).
    // Why: the parts of the refusal are built one at a time, and their number depends on the platform, so a list
    //  that grows is what the `push` calls below need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: `push` adds one item to the end of a `Vec`, which is how a list grows by one part per statement.
    // Why: each part below is one line a person reads, so each one is its own item.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(`the toolchain lock has no artifact for ${tool.declaration.id} on ${platform}.`);
    // ```
    lines.push(format!(
        "the toolchain lock has no artifact for {} on {platform}.",
        tool.declaration.id
    ));
    // What: `contains` asks a fixed-size array whether one of its items equals this text.
    // Why: whether a release could ever get this platform a row is a different answer for a platform a lock records
    //  and for one it never records, and the person needs the one that holds for their machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordedPlatform = PLATFORMS.includes(platform);
    // ```
    let is_recorded: bool = PLATFORMS.contains(&platform);
    // What: the rule line, chosen by the arm this platform is in.
    // Why: the row a platform gets is decided by the platform id and by the names a release carries, and each arm
    //  names every condition the chooser applies to it, because one clause of several is a rule a person cannot act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!recorded) parts.push(`... whatever a release names.`);
    // else if (isMusl(platform)) parts.push(`... says Linux, this CPU and musl ...`);
    // else if (isMacos(platform)) parts.push(`... says macOS and arm64 ...`);
    // else parts.push(`... says Linux and this CPU ...`);
    // ```
    let recorded_platforms: &str = "the four Linux platforms and macOS arm64 only";
    if !is_recorded {
        lines.push(format!(
            "The lock records a downloaded tool for {recorded_platforms} ({recorded}), \
             so it can hold no row for {platform} whatever a release names."
        ));
    } else if is_musl(platform) {
        lines.push(format!(
            "The lock records a downloaded tool for {recorded_platforms} ({recorded}), and a `-musl` platform \
             takes an asset only when its name says Linux, this CPU and `musl`, so the lock holds no row for {platform}."
        ));
    } else if is_macos(platform) {
        lines.push(format!(
            "The lock records a downloaded tool for {recorded_platforms} ({recorded}), and this platform's row \
             needs an asset whose name says macOS and arm64, so the lock holds no row for {platform}."
        ));
    } else {
        lines.push(format!(
            "The lock records a downloaded tool for {recorded_platforms} ({recorded}), and this platform's row \
             needs an asset whose name says Linux and this CPU, so the lock holds no row for {platform}."
        ));
    }
    if is_recorded {
        // What: the kinds of name the chooser drops, read from the chooser's own two tables.
        // Why: a name that says Linux and this CPU is still dropped when it says one of these things, so a rule line
        //  naming the CPU alone leaves a person looking for a build the chooser will never take.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.push(`A name that says ${theKindsOfNamesTheChooserDrops()} is dropped from the candidates, and so is one that says another operating system or CPU.`);
        // ```
        lines.push(format!(
            "A name is also dropped when it is {}, when it says another operating system or CPU, and, unless an \
             `options.asset` pattern matches it, when it says a GPU build.",
            the_kinds_of_names_the_chooser_drops()
        ));
    }
    lines.push(format!(
        "That answer comes from the release's asset names and the platform id, and never from the host the resolution \
         runs on, so no other machine gives {platform} a row this release does not name."
    ));
    // What: the two things an `options.asset` glob can do and the one it cannot.
    // Why: the sentence said a glob could not help, while a glob that names a GPU build is the only way to ask for one
    //  and a pattern of the person's own that matches nothing is the state a loosened pattern settles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push('`options.asset` narrows the names the chooser may pick from: ... cannot give this platform a name the release does not carry.');
    // ```
    // What: the arm's own glob clause, because a platform no lock records is answered by no name at all.
    // Why: promising that a GPU build's name gets through, or that widening a pattern helps, is a promise about
    //  platforms the four rows are keyed by, and this arm has none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(isRecorded
    //   ? '`options.asset` narrows ... cannot give this platform a name the release does not carry.'
    //   : '`options.asset` narrows ... and no name it matches gives this platform a row: the lock records the four Linux platforms and macOS arm64 only.');
    // ```
    if is_recorded {
        lines.push(
            "`options.asset` narrows the names the chooser may pick from: it can let a GPU build's name through, and a \
             pattern of your own that matches none of the release's names takes every name away, so it cannot give \
             this platform a name the release does not carry."
                .to_string(),
        );
    } else {
        lines.push(format!(
            "`options.asset` narrows the names the chooser may pick from, and no name it matches gives {platform} a \
             row: the lock records the four Linux platforms and macOS arm64 only."
        ));
    }
    // What: the plan file this run reads, shown the way every printed path is.
    // Why: every edit the sentence names is one line of one file, and the file's name alone leaves a person to work out
    //  which scope's plan their run reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planFile = shownInASentence(scope.planFile);
    // ```
    let plan_file: String = shown_in_a_sentence(&scope.plan_file);
    if is_recorded {
        // What: the request the plan holds for this tool, as the plan writes it (`github:owner/repo@latest`), built by
        //  the request's own `text` method rather than spelled here.
        // Why: the step below tells a person to name a version in that very text, so quoting it is what makes the step
        //  carry out, and a request read from the plan cannot go stale in this sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = tool.declaration.request.text();
        // ```
        let request: String = tool.declaration.request.text();
        // What: the two commands the step prints, in the scope of the run that printed it.
        // Why: a named update resolves this row and leaves every other row alone, and the install is the command that
        //  was left as the words "install again" with no scope word to paste.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const update = theCommand(scope.kind, 'update', tool.declaration.id);
        // const install = theCommand(scope.kind, 'install', '');
        // ```
        let update: String = the_command(scope.kind, "update", &tool.declaration.id);
        let install: String = the_command(scope.kind, "install", "");
        lines.push(format!(
            "- `{update}` alone, with no plan edit, gives this platform a row when the release it names carries one \
             now: a request that names a range is read again by that command. Otherwise name a version whose release \
             carries a build this platform can take: write that version, as its tag is written or with a leading `v`, \
             into this entry's `request` in {plan_file} (today it reads `{request}`), which pins every platform that \
             reads the plan, then run `{update}` and then `{install}`."
        ));
    }
    if is_recorded && is_musl(platform) && is_repository_published(tool) {
        // What: where a `musl` row of one of this repository's tools comes from, for a platform the lock records and
        //  holds no row for.
        // Why: a `cargo:` request for one of these crates is run with compiling switched off, and the project decided on
        //  2026-12-13 that releases of the four shadow tools carry static `musl` archives beside the GNU ones, with the
        //  release work still open. So a release names one only where its build job listed the target, an older release
        //  names none, and the version step above is the step that gives the row once a release lists it. A build from a
        //  checkout is not offered: `install` reads only this tool's version directory, so a program built in a
        //  checkout's `target` folder leaves the entry refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.push(`- A release carries a \`musl\` archive only where its build job in ${workflow} listed the target ...`);
        // ```
        // What: the file whose build jobs decide whether a release of this repository carries a `musl` archive.
        // Why: a person on a pinned release has to know which matrix decides that, and the path is the repository's own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const workflow = '.github/workflows/cargo-publish.yml';
        // ```
        let workflow: &str = ".github/workflows/cargo-publish.yml";
        lines.push(format!(
            "- This repository's shadow tools are never compiled from a `cargo:` request, and a release of this tool \
             carries a `musl` archive only where its build job in {workflow} listed that platform's `musl` target: a \
             release published before its job did carries the GNU archives alone, so pinning that version gives \
             {platform} no row, while a release that lists the target is the one the version step above installs from. \
             A build from a checkout leaves this entry refused, because `install` reads only this tool's version \
             directory."
        ));
    }
    // What: the plan edits that do end this entry's refusal, the fields each one sets, and what a registry request
    //  needs before it runs.
    // Why: a plan entry holds `request` and `route` as two fields and nothing pairs them, and a registry route starts a
    //  manager the plan has to declare or a program the machine has to hold, so an edit named without those is a second
    //  refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push('- A package-registry request ends this entry\'s refusal only when it is set on this entry: ...');
    // ```
    let install: String = the_command(scope.kind, "install", "");
    // What: the forms that are steps here, each with the manager row it starts, and the reason every other form is not.
    // Why: a registry form starts a plan row of its own, and that row's install is refused on a platform the lock
    //  records no artifact for, so a form named without that answer is the second refusal this sentence exists to
    //  remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const forms = ['`cargo:<crate>@<version>` with `cargo-binstall`'];
    // const noSteps: string[] = [];
    // for (const form of REGISTRY_FORMS) {
    //   const why = whyAFormIsNoStep(tools, form, platform);
    //   if (why === undefined) forms.push(`\`${form.prefix}${form.placeholder}@<version>\` with \`${form.route}\``);
    //   else noSteps.push(`\`${form.prefix}\` needs the plan's \`${form.manager}\` row installed, and ${why}, so its own install is refused here`);
    // }
    // ```
    let mut forms: Vec<String> =
        vec!["`cargo:<crate>@<version>` with `cargo-binstall`".to_string()];
    let mut managers: Vec<String> = Vec::new();
    let mut no_steps: Vec<String> = Vec::new();
    for form in REGISTRY_FORMS {
        match the_row_state(tools, &form, platform) {
            AManagerRowState::Ready => {
                forms.push(format!(
                    "`{prefix}{placeholder}@<version>` with `{route}`",
                    prefix = form.prefix,
                    placeholder = form.placeholder,
                    route = form.route
                ));
                managers.push(format!(
                    "`{prefix}` starts the plan's own `{manager}` row.",
                    prefix = form.prefix,
                    manager = form.manager
                ));
            }
            AManagerRowState::NotDeclared => no_steps.push(format!(
                "`{prefix}` needs a `{manager}` row the plan does not declare",
                prefix = form.prefix,
                manager = form.manager
            )),
            AManagerRowState::NoArtifactHere => no_steps.push(format!(
                "`{prefix}` needs the plan's `{manager}` row installed, and that row has no artifact for \
                 {platform}, so its own install is refused here",
                prefix = form.prefix,
                manager = form.manager
            )),
        }
    }
    // What: the forms as one English list, with `or` before the last of them.
    // Why: the list is the object of a sentence, so three comma-separated forms would read as a run-on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theForms = forms.length === 1 ? forms[0] : `${forms.slice(0, -1).join(', ')}, or ${forms.at(-1)}`;
    // ```
    let the_forms: String = match forms.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{}, or {last}", rest.join(", ")),
        _ => forms.join(""),
    };
    lines.push(format!(
        "- A package-registry request ends this entry's refusal only when it is set on this entry in {plan_file}: set \
         its `request` and its `route` together, and its `bins` to the programs that request's package holds, to \
         {the_forms}, then run `{install}`."
    ));
    // What: the requirement line, with the managers' own sentences only when there is one of them.
    // Why: an empty tail would print a line ending in a space, and a person copying a command out of it gets the space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const needs = ['A `cargo:` request starts `cargo binstall`, so it needs `cargo` and `cargo-binstall` on `PATH`.'];
    // needs.push(...managers);
    // parts.push(`- ${needs.join(' ')}`);
    // ```
    let mut needs: Vec<String> = vec![
        "A `cargo:` request starts `cargo binstall`, so it needs `cargo` and `cargo-binstall` on `PATH`.".to_string(),
    ];
    needs.extend(managers.iter().cloned());
    lines.push(format!("- {}", needs.join(" ")));
    if !no_steps.is_empty() {
        lines.push(format!("- Not a step here: {}.", no_steps.join("; ")));
    }
    if !is_recorded {
        // What: the ends this platform's state has, which depend on whether an `os` list can leave this host out
        //  without leaving out the machines the entry's rows are for.
        // Why: `os` is written as families, so on a host of the family the lock's rows are for, every list that leaves
        //  this host out leaves every machine of that family out of the entry too, and the sentence may not offer it;
        //  and `os` is a resolution-affecting field, so only a deleted entry is one the next install writes the lock
        //  without.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const own = theFamilyOfTheId(platform);
        // const recorded = theFamilyTheLockRecords();
        // if (own === recorded) parts.push(`- The plan has no field that leaves out one CPU of a family: ... or build the program for this CPU ...`);
        // else parts.push(`- Leave this platform out of the entry ... a ${own} host is left out by \`"os": ["${recorded}"]\` ... or delete the entry ...`);
        // ```
        let its_own: &str = the_family_of_the_id(platform);
        let recorded_families: Vec<&'static str> = the_families_the_lock_records();
        if recorded_families.contains(&its_own) {
            lines.push(format!(
                "- The plan has no field that leaves out one CPU of a family: `os` limits an entry to whole families, \
                 so a list without `{its_own}` leaves out every {its_own} machine that reads the plan, this one included, \
                 and no list leaves out this CPU alone. The state has two ends: delete the entry from {plan_file}, and \
                 the next install writes the lock without it; or build the program for this CPU, which gives this \
                 machine the program and leaves the entry refused."
            ));
        } else {
            let mut quoted: Vec<String> = Vec::new();
            for family in &recorded_families {
                quoted.push(format!("\"{family}\""));
            }
            let the_recorded_machines: String = quoted.join(", ");
            lines.push(format!(
                "- Leave this platform out of the entry, which keeps it for the machines it is for: set its `os` to a \
                 family list this platform is not in (a {its_own} host is left out by \
                 `\"os\": [{the_recorded_machines}]`), and the install after that writes the lock with the entry \
                 still in it and its new `os`, because `os` is read when the entry is resolved; or delete the entry \
                 from {plan_file}, and the next install writes the lock without it."
            ));
        }
    } else {
        lines.push(format!(
            "- Deleting this entry from that file ends it too, and the next install writes the lock without it."
        ));
    }
    // What: the two edits the sentence used to offer and that end nothing, and why each leaves this entry refused.
    // Why: a program placed by its own installer or by the system package manager is invisible to `install`, and an
    //  entry added beside this one is a second entry rather than this one's repair, so both are said rather than
    //  offered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push('- A program placed by ... leaves it refused on every later run, and so does a new entry added beside it ...');
    // ```
    let add: String = the_command(scope.kind, "install", "<request>");
    lines.push(format!(
        "- A program placed by its own installer or by the system package manager leaves it refused on every later run, \
         because `install` reads only this tool's version directory under the toolchain root. A new entry added \
         beside it leaves this entry refused too: `{add}` appends the request as an entry of its own and adds no \
         `pipx:` request at all, so the refusal here comes back on every run until this entry is edited or deleted."
    ));
    // What: `failure_lines` builds the one error whose parts are already lines.
    // Why: the terminal shows each part on a line of its own, and only this function knows which breaks are the
    //  refusal's own; `failure` would carry them as characters of one part instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return failureLines(parts);
    // ```
    return ToolchainError::failure_lines(lines);
}
