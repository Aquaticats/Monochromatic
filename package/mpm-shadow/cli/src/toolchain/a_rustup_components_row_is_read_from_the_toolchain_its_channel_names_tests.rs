//! What:
//! One control per state a `rustup-components` row can be in,
//! read from `rustup` rather than from a directory no install creates,
//! and the answers that are not component names.
//! Why:
//! A row of that route installs nothing of its own and writes no version directory,
//! so `list` read it as absent and its step ran again on every install (issue 6789).
//! The states a person meets are:
//! every declared part is there,
//! a declared component is missing,
//! a declared target is missing,
//! the toolchain itself is not installed,
//! and a question that failed or never answered.
//! In none of them may the row read as present,
//! and the line has to name what could not be read and what to run.
//! The component listing is text from another program,
//! so the last controls hold the answers that are not bare names:
//! a line with trailing words,
//! a name that only extends another,
//! an empty answer,
//! and a line that names no component at all.
//!
//! Every answer here is a stand-in:
//! the recording fake runner for the states,
//! which starts nothing,
//! and one `rustup` written into the test's own folder and run through the real runner.
//! The shape of the answers is not made up:
//! `rustup 1.29.3` on this machine printed bare component names for `component list --installed`,
//! printed `<name> (active, default)` for `toolchain list`,
//! and answered a channel it holds no toolchain of with
//! `error: toolchain '<channel>-<host>' is not installed` and a `help:` line
//! (`package/mpm-shadow/cli/doc/the-answers-of-rustup-1-29-3-that-the-rustup-components-route-reads-2026-11-30.txt`
//! holds that capture,
//! taken on 2026-11-30).

use std::fs;
use std::path::PathBuf;

/// Imports `Context` from `super::context`,
/// so the one control that starts a stand-in program can build a context of its own.
use super::context::Context;
/// Imports the rig for `super::fakes`,
/// which holds the disposable scope and the recording runner.
use super::fakes::Rig;
/// Imports the writer of a stand-in program,
/// which belongs to a child process so the test binary holds no write descriptor (issue 6527).
use super::fixture_programs::write_program;
/// Imports the lock type and its renderer,
/// so a scope on disk can hold one row.
use super::lock::{
    Lock,
    render_lock,
};
/// Imports what a row is,
/// and the route this file reads.
use super::model::{
    LockedTool,
    Route,
};
/// Imports the observation of one tool,
/// which is what `list` builds its lines from.
use super::observe::observe_tool;
/// Imports the plan parser,
/// so the scope's plan and lock are written from the same declaration.
use super::plan::parse_plan;
/// Imports the real runner,
/// which the stand-in `rustup` control starts.
use super::runner::ProcessRunner;
/// Imports the environment map,
/// so the stand-in control can put its own folder on `PATH`,
/// and the scope every fixture's plan and lock are read as.
use super::scope::{
    EnvMap,
    ScopeKind,
};
/// Imports `run_status` from `super::status_cmd`,
/// which is what `list` runs.
use super::status_cmd::run_status;
/// Imports `sync_tools` from `super::sync`,
/// which is what `install` runs.
use super::sync::sync_tools;

/// The channel every row in this file names,
/// which is the toolchain each question is asked about.
const THE_CHANNEL: &str = "nightly-2026-10-30";

/// The id of that row.
const THE_ID: &str = "rust-tools";

/// The host triple a real `rustup` puts on every toolchain name it prints.
const THE_HOST_TUPLE: &str = "x86_64-unknown-linux-gnu";

/// The target the row declares,
/// whose standard library is the `rust-std-<triple>` line a listing holds for it.
const THE_TARGET: &str = "aarch64-linux-android";

/// Another channel,
/// which a toolchain listing names when the row's own channel is not installed.
const ANOTHER_CHANNEL: &str = "nightly-2026-11-30";

/// The parts question,
/// exactly as this tool asks it,
/// and as the fake answers it.
const THE_PARTS_QUESTION: &str = "rustup component list --installed --toolchain nightly-2026-10-30";

/// The arguments of that question,
/// which is what a program started with them reads from `$*`:
/// `$*` holds the arguments and never the program's own name.
const THE_PARTS_ARGUMENTS: &str = "component list --installed --toolchain nightly-2026-10-30";

