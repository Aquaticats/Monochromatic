//! What:
//! The control that the refusal a lock with no row for this platform prints names the state it met
//! and a step that settles it on the machine that reads it,
//! both for a `musl` platform a lock records and for a platform a lock never records.
//! Why:
//! The sentence this control holds printed two ways forward and neither of them could work:
//! `run \`mpm-shadow update\` on a machine that resolves it,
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
//! expect(sentence.text.match(/mpm-shadow update /g)).toHaveLength(1);
//! ```

use crate::a_machine_with_both_scopes_installed::Machine;
use mpm_shadow::toolchain::error::ToolchainError;
use mpm_shadow::toolchain::install_support::artifact_for_host;
use mpm_shadow::toolchain::layout::current_platform_id;
use mpm_shadow::toolchain::lock::{
    ParsedLock,
    parse_lock,
};
use mpm_shadow::toolchain::model::LockedTool;
use mpm_shadow::toolchain::scope::ScopeKind;
use mpm_shadow::toolchain::update_resolve::LINUX_PLATFORMS;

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
    assert!(
        sentence.contains("`options.asset` only narrows the names the chooser may pick from"),
        "the refusal says the asset glob cannot add a name: {sentence}"
    );
    assert!(
        sentence.contains("the program's own installer, the system package manager"),
        "the refusal names a step that reads no artifact row: {sentence}"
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

#[test]
fn a_musl_platform_with_no_row_is_told_the_state_and_a_step_that_works() {
    let tool: LockedTool = the_one_tool(LOCK);
    let repo: String = message(
        &artifact_for_host(ScopeKind::Repo, &tool, "linux-x64-musl")
            .expect_err("the release names no musl build, so the lock holds no musl row"),
    );
    assert_the_shared_parts(&repo, "linux-x64-musl");
    assert!(
        repo.contains("a `-musl` platform gets a row only when an asset's name says `musl`"),
        "the refusal names the rule that left this platform's row out: {repo}"
    );
    assert!(
        repo.contains("Name a version whose release carries a build this platform can take"),
        "the refusal names the version a release has to carry: {repo}"
    );
    assert!(
        repo.contains(&format!("today it reads `{REQUEST}`")),
        "the refusal quotes the plan request whose version the step changes: {repo}"
    );
    let named_update: String = format!("mpm-shadow {UPDATE_VERB} {TOOL_ID}");
    assert!(
        repo.contains(&named_update),
        "the refusal prints the named update of this run's own scope: {repo}"
    );
    assert_eq!(
        repo.matches(&format!("mpm-shadow {UPDATE_VERB}")).count(),
        1,
        "the refusal names no other run of the update verb: {repo}"
    );
    let global: String = message(
        &artifact_for_host(ScopeKind::Global, &tool, "linux-x64-musl")
            .expect_err("the release names no musl build, so the lock holds no musl row"),
    );
    assert!(
        global.contains(&format!("mpm-shadow {UPDATE_VERB} {GLOBAL_WORD} {TOOL_ID}")),
        "the machine-wide refusal prints the scope word after the verb: {global}"
    );
}

#[test]
fn a_platform_the_lock_never_records_is_told_no_version_gives_it_a_row() {
    let tool: LockedTool = the_one_tool(LOCK);
    let repo: String = message(
        &artifact_for_host(ScopeKind::Repo, &tool, "macos-arm64")
            .expect_err("a lock records the four Linux platforms only"),
    );
    assert_the_shared_parts(&repo, "macos-arm64");
    assert!(
        repo.contains("so it can hold no row for macos-arm64 whatever a release names"),
        "the refusal says no release gives a platform a lock never records a row: {repo}"
    );
    assert!(
        !repo.contains("Name a version whose release carries"),
        "the refusal offers no version for a platform no release can give a row: {repo}"
    );
    assert!(
        !repo.contains(&format!("mpm-shadow {UPDATE_VERB}")),
        "the refusal prints no update where no update can settle the state: {repo}"
    );
    let global: String = message(
        &artifact_for_host(ScopeKind::Global, &tool, "macos-arm64")
            .expect_err("a lock records the four Linux platforms only"),
    );
    assert!(
        !global.contains(&format!(" {GLOBAL_WORD}")),
        "a refusal that prints no command carries no scope word either: {global}"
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
/// expect(run.stdout).toContain('toolchain install: github:example/tool failed:');
/// expect(run.stdout).toContain(`mpm-shadow update -g github:example/tool`);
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
    let elsewhere: &str = LINUX_PLATFORMS
        .iter()
        .find(|one| return **one != host)
        .expect("four platform ids, one of them this machine's");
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
        "toolchain install: {TOOL_ID} failed: the toolchain lock has no artifact for {TOOL_ID} on {host}."
    );
    assert!(
        printed.contains(&refusal),
        "the report of the run names the tool, the platform and the state: {printed}\n{complained}"
    );
    assert!(
        printed.contains(&format!("mpm-shadow {UPDATE_VERB} {GLOBAL_WORD} {TOOL_ID}")),
        "the report prints the machine-wide update of this row: {printed}"
    );
    assert!(
        printed.contains(&format!("today it reads `{REQUEST}`")),
        "the report quotes the request the plan holds: {printed}"
    );
    assert!(
        printed.contains("the program's own installer, the system package manager"),
        "the report names the step that reads no artifact row: {printed}"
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
    let repo: String = message(
        &artifact_for_host(ScopeKind::Repo, &tool, "linux-arm64")
            .expect_err("the lock holds musl rows only, so linux-arm64 has none"),
    );
    assert_the_shared_parts(&repo, "linux-arm64");
    // What: the whole line this control exists for, in the words the source prints, from "and" to the platform.
    // Why: a control that read a fragment would pass on a sentence that lost the clause around it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(repo).toContain("and this platform's row needs an asset whose name says this CPU, so the lock holds no row for linux-arm64.");
    // ```
    let the_line: &str = "and this platform's row needs an asset whose name says this CPU, so the lock holds no row for \
                          linux-arm64.";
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
        !repo.contains("gets a row only when an asset's name says `musl`"),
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
        repo.contains("Name a version whose release carries a build this platform can take"),
        "a recorded platform with no row is told the version step: {repo}"
    );
}
