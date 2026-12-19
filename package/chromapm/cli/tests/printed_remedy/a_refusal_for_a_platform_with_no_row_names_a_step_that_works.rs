//! What:
//! The control that the refusal a lock with no row for this platform prints names the state it met
//! and a step that settles it on the machine that reads it,
//! both for a `musl` platform a lock records and for a platform a lock never records.
//! Why:
//! The sentence this control holds printed two ways forward and neither of them could work:
//! `run \`chromapm update\` on a machine that resolves it,
//! or add the platform to the plan`
//! (M1 of the second-pass read of `0.2.7-alpha.40` and `0.2.7-alpha.41`).
//! Which rows a release gets is read from that release's asset names and from the platform id,
//! never from the host a resolution runs on
//! (`src/toolchain/update_github_assets.rs`, the guard that answers a `-musl` platform no asset whose name says no `musl`),
//! so every machine writes the same rows;
//! and `src/toolchain/model_decode/the_artifacts_and_their_digests.rs` refuses a row keyed by any platform id but the
//! four Linux ones, so no plan edit adds a platform.
//! The step this control requires is the one a stand-in release shows working:
//! a version whose release carries a build the platform can take,
//! written into the plan's request, gives that platform a row
//! (`update_resolve_tests`, `a_pinned_version_whose_release_names_a_musl_build_gives_a_musl_platform_its_row`).
//! A second step names no artifact row at all,
//! which is what a platform a lock never records needs,
//! and which the routes of `src/toolchain/install.rs` other than archive, bin-sourced, android-sdk and a `uv` wheel
//! bootstrap take:
//! they install from a package registry and read no artifact row.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.test.ts
//! const sentence = artifactForHost(ScopeKind.Repo, tool, 'linux-x64-musl');
//! expect(sentence.lines).toContain('the toolchain lock has no artifact for github:example/tool on linux-x64-musl.');
//! expect(sentence.text).not.toContain('on a machine that resolves it');
//! expect(sentence.text).not.toContain('add the platform to the plan');
//! expect(sentence.text.match(/chromapm update /g)).toHaveLength(1);
//! ```

use std::fs;
use std::path::PathBuf;

use crate::a_machine_with_both_scopes_installed::Machine;
use chromapm::a_path_in_a_printed_line::shown_in_a_sentence;
use chromapm::toolchain::error::ToolchainError;
use chromapm::toolchain::install_support::artifact_for_host;
use chromapm::toolchain::layout::current_platform_id;
use chromapm::toolchain::lock::{
    ParsedLock,
    parse_lock,
};
use chromapm::toolchain::model::LockedTool;
use chromapm::toolchain::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    global_scope,
    repo_scope,
};
use chromapm::toolchain::update_resolve::PLATFORMS;

/// The tool the fixture's lock holds:
/// a release downloaded as an archive,
/// the route that reads an artifact row.
const TOOL_ID: &str = "github:example/tool";

/// The request the fixture's plan holds for that tool.
const REQUEST: &str = "github:example/tool@1.2.3";

/// The scope word a machine-wide command carries after its verb.
const GLOBAL_WORD: &str = "-g";

/// The mutating verb whose named form gives one platform a row once the plan names a release that carries one.
const UPDATE_VERB: &str = "update";

/// What:
/// A lock whose release names a glibc build for each CPU and no `musl` build,
/// so the two `musl` keys are absent and every other platform id is absent too.
/// Why:
/// That is the state the refusal is for:
/// a `musl` platform the lock records and answers no row for,
/// and a platform the lock never records,
/// both reached from one tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCK = {schemaVersion: 1, tools: {'github:example/tool': {request: 'github:example/tool@1.2.3', ...}}};
/// ```
const LOCK: &str = r#"{"schemaVersion":1,"tools":{"github:example/tool":{"request":"github:example/tool@1.2.3","version":"1.2.3","route":"archive","bins":["tool"],"env":{},"options":{},"artifacts":{"linux-arm64":{"url":"https://example.invalid/tool-1.2.3-linux-arm64.tar.gz","sha256":"17d46d4991b2edd5e445342a72ba0cb7cf09e4849b5e98c16408ce11e05c7388"},"linux-x64":{"url":"https://example.invalid/tool-1.2.3-linux-x64.tar.gz","sha256":"2cc29203eb8483cf10595a15013d5b2e6305a1472b38c933ef0cbaaa27989735"}}}}}"#;