/// The toolchain listing question,
/// which is asked only when the parts question failed.
const THE_TOOLCHAIN_QUESTION: &str = "rustup toolchain list";

/// The folder inside the test's own home that holds the stand-in `rustup`.
const THE_STAND_IN_FOLDER: &str = "stand-in-bin";

/// The file the stand-in `rustup` writes the two variables it was handed into.
const THE_ENVIRONMENT_IT_SAW: &str = "the-environment-the-stand-in-rustup-saw.txt";

/// The wait the deadline control says the question lasted.
///
/// Why:
/// A control meets the state without starting a `rustup` that never answers,
/// and without sleeping for the shipped bound;
/// the figure is one a clock would have given on a machine far slower than this one.
const THE_WAIT_THIS_CONTROL_SAYS: std::time::Duration = std::time::Duration::from_millis(4000);

/// What:
/// Writes the plan and the lock of a scope whose only row is a `rustup-components` row for `THE_CHANNEL`,
/// and leaves that row in the rig's lock too.
/// Why:
/// `list` reads the plan and the lock from disk,
/// and refuses when they disagree,
/// so a control of its report needs both files;
/// the row is built from one declaration,
/// so the two files cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScopeWithOneComponentsRow(rig: Rig): LockedTool
/// ```
fn a_scope_with_one_components_row(rig: &mut Rig) -> LockedTool {
    // What: the plan's text,
    // with the one row's request, route, channel and declared parts.
    // Why: the plan is where a row is written,
    // and the lock's declaration is decoded from the same text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = `{ "schemaVersion": 1, "tools": { ... } }`;
    // ```
    let plan: String = format!(
        r#"{{
  "schemaVersion": 1,
  "tools": {{
    "{THE_ID}": {{
      "request": "rust@nightly",
      "route": "rustup-components",
      "packageId": "{THE_CHANNEL}",
      "options": {{
        "rustComponents": ["clippy", "rust-src"],
        "rustTargets": ["{THE_TARGET}"]
      }}
    }}
  }}
}}
"#
    );
    // What: the plan read back,
    // as the success of a parse that must not fail.
    // Why: the declaration the lock carries is the one the plan decodes to,
    // which is what "the plan and the lock agree" means.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parsePlan(plan); if (!parsed.ok) throw new Error(parsed.error);
    // ```
    let parsed = parse_plan(ScopeKind::Repo, &plan, "<the plan this control wrote>")
        .expect("the plan is a plan");
    // What: the row,
    // which is that declaration with the channel as its version and no artifacts.
    // Why: a components row resolves nothing to download,
    // so its version is the channel it acts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tool: LockedTool = { declaration: parsed.tools[0], version: THE_CHANNEL, artifacts: [] };
    // ```
    let tool: LockedTool = LockedTool {
        declaration: parsed.tools.into_iter().next().expect("one row"),
        version: THE_CHANNEL.to_string(),
        artifacts: Vec::new(),
    };
    let lock: Lock = Lock {
        tools: vec![tool.clone()],
    };
    fs::write(&rig.scope.plan_file, &plan).expect("write the plan");
    fs::write(&rig.scope.lock_file, render_lock(&lock)).expect("write the lock");
    rig.lock = lock;
    return tool;
}

/// What:
/// The component listing of a toolchain that holds every part the row declares,
/// written the way `rustup 1.29.3` writes `component list --installed`:
/// bare names,
/// one per line,
/// which the capture in
/// `package/mpm-shadow/cli/doc/the-answers-of-rustup-1-29-3-that-the-rustup-components-route-reads-2026-11-30.txt`
/// shows.
/// Why:
/// This is the answer the present control needs,
/// and every other control removes or decorates one line of it,
/// so what each proves is one line and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyPartTheRowAsksFor(): string
/// ```
fn every_part_the_row_asks_for() -> String {
    return format!(
        "clippy-{THE_HOST_TUPLE}\nrust-src\nrust-std-{THE_HOST_TUPLE}\nrust-std-{THE_TARGET}\n"
    );
}

