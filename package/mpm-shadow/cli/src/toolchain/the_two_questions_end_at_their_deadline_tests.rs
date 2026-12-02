//! What:
//! What a question this command ended at its deadline does to each place that reads one of the two read-only `rustup` answers:
//! `list`,
//! `install`,
//! the farm links,
//! the Rust parts reconciler,
//! and the manager's listing a removal asks for.
//! Why:
//! The owner's answer of 2026-11-30 gives `rustup which --toolchain <channel> rustc` and `rustup component list --installed --toolchain <channel>` a deadline,
//! and the state it creates must never read as an answer:
//! a question nobody answered says nothing about whether a toolchain is installed or which parts it holds,
//! so each place below fails or keeps everything instead of installing,
//! removing or writing down a state.
//! Every stand-in here is the recording fake,
//! which answers a question as this command ending it,
//! and no real `rustup` is started.
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a which question ended at its deadline is not an absent toolchain', () => { ... });
//! ```

use std::time::Duration;

use super::context::Context;
use super::error::ToolchainError;
use super::exposure::rebuild_exposure;
use super::fakes::Rig;
use super::install_rust_android::{
    missing_rust_parts,
    reconcile_rust_parts,
};
use super::lock::Lock;
use super::manager_installs::{
    Entry,
    Manager,
    ManagerAnswer,
    ask_the_manager,
};
use super::model::{
    LockedTool,
    Route,
};
use super::observe::observe_tool;
use super::runner::{
    A_WAIT_LONGER_THAN_ORDINARY,
    RunRequest,
    THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
    THE_SLOWEST_HONEST_ANSWER_MEASURED,
};
use super::status_cmd::run_status;
use super::sync::sync_tools;

/// The channel the sample lock pins for its `rust` row,
/// which is the argument every question below carries.
const THE_CHANNEL: &str = "nightly-2026-10-30";

/// The line the fake matches the first question by.
const THE_WHICH_QUESTION: &str = "rustup which --toolchain nightly-2026-10-30 rustc";

/// The line the fake matches the second question by.
const THE_PARTS_QUESTION: &str = "rustup component list --installed --toolchain nightly-2026-10-30";

/// What:
/// The wait this control says the question lasted.
/// Why:
/// A control meets the state without starting a `rustup` that never answers or sleeping for the shipped bound;
/// the figure is one a clock would have given on a machine far slower than this one.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WAIT_THIS_CONTROL_SAYS = 4_000;
/// ```
const THE_WAIT_THIS_CONTROL_SAYS: Duration = Duration::from_millis(4000);

/// The rig's `rust` row.
fn the_rust_tool(rig: &Rig) -> LockedTool {
    return rig.tool("rust");
}

/// What:
/// Whether a failure message says the toolchain's parts could not be read,
/// names the question that was asked and the wait,
/// and keeps itself apart from an answer that the toolchain holds nothing.
/// Why:
/// Those four facts are what a person needs to judge the failure,
/// and a control that checked only for a non-empty message would pass for a sentence that reads as an answer.
/// In TS you'd write (pseudocode):
/// ```ts
/// function saysThePartsCouldNotBeRead(message: string, question: string): boolean
/// ```
fn says_the_parts_could_not_be_read(
    message: &str,
    question: &str,
) -> bool {
    return message.contains(&format!("`{question}`"))
        && message.contains("the toolchain's parts could not be read")
        && message.contains("not an answer that the toolchain holds nothing")
        && message.contains(&format!(
            "{:.1} s",
            THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS.as_secs_f64()
        ));
}

// region The two questions carry the deadline,
// and nothing else does