/// What:
/// A lock whose release names a `musl` build for each CPU and no glibc build,
/// so the two glibc keys are absent and every other platform id is absent too.
/// Why:
/// The state the third control needs is a platform the lock records,
/// whose id does not end in `-musl`,
/// and which holds no row:
/// a lock of only `musl` rows has it for both `linux-arm64` and `linux-x64`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCK_WITH_MUSL_ROWS_ONLY = {schemaVersion: 1, tools: {'github:example/tool': {..., artifacts: {'linux-arm64-musl': ..., 'linux-x64-musl': ...}}}};
/// ```
const LOCK_WITH_MUSL_ROWS_ONLY: &str = r#"{"schemaVersion":1,"tools":{"github:example/tool":{"request":"github:example/tool@1.2.3","version":"1.2.3","route":"archive","bins":["tool"],"env":{},"options":{},"artifacts":{"linux-arm64-musl":{"url":"https://example.invalid/tool-1.2.3-linux-arm64-musl.tar.gz","sha256":"17d46d4991b2edd5e445342a72ba0cb7cf09e4849b5e98c16408ce11e05c7388"},"linux-x64-musl":{"url":"https://example.invalid/tool-1.2.3-linux-x64-musl.tar.gz","sha256":"2cc29203eb8483cf10595a15013d5b2e6305a1472b38c933ef0cbaaa27989735"}}}}}"#;

/// The refusal as the text form a sentence holds,
/// which is the parts joined by line ends.
fn message(error: &ToolchainError) -> String {
    return error.text();
}

/// What:
/// The one tool of a lock text,
/// parsed as a checkout's lock.
/// Why:
/// Each control below reads a different lock,
/// and the tool is the only part of it they use,
/// so one helper takes the text and answers the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOneTool(lockText: string): LockedTool
/// ```
fn the_one_tool(lock_text: &str) -> LockedTool {
    let parsed: ParsedLock = parse_lock(ScopeKind::Repo, lock_text, "the control's lock")
        .expect("the control's lock parses");
    return parsed
        .lock
        .tools
        .first()
        .expect("the lock holds the one tool the control reads")
        .clone();
}