/// What:
/// The lines `rustup toolchain list` prints for these channels,
/// with rustup's own decoration on the first one.
/// Why:
/// The listing names a toolchain by the name rustup installed it as,
/// which carries the host triple,
/// and prints what it does with the toolchain in parentheses;
/// a reader that took the whole line for a name would never find the channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theToolchainListingOf(channels: string[]): string
/// ```
fn the_toolchain_listing_of(channels: &[&str]) -> String {
    let mut text: String = String::new();
    for (index, channel) in channels.iter().enumerate() {
        text.push_str(channel);
        text.push('-');
        text.push_str(THE_HOST_TUPLE);
        if index == 0 {
            text.push_str(" (active, default)");
        }
        text.push('\n');
    }
    return text;
}

/// What:
/// The two streams a real `rustup` prints for a channel it holds no toolchain for,
/// as this machine's `rustup 1.29.3` printed them on 2026-11-30
/// (the capture is
/// `package/mpm-shadow/cli/doc/the-answers-of-rustup-1-29-3-that-the-rustup-components-route-reads-2026-11-30.txt`).
/// Why:
/// The failure controls read this answer,
/// so it is copied from the real one rather than invented;
/// the channel in it is the row's own,
/// which is what rustup names in the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatRustupSaysForAChannelItHoldsNoToolchainOf(): string
/// ```
fn what_rustup_says_for_a_channel_it_holds_none_of() -> String {
    return format!(
        "error: toolchain '{THE_CHANNEL}-{THE_HOST_TUPLE}' is not installed\nhelp: run `rustup toolchain install \
         {THE_CHANNEL}-{THE_HOST_TUPLE}` to install it"
    );
}

/// What:
/// One line of a statement that must hold,
/// with the report it did not hold for.
/// Why:
/// Every control prints what it read when it fails,
/// which is the only way a person can see which line the report wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertSays(text: string, wanted: string): void
/// ```
fn assert_says(
    text: &str,
    wanted: &str,
) {
    assert!(
        text.contains(wanted),
        "the report does not say {wanted:?}: {text}"
    );
}

// region The five states of a row

/// What:
/// Every declared part is a line of the answer,
/// so the row reads `ok`.
/// Why:
/// This is the state the issue asked for:
/// a row whose parts are all installed must not read absent and run its step again.
#[test]
fn a_row_whose_every_part_is_there_reads_ok() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    rig.runner
        .answer(THE_PARTS_QUESTION, &every_part_the_row_asks_for(), 0);
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("`list` reports");
    assert_says(&report.text, &format!("ok      {THE_ID}  {THE_CHANNEL}\n"));
    assert!(!report.drifted, "{}", report.text);
    let questions: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line == THE_PARTS_QUESTION)
        .collect();
    assert_eq!(
        questions.len(),
        1,
        "one question, the component listing: {:?}",
        rig.runner.lines()
    );
}

/// What:
/// A declared component the answer misses makes the row drift,
/// and the line names that component.
/// Why:
/// A `drift` line without the name sends a person to run the next `install` blind,
/// and the issue's own ask is that the row reads as that.
#[test]
fn a_missing_component_reads_as_drift_that_names_it() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    // What: the same answer with the `clippy` line left out,
    // which is a toolchain that lacks the component.
    // Why: one line removed is the smallest change that makes the state,
    // so the control cannot pass for another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutClippy = everyPartTheRowAsksFor().split('\n').filter((line) => !line.startsWith('clippy')).join('\n');
    // ```
    let without_clippy: String = every_part_the_row_asks_for()
        .lines()
        .filter(|line| return !line.starts_with("clippy"))
        .map(|line| return format!("{line}\n"))
        .collect();
    rig.runner.answer(THE_PARTS_QUESTION, &without_clippy, 0);
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("`list` reports");
    assert_says(
        &report.text,
        &format!(
            "drift   {THE_ID}  locked={THE_CHANNEL}  observed={THE_CHANNEL}  (the toolchain lacks the declared \
             component clippy)\n"
        ),
    );
    assert!(report.drifted, "{}", report.text);
    assert!(
        !report.text.contains(&format!("ok      {THE_ID}")),
        "the row does not read present: {}",
        report.text
    );
}