/// What:
/// The two read-only questions carry the deadline,
/// and the requests for an installer,
/// a rustup listing that installs nothing,
/// and pnpm carry none.
/// Why:
/// The owner's answer gives a deadline to those two questions alone;
/// a deadline on a request whose answer this command has no way to report as unreadable would end a download or a compile and report it as a failure of the wrong kind.
#[test]
fn the_two_questions_carry_the_deadline_and_no_other_request_does() {
    let rig = Rig::new();
    let ctx: Context = rig.context();
    assert_eq!(
        ctx.the_toolchain_a_channel_names(THE_CHANNEL).deadline,
        Some(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS),
        "the first read-only question ends at the deadline"
    );
    assert_eq!(
        ctx.the_parts_the_toolchain_holds(THE_CHANNEL).deadline,
        Some(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS),
        "the second read-only question ends at the deadline"
    );
    let requests_without_a_deadline: Vec<(&str, RunRequest)> = vec![
        (
            "a rustup listing that installs nothing",
            ctx.rustup_query(&["toolchain", "list"]),
        ),
        (
            "an installer",
            ctx.request("rustup", &["component", "add", "clippy"]),
        ),
        (
            "a pnpm request",
            ctx.pnpm_request("pnpm", &["add", "--global", "wrangler@1.0.0"]),
        ),
    ];
    for (what, request) in requests_without_a_deadline {
        assert_eq!(
            request.deadline,
            None,
            "{what} is waited for however long it needs: {}",
            request.line()
        );
    }
}

/// What:
/// The shipped deadline is the one the measurement supports:
/// a whole number of the slowest honest answer that round measured,
/// below the bound at which the wait line would print,
/// and far above what any of those answers took.
/// Why:
/// The bound is a shipped limit,
/// so it has to rest on a figure rather than on a round number (`AGENTS.md` rule `LQM`);
/// a deadline at or above the wait line's bound would print a line saying no deadline ends a wait that has one.
#[test]
fn the_shipped_deadline_rests_on_the_measured_slowest_honest_answer() {
    const TEN_TIMES: u32 = 10;
    assert_eq!(
        THE_SLOWEST_HONEST_ANSWER_MEASURED,
        Duration::from_micros(34_559),
        "the slowest of the 1,200 answers the measurement took"
    );
    assert_eq!(
        THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
        Duration::from_millis(500),
        "the deadline the record and the README promise"
    );
    assert!(
        THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS >= THE_SLOWEST_HONEST_ANSWER_MEASURED * TEN_TIMES,
        "the deadline is at least ten times the slowest honest answer measured: {:?}",
        THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS
    );
    assert!(
        THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS < A_WAIT_LONGER_THAN_ORDINARY,
        "an ended question never reaches the line that says no deadline ends a wait"
    );
}

// endregion

// region The first question:
// which toolchain a channel names