/// What:
/// Asserts the part every state of this refusal shares:
/// it names the tool and the platform,
/// it names the four platform ids a lock records,
/// it says the answer is read from the release and not from the host,
/// it names the step that reads no artifact row,
/// and it offers neither of the two clauses that could not settle the state.
/// Why:
/// Those are the whole defect the control is for,
/// and each state below adds only what is true of its own platform,
/// so one helper keeps both states' assertions in one place.
fn assert_the_shared_parts(
    sentence: &str,
    platform: &str,
) {
    assert!(
        sentence.contains(&format!(
            "the toolchain lock has no artifact for {TOOL_ID} on {platform}."
        )),
        "the refusal names the tool and the platform: {sentence}"
    );
    for recorded in [
        "linux-arm64",
        "linux-arm64-musl",
        "linux-x64",
        "linux-x64-musl",
        "macos-arm64",
    ] {
        assert!(
            sentence.contains(recorded),
            "the refusal names the platform id {recorded} that a lock records: {sentence}"
        );
    }
    assert!(
        sentence.contains("never from the host the resolution runs on"),
        "the refusal says which answer is not the host's: {sentence}"
    );
    // What: the glob clause, in the words the sentence prints after this round: what a glob can do and what it cannot.
    // Why: the sentence said a glob was no help, while a glob that names a GPU build is the only way to ask for one and
    //  a pattern of the person's own that matches nothing is the state a loosened pattern settles (M-3).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(sentence).toContain("`options.asset` narrows the names the chooser may pick from");
    // expect(sentence).toContain("it can let a GPU build's name through");
    // expect(sentence).toContain("cannot give this platform a name the release does not carry");
    // ```
    assert!(
        sentence.contains("`options.asset` narrows the names the chooser may pick from"),
        "the refusal names what the asset glob narrows: {sentence}"
    );
    // What: the arms differ here, so only the first clause is shared.
    // Why: a platform no lock records is answered by no name at all, and that arm says so instead of promising a GPU
    //  build (point 2 of the resumed round).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (LINUX_PLATFORMS.includes(platform)) expect(sentence).toContain("it can let a GPU build's name through");
    // else expect(sentence).toContain(`and no name it matches gives ${platform} a row`);
    // ```
    if PLATFORMS.contains(&platform) {
        assert!(
            sentence.contains("it can let a GPU build's name through"),
            "the refusal says a glob can let a GPU build through on a recorded platform: {sentence}"
        );
        assert!(
            sentence.contains("cannot give this platform a name the release does not carry"),
            "the refusal says a glob adds no name: {sentence}"
        );
    } else {
        assert!(
            sentence.contains(&format!("and no name it matches gives {platform} a row")),
            "the refusal says no name gives this platform a row: {sentence}"
        );
        assert!(
            !sentence.contains("it can let a GPU build's name through"),
            "the refusal promises no GPU build on a platform no lock records: {sentence}"
        );
    }
    // What: the plan edit that ends the refusal, on this entry, with both fields.
    // Why: an entry whose `request` moved while its `route` stayed `archive` is the edit that leaves the entry refused
    //  on every later run (M-2's second part).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(sentence).toContain("set its `request` and its `route` together");
    // expect(sentence).toContain(`then run \`chromapm install\``);
    // ```
    assert!(
        sentence.contains("set its `request` and its `route` together"),
        "the refusal names the two fields one edit sets: {sentence}"
    );
    assert!(
        sentence.contains("then run `chromapm install`"),
        "the refusal prints the install the edit is followed by: {sentence}"
    );
    // What: what does not end the refusal, and the reason the placement of a program elsewhere cannot.
    // Why: `install` skips a tool by its `os` filter alone and reads this tool's own version directory, so a program a
    //  package manager placed is invisible to it (M-2's first part).
    assert!(
        sentence.contains("A program placed by its own installer or by the system package manager"),
        "the refusal says a placement elsewhere does not end it: {sentence}"
    );
    assert!(
        sentence.contains("leaves it refused on every later run"),
        "the refusal says such a placement leaves the entry refused: {sentence}"
    );
    assert!(
        !sentence.contains("on a machine that resolves it"),
        "the refusal names no update on another machine: {sentence}"
    );
    assert!(
        !sentence.contains("add the platform to the plan"),
        "the refusal names no addition to the plan's platforms: {sentence}"
    );
    assert!(
        !sentence.contains(&format!(" {GLOBAL_WORD}")),
        "a checkout's refusal carries no scope word: {sentence}"
    );
}

/// What:
/// A scope of the kind asked for,
/// in a fixture home,
/// so the sentence is built for the plan file a run of that scope reads.
/// Why:
/// The version step names the plan file it edits,
/// so the sentence needs a scope and not only its kind,
/// and nothing here may read the real `~/.config` or `~/.local`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScope(kind: ScopeKind): Scope
/// ```
fn a_scope(kind: ScopeKind) -> (tempfile::TempDir, Scope) {
    let directory: tempfile::TempDir =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
    let home: PathBuf = directory.path().join("home");
    let root: PathBuf = directory.path().join("work");
    fs::create_dir_all(&home).expect("make the home");
    fs::create_dir_all(&root).expect("make the worktree");
    let env: EnvMap = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope: Scope = match kind {
        ScopeKind::Repo => repo_scope(&root, &env).expect("the checkout's scope"),
        ScopeKind::Global => global_scope(&env).expect("the machine-wide scope"),
    };
    return (directory, scope);
}