/// What:
/// A declared target whose standard library the answer misses makes the row drift,
/// and the line names that target.
/// Why:
/// A target is the `rust-std-<triple>` line of the same listing,
/// so a reader that only looked at components would call this row in sync.
#[test]
fn a_missing_target_reads_as_drift_that_names_it() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    // What: the same answer with the target's standard library left out.
    // Why: the host's own standard library stays,
    // so the control shows the row is read by triple and not by prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutTheTarget = everyPartTheRowAsksFor().split('\n').filter((line) => !line.endsWith(THE_TARGET)).join('\n');
    // ```
    let without_the_target: String = every_part_the_row_asks_for()
        .lines()
        .filter(|line| return !line.ends_with(THE_TARGET))
        .map(|line| return format!("{line}\n"))
        .collect();
    rig.runner
        .answer(THE_PARTS_QUESTION, &without_the_target, 0);
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("`list` reports");
    assert_says(
        &report.text,
        &format!(
            "drift   {THE_ID}  locked={THE_CHANNEL}  observed={THE_CHANNEL}  (the toolchain lacks the declared \
             target {THE_TARGET})\n"
        ),
    );
    assert!(report.drifted, "{}", report.text);
}

/// What:
/// A toolchain this host does not have reads as drift,
/// whose line says the parts could not be read,
/// and names the command that installs the toolchain.
/// Why:
/// The row installs nothing of its own,
/// so nothing it could add exists to add to;
/// a line that only said `observed=(absent)` would leave a person with no next step.
#[test]
fn an_absent_toolchain_reads_as_drift_that_names_the_command_that_installs_it() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    rig.runner.fail(
        THE_PARTS_QUESTION,
        &what_rustup_says_for_a_channel_it_holds_none_of(),
    );
    rig.runner.answer(
        THE_TOOLCHAIN_QUESTION,
        &the_toolchain_listing_of(&[ANOTHER_CHANNEL]),
        0,
    );
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("`list` reports");
    assert_says(
        &report.text,
        &format!("drift   {THE_ID}  locked={THE_CHANNEL}  observed=(absent)  ("),
    );
    assert_says(
        &report.text,
        "the toolchain its channel names is not installed",
    );
    assert_says(
        &report.text,
        &format!("run `rustup toolchain install {THE_CHANNEL}`"),
    );
    assert!(report.drifted, "{}", report.text);
}

/// What:
/// A question this command ended at the deadline stops `list` with the deadline's own sentence.
/// Why:
/// An ended question says nothing about whether the toolchain is installed,
/// or about which parts it holds,
/// so a report on the strength of it would state a fact nobody observed.
#[test]
fn a_parts_question_that_never_answered_stops_list() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    rig.runner
        .answer_at_the_deadline(THE_PARTS_QUESTION, THE_WAIT_THIS_CONTROL_SAYS);
    let error = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host)
        .expect_err("an ended question is a failure");
    assert_says(&error.message, &format!("`{THE_PARTS_QUESTION}`"));
    assert_says(&error.message, "could not be read");
    assert_says(
        &error.message,
        "not an answer that the toolchain holds nothing",
    );
}

/// What:
/// A parts question that failed while rustup could name the toolchain's toolchain is a failure naming the question
/// and what to run,
/// not a row that lacks every part.
/// Why:
/// The toolchain is there,
/// so its parts are unknown rather than absent;
/// a drift line naming each declared part would send a person to add parts the toolchain may hold.
#[test]
fn a_parts_question_that_failed_beside_the_toolchain_stops_list() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    let said: &str = "error: could not read settings.toml";
    rig.runner.fail(THE_PARTS_QUESTION, said);
    rig.runner.answer(
        THE_TOOLCHAIN_QUESTION,
        &the_toolchain_listing_of(&[THE_CHANNEL]),
        0,
    );
    let error = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host)
        .expect_err("a failed question is a failure");
    assert_says(&error.message, &format!("`{THE_PARTS_QUESTION}`"));
    assert_says(&error.message, &format!("`{said}`"));
    assert_says(
        &error.message,
        &format!("`{THE_TOOLCHAIN_QUESTION}` names the toolchain its channel is"),
    );
    assert_says(
        &error.message,
        &format!("Run `{THE_PARTS_QUESTION}` yourself"),
    );
}