/// What:
/// The first question answered by this command ending it is a failure,
/// not the answer that the channel is not installed.
/// Why:
/// `rustup which` exits non-zero both for a channel that is not installed and for a settings file it cannot read,
/// so a caller that read the ended question as the first would install the toolchain,
/// or report it absent,
/// on an answer nobody gave.
#[test]
fn a_which_question_ended_at_its_deadline_is_not_an_absent_toolchain() {
    let rig = Rig::new();
    rig.runner
        .answer_at_the_deadline(THE_WHICH_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    let ctx: Context = rig.context();
    let rust: LockedTool = the_rust_tool(&rig);
    let observed: Result<Option<String>, ToolchainError> = observe_tool(&ctx, &rust);
    let error: ToolchainError = match observed {
        Ok(answer) => panic!("an ended question is not the answer {answer:?}"),
        Err(error) => error,
    };
    assert!(
        says_the_parts_could_not_be_read(&error.message, THE_WHICH_QUESTION),
        "{}",
        error.message
    );
    assert_eq!(
        rig.runner.lines(),
        vec![THE_WHICH_QUESTION.to_string()],
        "the question was asked once and nothing else was started"
    );
    assert_eq!(
        rig.runner.calls()[0].deadline,
        Some(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS),
        "the question this place asked is the one that carries the deadline"
    );
}

/// What:
/// A program lookup on a `rustup-toolchain` row reports the ended question as a failure.
/// Why:
/// The lookup returns `None` for a toolchain that is not installed,
/// and a caller reads `None` as "this program is absent";
/// an ended question must not arrive there.
#[test]
fn a_program_lookup_on_a_rustup_row_reports_the_ended_question() {
    let rig = Rig::new();
    rig.runner
        .answer_at_the_deadline(THE_WHICH_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    let ctx: Context = rig.context();
    let found = ctx.find_bin_of("rust", "cargo", &[]);
    let error: ToolchainError = match found {
        Ok(answer) => panic!("an ended question is not the answer {answer:?}"),
        Err(error) => error,
    };
    assert!(
        says_the_parts_could_not_be_read(&error.message, THE_WHICH_QUESTION),
        "{}",
        error.message
    );
}

/// What:
/// `list` fails with the ended question's own sentence instead of printing a tool as absent.
/// Why:
/// A report line reading `observed=(absent)` would state a state nobody observed,
/// and `list` is what a person runs to learn what is installed.
#[test]
fn list_fails_instead_of_reporting_a_toolchain_nobody_could_read() {
    let rig = Rig::new();
    rig.runner
        .answer_at_the_deadline(THE_WHICH_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    let listed = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host);
    let error: ToolchainError = match listed {
        Ok(report) => panic!("`list` printed a report instead: {}", report.text),
        Err(error) => error,
    };
    assert!(
        says_the_parts_could_not_be_read(&error.message, THE_WHICH_QUESTION),
        "{}",
        error.message
    );
    assert_eq!(
        rig.runner.lines(),
        vec![THE_WHICH_QUESTION.to_string()],
        "the observation stopped at the ended question, so nothing else was asked"
    );
}

/// What:
/// `install` installs nothing and starts no `rustup` for a rust row whose parts could not be read,
/// and reports the question's own sentence against that row.
/// Why:
/// An absent observation is what makes the sync run `rustup toolchain install`;
/// a question nobody answered must not stand for it.
#[test]
fn install_starts_no_rustup_for_a_toolchain_whose_parts_could_not_be_read() {
    let rig = Rig::new();
    rig.runner
        .answer_at_the_deadline(THE_WHICH_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    let ctx: Context = rig.context();
    let report = sync_tools(&ctx, None);
    let failed: Vec<(String, String)> = report
        .failed
        .iter()
        .filter(|(id, _)| return id == "rust")
        .cloned()
        .collect();
    assert_eq!(failed.len(), 1, "{:?}", report.failed);
    assert!(
        says_the_parts_could_not_be_read(&failed[0].1, THE_WHICH_QUESTION),
        "{}",
        failed[0].1
    );
    let installs: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.starts_with("rustup toolchain install"))
        .collect();
    assert!(
        installs.is_empty(),
        "no toolchain was installed for the row: {installs:?}"
    );
    let adds: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.contains(" add "))
        .collect();
    assert!(adds.is_empty(), "no part was added: {adds:?}");
    assert!(
        !report.installed.iter().any(|id| return id == "rust"),
        "{:?}",
        report.installed
    );
}

/// What:
/// The farm is given no link for a row whose parts could not be read,
/// and the pass records neither a link nor a missing program.
/// Why:
/// The farm links a `rustup-toolchain` row's programs from the directory the question names;
/// without that answer the pass would search other places and write down programs as missing that it never looked for.
#[test]
fn the_farm_links_nothing_for_a_toolchain_whose_parts_could_not_be_read() {
    let rig = Rig::new();
    rig.runner
        .answer_at_the_deadline(THE_WHICH_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    let ctx: Context = rig.context();
    let rust: LockedTool = the_rust_tool(&rig);
    let outcome = rebuild_exposure(&ctx, &[&rust]);
    let error: ToolchainError = match outcome.error {
        Some(error) => error,
        None => panic!("the pass ended: {:?}", outcome.report),
    };
    assert!(
        says_the_parts_could_not_be_read(&error.message, THE_WHICH_QUESTION),
        "{}",
        error.message
    );
    assert!(
        outcome.report.linked.is_empty(),
        "no link was made: {:?}",
        outcome.report.linked
    );
    assert!(
        outcome.report.missing.is_empty(),
        "no program was written down as missing: {:?}",
        outcome.report.missing
    );
    let linked: Vec<std::path::PathBuf> = std::fs::read_dir(&ctx.scope.exposure_dir)
        .map(|entries| {
            return entries
                .filter_map(|entry| return entry.ok())
                .map(|entry| return entry.path())
                .collect();
        })
        .unwrap_or_default();
    assert!(
        linked.is_empty(),
        "the farm holds nothing on disk either: {linked:?}"
    );
}

// endregion

// region The second question:
// which parts a toolchain holds

/// What:
/// The reconciler adds nothing when the parts question was ended,
/// and reports the question's own sentence.
/// Why:
/// An empty listing is what makes every declared part look missing,
/// so a question nobody answered would install parts into a toolchain whose contents were never read.
#[test]
fn install_adds_nothing_when_the_parts_question_ended() {
    let rig = Rig::new();
    rig.runner
        .answer(THE_WHICH_QUESTION, "/toolchains/x/bin/rustc\n", 0);
    rig.runner
        .answer_at_the_deadline(THE_PARTS_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    let ctx: Context = rig.context();
    let rust: LockedTool = the_rust_tool(&rig);
    let mut added: Vec<String> = Vec::new();
    let reconciled = reconcile_rust_parts(&ctx, &rust, &mut added);
    let error: ToolchainError = match reconciled {
        Ok(()) => panic!("the reconciler added {added:?}"),
        Err(error) => error,
    };
    assert!(
        says_the_parts_could_not_be_read(&error.message, THE_PARTS_QUESTION),
        "{}",
        error.message
    );
    assert!(added.is_empty(), "{added:?}");
    assert_eq!(
        rig.runner.calls()[0].deadline,
        Some(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS),
        "the parts question this place asked is the one that carries the deadline"
    );
    let adds: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.contains(" add "))
        .collect();
    assert!(adds.is_empty(), "no part was added: {adds:?}");
}

/// What:
/// `list` reports a toolchain whose parts question was ended as unreadable,
/// never as a toolchain that lacks the declared parts.
/// Why:
/// The drift line for a missing part names the part;
/// a line that named every declared part as missing would send a person to add parts the toolchain may hold.
#[test]
fn list_does_not_count_a_toolchain_as_holding_no_parts_when_the_parts_question_ended() {
    let rig = Rig::new();
    rig.runner
        .answer(THE_WHICH_QUESTION, "/toolchains/x/bin/rustc\n", 0);
    rig.runner
        .answer_at_the_deadline(THE_PARTS_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host)
        .expect("`list` reports what it could read");
    assert!(
        report.text.contains("could not be read"),
        "the drift line says the parts could not be read: {}",
        report.text
    );
    assert!(
        !report.text.contains("lacks the declared"),
        "no line names a part the toolchain may hold: {}",
        report.text
    );
    assert!(report.drifted, "{}", report.text);
}

/// What:
/// An empty parts listing is still read as a toolchain that holds no parts.
/// Why:
/// The control above has to be able to tell the two states apart:
/// a listing that came back empty is an answer,
/// and only a question that ended is not.
#[test]
fn an_empty_parts_listing_is_an_answer_that_the_toolchain_holds_no_parts() {
    let rig = Rig::new();
    rig.runner
        .answer(THE_WHICH_QUESTION, "/toolchains/x/bin/rustc\n", 0);
    rig.runner.answer(THE_PARTS_QUESTION, "", 0);
    let ctx: Context = rig.context();
    let rust: LockedTool = the_rust_tool(&rig);
    let missing: Vec<String> =
        missing_rust_parts(&ctx, &rust).expect("an empty listing is a listing");
    assert!(
        missing
            .iter()
            .any(|line| return line.contains("lacks the declared")),
        "{missing:?}"
    );
}

// endregion

// region A manager listing a removal asks for

/// What:
/// A removal of a recorded rustup install asks the manager whose listing it reads,
/// and an ended `which` question makes that answer "the manager could not be asked",
/// which is the answer the removal keeps everything for.
/// Why:
/// A manager's program is found through the toolchain when a row still declares it;
/// a question nobody answered must not be replaced by a bare name that `PATH` resolves to something else,
/// and `CannotAsk` is the state nothing is removed on.
#[test]
fn a_removal_asks_the_manager_and_keeps_the_install_when_the_question_ended() {
    let rig = Rig::new();
    rig.runner
        .answer_at_the_deadline(THE_WHICH_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    // What:
    // the sample lock's rows with one more:
    // a `rustup` row,
    // whose id is the program the removal asks for.
    // Why:
    // The removal looks the manager's program up by its own name,
    // and only a row with that id is found through the question.
    // In TS you'd write (pseudocode):
    // ```ts
    // const tools = [...lock.tools, { ...theRustRow, declaration: { ...theRustRow.declaration, id: 'rustup', bins: ['rustup'] } }];
    // ```
    let mut tools: Vec<LockedTool> = rig.lock.tools.clone();
    let mut rustup_row: LockedTool = the_rust_tool(&rig);
    rustup_row.declaration.id = "rustup".to_string();
    rustup_row.declaration.bins = vec!["rustup".to_string()];
    tools.push(rustup_row);
    let ctx: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &rig.host,
        tools: &tools,
    };
    let entry: Entry = Entry {
        id: "rust".to_string(),
        scope: rig.scope.root.to_string_lossy().to_string(),
        route: Route::RustupToolchain,
        manager: Manager::Rustup,
        package: THE_CHANNEL.to_string(),
        version: THE_CHANNEL.to_string(),
        programs: vec!["rustc".to_string()],
    };
    let answer: ManagerAnswer = ask_the_manager(&ctx, &entry);
    let why: String = match answer {
        ManagerAnswer::CannotAsk {
            why,
        } => why,
        other => panic!("the question ended, so the manager could not be asked: {other:?}"),
    };
    assert!(
        says_the_parts_could_not_be_read(&why, THE_WHICH_QUESTION),
        "{why}"
    );
}

// endregion

// region A copy a prune judges asks neither question

/// What:
/// No row the old-copy retention judges can ask either question:
/// a row is judged there only when this repository publishes it,
/// and a published row installs by cargo or as an archive,
/// never as a `rustup` toolchain.
/// Why:
/// The two questions carry the deadline,
/// so this is what says a prune cannot meet one:
/// the retention's own lookups are handed the answer for a row of another route,
/// which asks nothing and is `None`.
#[test]
fn no_copy_a_prune_judges_belongs_to_a_rustup_toolchain_row() {
    let routes: Vec<Route> = vec![
        Route::BinSourced,
        Route::CargoBinstall,
        Route::CargoGit,
        Route::MpmPnpm,
        Route::MpmUvx,
        Route::GoInstall,
        Route::RustupToolchain,
        Route::AndroidSdk,
        Route::Archive,
        Route::RustupComponents,
    ];
    let rig = Rig::new();
    let published: LockedTool = rig.tool("cargo:monochromatic-mpm-shadow");
    let asked: Vec<Route> = routes
        .into_iter()
        .filter(|route| {
            let mut tool: LockedTool = published.clone();
            tool.declaration.route = *route;
            return super::cargo_installs::is_repository_published(&tool)
                && *route == Route::RustupToolchain;
        })
        .collect();
    assert!(
        asked.is_empty(),
        "a published rustup row would make a prune ask a question with a deadline: {asked:?}"
    );
    let lock: Lock = rig.lock.clone();
    for tool in &lock.tools {
        assert!(
            !(super::cargo_installs::is_repository_published(tool)
                && tool.declaration.route == Route::RustupToolchain),
            "{} is published and a rustup row",
            tool.declaration.id
        );
    }
}