/// What:
/// The kinds of name the chooser drops,
/// in one clause,
/// spelled from the chooser's own tables.
/// Why:
/// The rule line the sentence prints names them,
/// and a list written twice in two files would drift from the chooser it describes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KINDS = theKindsOfNamesTheChooserDrops();
/// ```
fn the_kinds() -> String {
    return chromapm::toolchain::update_github_assets::the_kinds_of_names_the_chooser_drops();
}

#[test]
fn a_musl_platform_with_no_row_is_told_the_state_and_a_step_that_works() {
    let tool: LockedTool = the_one_tool(LOCK);
    let (_repo_home, repo_scope) = a_scope(ScopeKind::Repo);
    let (_global_home, global_scope) = a_scope(ScopeKind::Global);
    let repo: String = message(
        &artifact_for_host(
            &repo_scope,
            std::slice::from_ref(&tool),
            &tool,
            "linux-x64-musl",
        )
        .expect_err("the release names no musl build, so the lock holds no musl row"),
    );
    assert_the_shared_parts(&repo, "linux-x64-musl");
    // What: the whole `-musl` line, from its first clause to the platform it answers, in the words the source prints.
    // Why: a control that read a fragment would pass on a sentence that lost the clause around it, which is how the
    //  previous wording of this line went unpinned (L-3).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(repo).toContain(`The lock records a downloaded tool for the four Linux platforms only (${LINUX_PLATFORMS.join(', ')}), and a \`-musl\` platform takes an asset only when its name says Linux, this CPU and \`musl\`, so the lock holds no row for linux-x64-musl.`);
    // ```
    let the_line: String = format!(
        "The lock records a downloaded tool for the four Linux platforms and macOS arm64 only ({}), and a `-musl` \
         platform takes an asset only when its name says Linux, this CPU and `musl`, so the lock holds no row for \
         linux-x64-musl.",
        PLATFORMS.join(", ")
    );
    assert!(
        repo.contains(&the_line),
        "the refusal says the whole rule that left this platform's row out, in its own line: {repo}"
    );
    // What: the kinds of name the chooser drops, which the CPU and `musl` clauses alone do not cover.
    // Why: a name that says Linux and this CPU is still dropped when it says it is a source bundle or a debug build, so
    //  a rule line naming only the CPU leaves the cause unsaid (L-1).
    assert!(
        repo.contains(&format!(
            "A name is also dropped when it is {}, when it says another operating system or CPU, and, unless an \
             `options.asset` pattern matches it, when it says a GPU build.",
            the_kinds()
        )),
        "the refusal names the kinds of name the chooser drops: {repo}"
    );
    assert!(
        repo.contains("name a version whose release carries a build this platform can take"),
        "the refusal names the version a release has to carry: {repo}"
    );
    assert!(
        repo.contains(&format!("today it reads `{REQUEST}`")),
        "the refusal quotes the plan request whose version the step changes: {repo}"
    );
    assert!(
        repo.contains(&shown_in_a_sentence(&repo_scope.plan_file)),
        "the version step names the plan file it edits: {repo}"
    );
    let named_update: String = format!("chromapm {UPDATE_VERB} {TOOL_ID}");
    assert!(
        repo.contains(&named_update),
        "the refusal prints the named update of this run's own scope: {repo}"
    );
    assert_eq!(
        repo.matches(&format!("chromapm {UPDATE_VERB}")).count(),
        2,
        "the refusal names the update twice: once with no plan edit and once after the version is written: {repo}"
    );
    let global: String = message(
        &artifact_for_host(
            &global_scope,
            std::slice::from_ref(&tool),
            &tool,
            "linux-x64-musl",
        )
        .expect_err("the release names no musl build, so the lock holds no musl row"),
    );
    assert!(
        global.contains(&format!("chromapm {UPDATE_VERB} {GLOBAL_WORD} {TOOL_ID}")),
        "the machine-wide refusal prints the scope word after the verb: {global}"
    );
    assert!(
        global.contains(&format!("chromapm {UPDATE_VERB} {GLOBAL_WORD} {TOOL_ID}")),
        "the machine-wide refusal prints the scope word after the verb: {global}"
    );
    assert!(
        global.contains(&format!("`chromapm install {GLOBAL_WORD}`")),
        "the machine-wide refusal prints the install of its own scope: {global}"
    );
    assert!(
        !global.contains(&shown_in_a_sentence(&repo_scope.plan_file)),
        "the machine-wide refusal names its own plan file and not a checkout's: {global}"
    );
}