/// What:
/// Two questions that failed leave nothing to read,
/// and the failure names both and what to run.
/// Why:
/// Neither question answered,
/// so the row could be absent or in sync and the command must say neither;
/// rustup printing nothing on either stream must also read as something a person can judge.
#[test]
fn two_questions_that_failed_stop_list_and_name_both() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    rig.runner.fail(
        THE_PARTS_QUESTION,
        &what_rustup_says_for_a_channel_it_holds_none_of(),
    );
    rig.runner.fail(THE_TOOLCHAIN_QUESTION, "");
    let error =
        run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect_err("no question answered");
    assert_says(&error.message, &format!("`{THE_PARTS_QUESTION}` failed"));
    assert_says(
        &error.message,
        &format!("and so did `{THE_TOOLCHAIN_QUESTION}`"),
    );
    assert_says(
        &error.message,
        "neither the toolchain the row's channel names nor the parts it holds could be read",
    );
    assert_says(&error.message, "nothing (it exited with status 1)");
    assert_says(
        &error.message,
        &format!("Run `{THE_TOOLCHAIN_QUESTION}` yourself"),
    );
}

/// What:
/// A row is compared with the channel its own line names,
/// not with the release the request resolved to.
/// Why:
/// `rustup` answers with the channel,
/// and a row of this route acts on the toolchain that channel is,
/// so comparing its observation with a release nothing was installed at would make a complete row drift for ever.
#[test]
fn a_row_is_compared_with_the_channel_it_names() {
    let mut rig = Rig::new();
    let mut row: LockedTool = a_scope_with_one_components_row(&mut rig);
    // What: the row's channel `stable`,
    // and the release its request resolved to,
    // which is what a lock stores.
    // Why: the two texts differ,
    // and only the channel is what rustup can answer with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // row.declaration.packageId = 'stable'; row.version = '1.90.0'; rig.lock.tools[0] = row;
    // ```
    row.declaration.package_id = Some("stable".to_string());
    row.version = "1.90.0".to_string();
    rig.lock.tools = vec![row];
    rig.runner.answer(
        "rustup component list --installed --toolchain stable",
        &every_part_the_row_asks_for(),
        0,
    );
    let observations =
        super::observe::observe_all(&rig.context(), &rig.lock.tools).expect("`list` reads the row");
    assert_eq!(
        observations[0].observed,
        Some("stable".to_string()),
        "the channel the row names is what rustup answers with"
    );
    assert!(
        observations[0].in_sync,
        "the release the lock resolved to is not what the row is compared with: {observations:?}"
    );
}

// endregion

// region Answers that are not bare component names

/// What:
/// A line that carries trailing words is not the bare component name it starts with.
/// Why:
/// `rustup component list` without `--installed` decorates every line with `(installed)`,
/// so a reader that cut each line at its first word would report a row as present,
/// though no `--installed` answer named it.
#[test]
fn a_line_that_carries_trailing_words_is_not_the_component_it_starts_with() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    // What: the present answer with `(installed)` after the `clippy` line,
    // which is the form the other listing uses.
    // Why: this is the one decoration a reader of `component list` output can meet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decorated = everyPartTheRowAsksFor().replace(`clippy-${THE_HOST_TUPLE}`, `clippy-${THE_HOST_TUPLE} (installed)`);
    // ```
    let decorated: String = every_part_the_row_asks_for().replace(
        &format!("clippy-{THE_HOST_TUPLE}"),
        &format!("clippy-{THE_HOST_TUPLE} (installed)"),
    );
    rig.runner.answer(THE_PARTS_QUESTION, &decorated, 0);
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("`list` reports");
    assert_says(
        &report.text,
        "(the toolchain lacks the declared component clippy)",
    );
    assert!(report.drifted, "{}", report.text);
}

