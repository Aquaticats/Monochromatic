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
/// Imports the rustc target a platform id names,
/// which is the target the build from a checkout is given.
use super::super::layout::the_rust_target_of;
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
/// and the reader that says whether one names a `musl` machine.
use super::super::update_resolve::{
    LINUX_PLATFORMS,
    is_musl,
};

/// What:
/// The artifact row of the host's platform for a tool,
/// or an error naming the tool,
/// the platform and the steps that give this platform a row or an install.
/// Why:
/// A lock without a row for this platform cannot install the tool from an archive here;
/// the message says so rather than failing later on an empty URL,
/// and every step it prints is one a control carries out on a fixture plan and lock
/// (`install_support/the_steps_the_refusal_prints_tests`),
/// because three wordings of it named steps that could not work:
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
    return Err(the_no_row_refusal(scope, tool, platform));
}

/// What:
/// The refusal a lock with no row for this platform answers with,
/// as its parts:
/// the tool and the platform,
/// the platforms a lock records and the rule that left this row out,
/// why no other machine and no asset glob settles it,
/// and the plan edits and the build that do.
/// Why:
/// A person whose platform has no row needs the state named before the steps mean anything,
/// and each step has to be one a control carries out on a fixture plan and lock;
/// the parts are lines of their own because that is how the terminal shows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noRowRefusal(scope: Scope, tool: LockedTool, platform: string): Error {
///   const recorded = LINUX_PLATFORMS.join(', ');
///   const parts = [`the toolchain lock has no artifact for ${tool.id} on ${platform}.`];
///   if (!LINUX_PLATFORMS.includes(platform)) parts.push(`... four Linux platforms only ...`);
///   else if (isMusl(platform)) parts.push(`... says Linux, this CPU and musl ...`);
///   else parts.push(`... says Linux and this CPU ...`);
///   if (LINUX_PLATFORMS.includes(platform)) parts.push(`... a name that says ${kinds} is dropped ...`);
///   parts.push(`... never from the host the resolution runs on ...`);
///   parts.push(`options.asset ... can let a GPU build's name through ... cannot give this platform a name ...`);
///   if (LINUX_PLATFORMS.includes(platform)) parts.push(`- update alone ... or name a version ...`);
///   if (ownTool && isMusl(platform)) parts.push(`- cargo build --release --target ...`);
///   parts.push(`- set the request and the route together ... or delete the entry ...`);
///   parts.push(`- ... needs cargo and cargo-binstall on PATH ... pnpm, uv or go row ...`);
///   parts.push(`- a program placed elsewhere ... a new entry beside it ...`);
///   return failureLines(parts);
/// }
/// ```
fn the_no_row_refusal(
    scope: &super::super::scope::Scope,
    tool: &LockedTool,
    platform: &str,
) -> ToolchainError {
    // What: the four platform ids a lock records, written as one list between brackets, the way prose quotes them.
    // Why: "why is my platform not in the lock" is answered by that list, and it is read from the one table the
    //  lock is written from, so a fifth platform would be named here without this sentence changing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = LINUX_PLATFORMS.join(', ');
    // ```
    let recorded: String = LINUX_PLATFORMS.join(", ");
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
    // const recordedPlatform = LINUX_PLATFORMS.includes(platform);
    // ```
    let is_recorded: bool = LINUX_PLATFORMS.contains(&platform);
    // What: the rule line, chosen by the arm this platform is in.
    // Why: the row a platform gets is decided by the platform id and by the names a release carries, and each arm
    //  names every condition the chooser applies to it, because one clause of several is a rule a person cannot act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!recorded) parts.push(`... whatever a release names.`);
    // else if (isMusl(platform)) parts.push(`... says Linux, this CPU and musl ...`);
    // else parts.push(`... says Linux and this CPU ...`);
    // ```
    if !is_recorded {
        lines.push(format!(
            "The lock records a downloaded tool for the four Linux platforms only ({recorded}), \
             so it can hold no row for {platform} whatever a release names."
        ));
    } else if is_musl(platform) {
        lines.push(format!(
            "The lock records a downloaded tool for the four Linux platforms only ({recorded}), and a `-musl` platform \
             takes an asset only when its name says Linux, this CPU and `musl`, so the lock holds no row for {platform}."
        ));
    } else {
        lines.push(format!(
            "The lock records a downloaded tool for the four Linux platforms only ({recorded}), and this platform's row \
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
    lines.push(
        "`options.asset` narrows the names the chooser may pick from: it can let a GPU build's name through, and a \
         pattern of your own that matches none of the release's names takes every name away, so it cannot give this \
         platform a name the release does not carry."
            .to_string(),
    );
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
    if is_recorded
        && is_musl(platform)
        && is_repository_published(tool)
        && the_rust_target_of(platform).is_some()
    {
        // What: the build from a checkout, with the target that platform needs and the binary it writes.
        // Why: a `cargo:` request for one of this repository's crates is run with compiling switched off, and the four
        //  shadow tools' build jobs list no `musl` target, so no release of one carries a `musl` archive and a checkout
        //  is the only step that gives a `musl` machine one of those programs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (target !== undefined) parts.push(`... cargo build --release --target ${target} ...`);
        // ```
        let target: &str = the_rust_target_of(platform).expect("the arm above asked for a target");
        let first_bin: &str = tool.declaration.bins.first().map_or("", String::as_str);
        // What: the file whose build jobs decide whether a release of this repository carries a `musl` archive.
        // Why: a person who needs that to change has to know which matrix decides it, and a person on a tool whose job
        //  gains the target has to know the version step becomes the one that works; the path is the repository's own.

        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const workflow = '.github/workflows/cargo-publish.yml';
        // ```
        let workflow: &str = ".github/workflows/cargo-publish.yml";
        lines.push(format!(
            "- Build it from a checkout of this repository: a `cargo:` request for one of this repository's crates \
             never compiles, so the program comes from a build. Run `cargo build --release --target {target}` in the \
             crate's own folder of a checkout, which writes `target/{target}/release/{first_bin}`. A release carries a \
             `musl` archive only where one of this repository's build jobs in {workflow} lists a `musl` target: where \
             no job does, this build is the step and the version step above is not, and where one does, that version \
             step is."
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
    lines.push(format!(
        "- A package-registry request ends this entry's refusal only when it is set on this entry in {plan_file}: set \
         its `request` and its `route` together, and its `bins` to the programs that request's package holds, to \
         `cargo:<crate>@<version>` with `cargo-binstall`, to `npm:<package>@<version>` with `mpm-pnpm`, to \
         `pipx:<package>@<version>` with `mpm-uvx`, or to `go:<module>@<version>` with `go-install`, then run \
         `{install}`. Deleting this entry from that file ends it too, and the next install writes the lock without it."
    ));
    lines.push(
        "- A `cargo:` request starts `cargo binstall`, so it needs `cargo` and `cargo-binstall` on `PATH`; `npm:`, \
         `pipx:` and `go:` start the plan's own `pnpm`, `uv` or `go` row, which a plan that declares none cannot."
            .to_string(),
    );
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