#[test]
fn a_platform_the_lock_never_records_is_told_no_version_gives_it_a_row() {
    let tool: LockedTool = the_one_tool(LOCK);
    let (_home, scope) = a_scope(ScopeKind::Repo);
    let repo: String = message(
        &artifact_for_host(&scope, std::slice::from_ref(&tool), &tool, "windows-x64")
            .expect_err("a lock records the four Linux platforms and macOS arm64 only"),
    );
    assert_the_shared_parts(&repo, "windows-x64");
    assert!(
        repo.contains("so it can hold no row for windows-x64 whatever a release names"),
        "the refusal says no release gives a platform a lock never records a row: {repo}"
    );
    assert!(
        !repo.contains("name a version whose release carries"),
        "the refusal offers no version for a platform no release can give a row: {repo}"
    );
    assert!(
        !repo.contains(&format!("chromapm {UPDATE_VERB}")),
        "the refusal prints no update where no update can settle the state: {repo}"
    );
    // What: the chooser's dropped names, which are a rule about a release and not about this state.
    // Why: a platform no lock records gets no row whatever an asset is called, so that rule is not its cause.
    assert!(
        !repo.contains("is dropped from the candidates"),
        "the refusal says no rule about a name's words to a platform no lock records: {repo}"
    );
    let (_global_home, global_scope) = a_scope(ScopeKind::Global);
    let global: String = message(
        &artifact_for_host(
            &global_scope,
            std::slice::from_ref(&tool),
            &tool,
            "windows-x64",
        )
        .expect_err("a lock records the four Linux platforms and macOS arm64 only"),
    );
    // What: every scoped command this arm prints is the add form, which is a command reported as one that ends
    //  nothing rather than a repair.
    // Why: this arm prints no update and no install of the run's own scope, and a scope word anywhere else would be a
    //  command a person pastes into a state it cannot change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of global.split('\n')) if (line.includes(' -g')) expect(line).toContain('chromapm install -g <request>');
    // ```
    for line in global.lines() {
        if !line.contains(&format!(" {GLOBAL_WORD}")) {
            continue;
        }
        assert!(
            line.contains(&format!("`chromapm install {GLOBAL_WORD}")),
            "every scoped command a platform no lock records is told is an install of the run's own scope: {line}"
        );
    }
    assert!(
        !global.contains(&format!("{UPDATE_VERB} {GLOBAL_WORD}")),
        "the refusal prints no update of the run's own scope where no update can settle the state: {global}"
    );
}