/// What:
/// A `rust-std` line that names no triple is not the declared target's standard library.
/// Why:
/// `rust-std` is a prefix of `rust-std-<triple>`,
/// so a reader that matched prefixes would call a target installed whose standard library is not there.
#[test]
fn a_rust_std_line_without_the_triple_is_not_the_declared_target() {
    let mut rig = Rig::new();
    let mut row: LockedTool = a_scope_with_one_components_row(&mut rig);
    // What: the row's declared target, and nothing else declared,
    // so the target is the only part judged.
    // Why: the components of the other controls would otherwise decide the answer as well.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // row.declaration.options.rustComponents = undefined;
    // ```
    row.declaration.options.rust_components = None;
    // What: an answer holding the bare `rust-std` line and the host's own standard library,
    // which is no triple of the declared target.
    // Why: this is the shape that only a prefix match answers for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rig.runner.answer(THE_PARTS_QUESTION, `rust-std-${THE_HOST_TUPLE}\nrust-std\n`, 0);
    // ```
    let prefix_only: String = format!("rust-std-{THE_HOST_TUPLE}\nrust-std\n");
    rig.runner.answer(THE_PARTS_QUESTION, &prefix_only, 0);
    assert_eq!(
        observe_tool(&rig.context(), &row).expect("the listing is an answer"),
        None,
        "a bare `rust-std` line names no triple, so the declared target is missing"
    );
}

/// What:
/// The same line with the declared triple is the target,
/// so the row is present.
/// Why:
/// The control above proves nothing until this one moves:
/// a reader that never answered for any `rust-std` line would pass it too.
#[test]
fn a_rust_std_line_with_the_triple_is_the_declared_target() {
    let mut rig = Rig::new();
    let mut row: LockedTool = a_scope_with_one_components_row(&mut rig);
    // What: the row's declared target alone,
    // as in the control above.
    // Why: the positive control has to differ in one thing only,
    // or it cannot say which line decided it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // row.declaration.options.rustComponents = undefined;
    // ```
    row.declaration.options.rust_components = None;
    // What: an answer holding the declared target's standard library and the host's own.
    // Why: the target is held by exactly this line,
    // and the host line must not be needed for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rig.runner.answer(THE_PARTS_QUESTION, `rust-std-${THE_HOST_TUPLE}\nrust-std-${THE_TARGET}\n`, 0);
    // ```
    let with_the_triple: String = format!("rust-std-{THE_HOST_TUPLE}\nrust-std-{THE_TARGET}\n");
    rig.runner.answer(THE_PARTS_QUESTION, &with_the_triple, 0);
    assert_eq!(
        observe_tool(&rig.context(), &row).expect("the listing is an answer"),
        Some(THE_CHANNEL.to_string()),
        "the line that carries the triple is the declared target, so the row is present"
    );
}

/// What:
/// An empty answer is a toolchain that holds nothing,
/// so every declared part is missing.
/// Why:
/// A listing that exits 0 and prints nothing is an answer,
/// and the deadline control beside it only counts because this one shows the two states apart.
#[test]
fn an_empty_answer_is_a_toolchain_that_holds_no_parts() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    rig.runner.answer(THE_PARTS_QUESTION, "", 0);
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("`list` reports");
    assert_says(
        &report.text,
        "(the toolchain lacks the declared component clippy",
    );
    assert_says(
        &report.text,
        &format!("the toolchain lacks the declared target {THE_TARGET})"),
    );
    assert!(report.drifted, "{}", report.text);
}

/// What:
/// A line that names no component is no part of the answer,
/// so the parts it might look like stay missing.
/// Why:
/// A banner or a comment in the answer must not be read as a component,
/// and the row must not read present on the strength of one.
#[test]
fn a_line_that_is_not_a_name_is_not_a_part() {
    let mut rig = Rig::new();
    let _row: LockedTool = a_scope_with_one_components_row(&mut rig);
    // What: an answer of a banner, a comment and a blank line,
    // which hold no component name at all.
    // Why: `rustup` prints a warning before a listing when its settings are unusual,
    // so the reader meets this shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rig.runner.answer(THE_PARTS_QUESTION, 'warning: the toolchain is old\n# nothing\n\n', 0);
    // ```
    rig.runner.answer(
        THE_PARTS_QUESTION,
        "warning: the toolchain is old\n# nothing\n\n",
        0,
    );
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("`list` reports");
    assert_says(
        &report.text,
        "the toolchain lacks the declared component clippy",
    );
    assert!(
        !report.text.contains(&format!("ok      {THE_ID}")),
        "no part of that answer names a part: {}",
        report.text
    );
}

// endregion

// region The install's step

/// What:
/// `install` adds nothing for a row whose every part is there,
/// and reports it unchanged.
/// Why:
/// This is the other half of the issue:
/// the row's step ran on every install because the row read absent.
#[test]
fn a_complete_row_is_unchanged_and_adds_nothing() {
    let mut rig = Rig::new();
    let row: LockedTool = a_scope_with_one_components_row(&mut rig);
    rig.runner
        .answer(THE_PARTS_QUESTION, &every_part_the_row_asks_for(), 0);
    let only: Vec<String> = vec![row.declaration.id.clone()];
    let report = sync_tools(&rig.context(), Some(&only));
    assert_eq!(
        report.unchanged,
        vec![row.declaration.id.clone()],
        "{report:?}"
    );
    // What: every question this install asked, and the adds it made.
    // Why: a complete row is read once and then left alone,
    // which is what says the parts step did not run for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = rig.runner.lines();
    // ```
    let lines: Vec<String> = rig.runner.lines();
    let questions: usize = lines
        .iter()
        .filter(|line| return line.as_str() == THE_PARTS_QUESTION)
        .count();
    assert_eq!(questions, 1, "one question for a complete row: {lines:?}");
    let adds: Vec<String> = lines
        .into_iter()
        .filter(|line| return line.contains(" add "))
        .collect();
    assert!(adds.is_empty(), "nothing is added: {adds:?}");
}

/// What:
/// `install` adds only the part the toolchain lacks,
/// and the report names it and the listing that missed it.
/// Why:
/// The row asks for a component and a target;
/// a step that added both parts would not say which part was missing,
/// and neither would a report that only counted the row as installed.
#[test]
fn a_missing_part_is_the_only_thing_added_and_the_report_names_it() {
    let mut rig = Rig::new();
    let row: LockedTool = a_scope_with_one_components_row(&mut rig);
    let without_clippy: String = every_part_the_row_asks_for()
        .lines()
        .filter(|line| return !line.starts_with("clippy"))
        .map(|line| return format!("{line}\n"))
        .collect();
    rig.runner.answer(THE_PARTS_QUESTION, &without_clippy, 0);
    let only: Vec<String> = vec![row.declaration.id.clone()];
    let report = sync_tools(&rig.context(), Some(&only));
    assert_eq!(
        report.installed,
        vec![row.declaration.id.clone()],
        "{report:?}"
    );
    assert_eq!(report.reconciled.len(), 1, "{report:?}");
    assert_says(&report.reconciled[0], "added the declared component clippy");
    assert_says(
        &report.reconciled[0],
        "which `rustup component list --installed` did not show",
    );
    let adds: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.contains(" add "))
        .collect();
    assert_eq!(
        adds,
        vec![format!(
            "rustup component add clippy --toolchain {THE_CHANNEL}"
        )],
        "the one part that is missing, and nothing whose line the answer held"
    );
}

/// What:
/// A toolchain this host does not have makes the row's step fail with rustup's own words,
/// which name the toolchain and the command that installs it,
/// and nothing is added.
/// Why:
/// The toolchain belongs to another row,
/// so this row must not install one;
/// and its failure is the only place a person learns why nothing could be added.
#[test]
fn a_missing_toolchain_fails_the_step_with_what_rustup_said() {
    let mut rig = Rig::new();
    let row: LockedTool = a_scope_with_one_components_row(&mut rig);
    rig.runner.fail(
        THE_PARTS_QUESTION,
        &what_rustup_says_for_a_channel_it_holds_none_of(),
    );
    let only: Vec<String> = vec![row.declaration.id.clone()];
    let report = sync_tools(&rig.context(), Some(&only));
    assert_eq!(report.failed.len(), 1, "{report:?}");
    assert_eq!(report.failed[0].0, row.declaration.id);
    assert_says(&report.failed[0].1, "is not installed");
    assert_says(
        &report.failed[0].1,
        &format!("run `rustup toolchain install {THE_CHANNEL}"),
    );
    let adds: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.contains(" add "))
        .collect();
    assert!(adds.is_empty(), "nothing is added: {adds:?}");
}

// endregion

// region A stand-in rustup in the test's own folder