/// What:
/// The control that the built program prints this refusal,
/// with its steps,
/// from a real `install --global` in a disposable home:
/// a lock whose one tool holds a row for a platform this machine is not,
/// so the run meets exactly the state the sentence is for.
/// Why:
/// The unit controls above read the sentence the function builds,
/// and a sentence a person meets comes out of a run:
/// the report of `install` carries it,
/// the exit status says the run failed,
/// and the step it prints has to be the one that run's own scope needs.
/// Nothing here reads or writes the real `~/.config`,
/// `~/.local` or `~/.cargo`;
/// the machine is `a_machine_with_both_scopes_installed`,
/// and the lock is written through its own renderer,
/// so the digest `install` refuses a hand-written file for is the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const machine = Machine.new();
/// machine.writeGlobalPlanText(planFor('github:example/tool@1.2.3'));
/// machine.writeAGlobalLockWith(rowWithAPlatformThisMachineIsNot());
/// const run = machine.installGlobal();
/// expect(run.status.code).toBe(1);
/// expect(run.stdout).toContain('chromapm install: github:example/tool failed:');
/// expect(run.stdout).toContain(`chromapm update -g github:example/tool`);
/// ```
#[test]
fn the_built_program_prints_the_refusal_and_its_step_from_a_real_install() {
    let machine = Machine::new();
    let host: String = current_platform_id();
    // What: a platform id a lock records that is not this machine's, so the row below leaves the host without one.
    // Why: the state the refusal is for is one the running machine meets, and a test that hardcoded `linux-x64` would
    //  pass on no other CPU; the four ids are read from the table the lock is written from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elsewhere = LINUX_PLATFORMS.find((one) => one !== host);
    // ```
    let elsewhere: &str = PLATFORMS
        .iter()
        .find(|one| return **one != host)
        .expect("five platform ids, one of them this machine's");
    // What: the machine-global plan, one archive tool pinned to a version, so the install resolves nothing over the
    //  network: an exact request the lock already holds is kept as it is.
    // Why: the control is about the refusal, and a lookup would need a repository this test cannot reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // machine.writeGlobalPlanText(JSON.stringify({schemaVersion: 1, tools: {[TOOL_ID]: {request: REQUEST, route: 'archive', bins: ['tool']}}}));
    // ```
    machine.write_global_plan_text(&format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{TOOL_ID}\": {{\n      \"request\": \"{REQUEST}\",\n      \"route\": \"archive\",\n      \"bins\": [\"tool\"]\n    }}\n  }}\n}}\n"
    ));
    // What: the lock row of that tool, holding one artifact for a platform this machine is not.
    // Why: that is the whole state: the entry has rows, and the host's platform is not among them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // machine.writeAGlobalLockWith(`"${TOOL_ID}":{"request":"${REQUEST}","version":"1.2.3","route":"archive","bins":["tool"],"env":{},"options":{},"artifacts":{"${elsewhere}":{"url":"...","sha256":"..."}}}`);
    // ```
    machine.write_a_global_lock_with(&format!(
        "\"{TOOL_ID}\":{{\"request\":\"{REQUEST}\",\"version\":\"1.2.3\",\"route\":\"archive\",\"bins\":[\"tool\"],\"env\":{{}},\"options\":{{}},\"artifacts\":{{\"{elsewhere}\":{{\"url\":\"https://example.invalid/tool-1.2.3-{elsewhere}.tar.gz\",\"sha256\":\"17d46d4991b2edd5e445342a72ba0cb7cf09e4849b5e98c16408ce11e05c7388\"}}}}}}"
    ));
    let run: std::process::Output = machine.install_global();
    let printed: String = crate::text(&run.stdout);
    let complained: String = crate::text(&run.stderr);
    assert_eq!(
        run.status.code(),
        Some(1),
        "an install whose tool has no row for this machine fails:\n{printed}\n{complained}"
    );
    let refusal: String = format!(
        "chromapm install: {TOOL_ID} failed: the toolchain lock has no artifact for {TOOL_ID} on {host}."
    );
    assert!(
        printed.contains(&refusal),
        "the report of the run names the tool, the platform and the state: {printed}\n{complained}"
    );
    assert!(
        printed.contains(&format!("chromapm {UPDATE_VERB} {GLOBAL_WORD} {TOOL_ID}")),
        "the report prints the machine-wide update of this row: {printed}"
    );
    assert!(
        printed.contains(&format!("today it reads `{REQUEST}`")),
        "the report quotes the request the plan holds: {printed}"
    );
    // What: the plan edit, in the words the sentence prints after this round, and no placement of a program elsewhere.
    // Why: a program a package manager placed is invisible to a later `install`, so the report may not offer it (M-2).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(printed).toContain('set its `request` and its `route` together');
    // expect(printed).not.toContain('by a step that reads no artifact row');
    // ```
    assert!(
        printed.contains("set its `request` and its `route` together"),
        "the report names the plan edit that ends this entry's refusal: {printed}"
    );
    assert!(
        !printed.contains("by a step that reads no artifact row"),
        "the report offers no placement outside the toolchain as a step: {printed}"
    );
    assert!(
        !printed.contains("on a machine that resolves it"),
        "the report names no update on another machine: {printed}"
    );
    assert!(
        !printed.contains("add the platform to the plan"),
        "the report names no addition to the plan's platforms: {printed}"
    );
}