/// What:
/// The whole read against a `rustup` written into the test's own folder,
/// and started by the real runner:
/// the row's parts question,
/// asked exactly as this tool asks it,
/// with `RUSTUP_AUTO_INSTALL=0` handed to the program.
/// Why:
/// The recording fake proves what this tool asked,
/// and this proves the same question crosses a process boundary with the form the real rustup reads:
/// an argv the program matches exactly,
/// and the two variables that keep it from installing a toolchain and from painting its answer.
/// The stand-in lives under the test's own home,
/// and no real toolchain of the account is read.
#[test]
fn a_stand_in_rustup_in_the_tests_own_folder_answers_the_parts_question() {
    let mut rig = Rig::new();
    let row: LockedTool = a_scope_with_one_components_row(&mut rig);
    // What: the folder the stand-in `rustup` is written into,
    // and the file it writes back what it was handed.
    // Why: both live under the rig's own home,
    // which the runner hands the program as `HOME`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standInFolder = join(rig.scope.home, THE_STAND_IN_FOLDER); const sawFile = join(rig.scope.home, THE_ENVIRONMENT_IT_SAW);
    // ```
    let stand_in_folder: PathBuf = rig.scope.home.join(THE_STAND_IN_FOLDER);
    let saw_file: PathBuf = rig.scope.home.join(THE_ENVIRONMENT_IT_SAW);
    // What: the stand-in program's text,
    // which answers the parts question with the present answer,
    // writes the two variables it was handed,
    // and fails every other question.
    // Why: a program that answered everything would prove nothing about the argv,
    // because the row would read present on any answer at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `#!/bin/sh\ncase "$*" in\n  "${THE_PARTS_ARGUMENTS}") ... ; ;\nesac\nexit 1\n`;
    // ```
    let script: String = format!(
        "#!/bin/sh\ncase \"$*\" in\n  \"{THE_PARTS_ARGUMENTS}\")\n    printf '{every_part}'\n    printf \
         'RUSTUP_AUTO_INSTALL=%s\\nRUSTUP_TERM_COLOR=%s\\n' \"$RUSTUP_AUTO_INSTALL\" \"$RUSTUP_TERM_COLOR\" > \
         '{saw_file}'\n    exit 0\n    ;;\nesac\nexit 1\n",
        every_part = every_part_the_row_asks_for(),
        saw_file = saw_file.display(),
    );
    write_program(&stand_in_folder.join("rustup"), script.as_bytes());
    assert_eq!(
        THE_PARTS_QUESTION,
        format!("rustup {THE_PARTS_ARGUMENTS}"),
        "the answer the stand-in matches is the question this tool asks"
    );
    // What: the environment the read runs with,
    // in which the stand-in's folder is the whole of `PATH`.
    // Why: the runner clears the environment it hands a program,
    // so the only `rustup` this read can start is this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = EnvMap.fromPairs([['HOME', rig.scope.home], ['PATH', standInFolder]]);
    // ```
    let env: EnvMap = EnvMap::from_pairs(&[
        ("HOME", rig.scope.home.to_str().expect("utf-8")),
        ("PATH", stand_in_folder.to_str().expect("utf-8")),
    ]);
    let ctx: Context = Context {
        scope: &rig.scope,
        env: &env,
        runner: &ProcessRunner,
        http: &rig.http,
        host: &rig.host,
        tools: &rig.lock.tools,
    };
    assert_eq!(
        observe_tool(&ctx, &row).expect("the stand-in answers"),
        Some(THE_CHANNEL.to_string()),
        "the argv the stand-in matched is the question this tool asks"
    );
    let saw: String = fs::read_to_string(&saw_file).expect("the stand-in wrote what it was handed");
    assert_eq!(
        saw, "RUSTUP_AUTO_INSTALL=0\nRUSTUP_TERM_COLOR=never\n",
        "a listing that could install a toolchain is asked with auto-install off, and with rustup's colour off"
    );
}

// endregion

// region The route's own name

/// What:
/// The route this file reads is the one issue 6789 names.
/// Why:
/// The plan and lock text above spell the route,
/// and a test that asserted only through the decoder would not say which spelling it read.
#[test]
fn the_route_this_file_reads_is_the_one_the_issue_names() {
    let mut rig = Rig::new();
    let row: LockedTool = a_scope_with_one_components_row(&mut rig);
    assert_eq!(row.declaration.route, Route::RustupComponents);
    assert_eq!(row.rustup_channel(), THE_CHANNEL);
}

// endregion