/// What:
/// The control that pins the words of the refusal's line for a platform the lock records
/// whose id does not end in `-musl` and which holds no row:
/// its row "needs an asset whose name says this CPU".
/// Why:
/// That line is a sentence this round wrote,
/// and no other control read its words:
/// the `musl` line and the line for a platform the lock never records are pinned,
/// and a plant in this one would otherwise pass every control of the crate
/// (`git grep 'says this CPU'` finds the source file alone).
/// The lock it reads holds only the two `musl` rows,
/// so `linux-arm64` is recorded and has none,
/// which is the state this arm of the sentence is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = artifactForHost(ScopeKind.Repo, theOneTool(LOCK_WITH_MUSL_ROWS_ONLY), 'linux-arm64');
/// expect(sentence.text).toContain("and this platform's row needs an asset whose name says this CPU, so the lock holds no row for linux-arm64.");
/// expect(sentence.text).toContain('Name a version whose release carries a build this platform can take');
/// ```
#[test]
fn a_recorded_platform_that_does_not_end_in_musl_is_told_its_row_needs_a_build_for_this_cpu() {
    let tool: LockedTool = the_one_tool(LOCK_WITH_MUSL_ROWS_ONLY);
    let (_home, scope) = a_scope(ScopeKind::Repo);
    let repo: String = message(
        &artifact_for_host(&scope, std::slice::from_ref(&tool), &tool, "linux-arm64")
            .expect_err("the lock holds musl rows only, so linux-arm64 has none"),
    );
    assert_the_shared_parts(&repo, "linux-arm64");
    // What: the whole line this control exists for, in the words the source prints, from "and" to the platform.
    // Why: a control that read a fragment would pass on a sentence that lost the clause around it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(repo).toContain("and this platform's row needs an asset whose name says Linux and this CPU, so the lock holds no row for linux-arm64.");
    // ```
    let the_line: &str = "and this platform's row needs an asset whose name says Linux and this CPU, so the lock holds \
                          no row for linux-arm64.";
    assert!(
        repo.contains(the_line),
        "the refusal says a recorded platform's row needs a build for this CPU: {repo}"
    );
    // What: the `musl` clause and the never-recorded line, which belong to the other two arms of this sentence.
    // Why: one arm's words standing in another arm means the sentence says the wrong rule for the platform it met.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(repo).not.toContain('gets a row only when an asset');
    // expect(repo).not.toContain('whatever a release names');
    // ```
    assert!(
        !repo.contains("takes an asset only when its name says Linux, this CPU and `musl`"),
        "the refusal does not say the musl rule to a platform the lock records that is not musl: {repo}"
    );
    assert!(
        !repo.contains("whatever a release names"),
        "the refusal does not say the never-recorded rule to a recorded platform: {repo}"
    );
    // What: the version step, which this arm of the sentence names and the never-recorded arm does not.
    // Why: this is the whole difference between the two arms, so the arms are held apart by their steps as well as their rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(repo).toContain('Name a version whose release carries a build this platform can take');
    // ```
    assert!(
        repo.contains("name a version whose release carries a build this platform can take"),
        "a recorded platform with no row is told the version step: {repo}"
    );
}

/// The macOS arm64 arm of the refusal names its own asset rule and the version step.
#[test]
fn a_recorded_macos_arm64_platform_with_no_row_is_told_its_row_needs_a_macos_arm64_build() {
    let tool: LockedTool = the_one_tool(LOCK);
    let (_home, scope) = a_scope(ScopeKind::Repo);
    let repo: String = message(
        &artifact_for_host(&scope, std::slice::from_ref(&tool), &tool, "macos-arm64")
            .expect_err("the lock holds Linux rows only, so macos-arm64 has none"),
    );
    assert_the_shared_parts(&repo, "macos-arm64");
    assert!(
        repo.contains(
            "and this platform's row needs an asset whose name says macOS and arm64, so the lock holds no row for macos-arm64."
        ),
        "the refusal names the macOS arm64 asset rule: {repo}"
    );
    assert!(
        repo.contains("name a version whose release carries a build this platform can take"),
        "a recorded macOS platform with no row is told the version step: {repo}"
    );
}
