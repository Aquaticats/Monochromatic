//! What:
//!  Replay the captured temporary context cleanup cases through the live layer.
//! Why:
//!  `LiveBase` implements `TestBaseLayers::create_build_context`,
//!  and a context must exist under its base while open and be gone after success or failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await using context = await createNativeContext({ prefix, base });
//! ```

/// Import path types for the disabled context and recorded path.
///
/// What:
///     `PathBuf` owns the recorded context path;
///     its sibling `Path` would borrow a temporary.
/// Why:
///     cleanup is checked after the context value has been dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const contextPath = context.path;
/// ```
use std::path::PathBuf;

/// Import the typed cleanup fixture records and reader.
///
/// What:
///     `ContextFixture` and `ContextOutcome` are the corpus shapes;
///     their sibling JSON values would defer field checks.
/// Why:
///     the test compares every recorded existence and placement fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ContextFixture = { cases: ContextCase[] };
/// ```
use crate::gate_live_base_corpus::{
    ContextFixture,
    ContextOutcome,
    read_fixture_json,
};
/// Import the stand-in root builder.
///
/// What:
///     `make_standin` owns the disposable base folder for the test;
///     its sibling a fixed path would let parallel tests collide.
/// Why:
///     each cleanup case creates its own absent base under the stand-in root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const standin = makeStandin('context-cleanup');
/// ```
use crate::gate_live_base_standin::{
    StandinFixture,
    make_standin,
};
/// Import the live layer and the test base layer trait.
///
/// What:
///     `LiveBase` is the layer under test and `TestBaseLayers` brings `create_build_context` into scope;
///     their sibling the trait alone would not name the live implementation.
/// Why:
///     the test proves the live layer really removes its disposable context on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiveBase } from 'git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::gate_checks_test_base_layers::TestBaseLayers;
use git_policy_cli_container_tests::gate_live_base::LiveBase;

/// Facts observed while one context was open.
///
/// What:
///     `ContextObservation` records the path and the existence and placement facts;
///     its sibling a bare boolean would lose where the context was made.
/// Why:
///     the test checks the path is gone after the context scope ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContextObservation = { path: string; existsWhileOpen: boolean; baseCreated: boolean; nameStartsWithPrefix: boolean; underBase: boolean };
/// ```
struct ContextObservation {
    /// The disposable context path observed while open.
    path: PathBuf,
    /// Whether the directory existed while the context was open.
    exists_while_open: bool,
    /// Whether opening the context created its base folder.
    base_created: bool,
    /// Whether the folder name starts with the requested prefix.
    name_starts_with_prefix: bool,
    /// Whether the context sits directly under the configured base.
    under_base: bool,
}

/// Open one context,
/// observe it and return success or a fixture failure.
///
/// What:
///     `open_context_and_finish` obtains a context from the live layer,
///     records its facts while it is open,
///     then returns Ok or an error;
///     its sibling returning the context would move cleanup outside this helper.
/// Why:
///     the local context is dropped on both return paths before the caller checks cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openContextAndFinish(live, prefix, bodyThrows, observation) {
///   const context = live.createBuildContext(prefix);
///   observation = { path: context.path, ... };
///   if (bodyThrows) return Err('fixture failure');
///   return Ok(());
/// }
/// ```
fn open_context_and_finish(
    live: &LiveBase,
    prefix: &str,
    body_throws: bool,
    observation: &mut Option<ContextObservation>,
) -> Result<(), String> {
    // What: opens one context through the live layer or returns its refusal.
    // Why:  Context creation is the subject under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = live.createBuildContext(prefix);
    // ```
    let context = match live.create_build_context(prefix) {
        Ok(opened) => opened,
        Err(error) => return Err(error.message().to_owned()),
    };
    // What: `path` owns a copy of the context directory path.
    // Why:  The path outlives the context value so cleanup can be checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = String(context.path);
    // ```
    let path: PathBuf = context.path().to_path_buf();
    // What: checks the folder existed while the context was open.
    // Why:  A context that never existed proves no cleanup behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existsWhileOpen = existsSync(path);
    // ```
    let exists_while_open: bool = path.is_dir();
    // What: checks the base folder exists while the context is open.
    // Why:  The TypeScript creates the base recursively.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseCreated = existsSync(live.contextBase);
    // ```
    let base_created: bool = live.context_base().is_dir();
    // What: checks the context folder name starts with the requested prefix.
    // Why:  The prefix identifies the context in a scratch listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nameStartsWithPrefix = basename(path).startsWith(prefix);
    // ```
    let name_starts_with_prefix: bool = path
        .file_name()
        .and_then(|name| return name.to_str())
        .is_some_and(|name| return name.starts_with(prefix));
    // What: checks the context folder sits directly under the configured base.
    // Why:  A context placed elsewhere would not be cleaned from the base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const underBase = dirname(path) === live.contextBase;
    // ```
    let under_base: bool = path.parent() == Some(live.context_base());
    // What: records the observed facts for the caller after the scope ends.
    // Why:  The caller compares them with the fixture record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // observation = { path, existsWhileOpen, baseCreated, nameStartsWithPrefix, underBase };
    // ```
    *observation = Some(ContextObservation {
        // What: stores the owned context path.
        // Why:  Later checks observe whether it exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // path
        // ```
        path,
        // What: stores the while-open existence fact.
        // Why:  The fixture records it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // existsWhileOpen
        // ```
        exists_while_open,
        // What: stores the base-created fact.
        // Why:  The fixture records recursive base creation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // baseCreated
        // ```
        base_created,
        // What: stores the prefix fact.
        // Why:  The fixture records the folder name shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // nameStartsWithPrefix
        // ```
        name_starts_with_prefix,
        // What: stores the placement fact.
        // Why:  The fixture records direct placement under the base.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // underBase
        // ```
        under_base,
    });
    // What: checks whether this case asks the body to fail after opening.
    // Why:  Both success and failure must drop the context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bodyThrows) return Err('fixture failure');
    // ```
    if body_throws {
        // What: returns the recorded fixture failure.
        // Why:  The context drops during this early return.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('fixture failure');
        // ```
        return Err(String::from("fixture failure"));
    }
    // What: returns success after the context was used.
    // Why:  The context drops as this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Ok(());
    // ```
    return Ok(());
}

/// Replay every captured context cleanup case through `LiveBase`.
///
/// What:
///     `context_cleanup_cases_match_the_fixture` runs each case with an absent base,
///     records the while-open facts and checks the directory is gone afterwards;
///     its sibling only checking a drop on success would miss the failure branch.
/// Why:
///     the TypeScript `await using` cleanup contract covers success and failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const caseRecord of cases) {
///   const live = new LiveBase(base);
///   const result = openContextAndFinish(live, prefix, bodyThrows, observation);
///   // compare observation and cleanup
/// }
/// ```
#[test]
fn context_cleanup_cases_match_the_fixture() {
    // What: reads the typed context cleanup cases.
    // Why:  The committed corpus is the durable oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = readFixtureJson('cases/context-cleanup.json');
    // ```
    let fixture: ContextFixture = read_fixture_json("cases/context-cleanup.json");
    // What: makes the isolated stand-in root for all cleanup cases.
    // Why:  Each case creates its own absent base under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standin = makeStandin('context-cleanup');
    // ```
    let standin: StandinFixture = make_standin("context-cleanup");
    // What: visits each captured cleanup case.
    // Why:  Success and failure cleanup both get verified.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const caseRecord of fixture.cases) { ... }
    // ```
    for case_record in &fixture.cases {
        // What: `base` is a fresh absent directory path for this case.
        // Why:  The TypeScript case starts with an absent base folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = join(standin.root, 'context-base-' + caseRecord.name);
        // ```
        let base: PathBuf = standin
            .root
            .path()
            .join(format!("context-base-{}", case_record.name));
        // What: builds the live layer over that absent base.
        // Why:  Opening a context must create the base recursively.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const live = new LiveBase(base);
        // ```
        let live: LiveBase = LiveBase::with_context_base(base);
        // What: `observation` receives the facts recorded while the context was open.
        // Why:  The context itself is dropped inside the helper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let observation;
        // ```
        let mut observation: Option<ContextObservation> = None;
        // What: opens the context and returns success or the fixture failure.
        // Why:  Both return paths drop the context before returning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = openContextAndFinish(live, prefix, bodyThrows, observation);
        // ```
        let result: Result<(), String> = open_context_and_finish(
            &live,
            case_record.input.prefix.as_str(),
            case_record.input.body_throws,
            &mut observation,
        );
        // What: `recorded` is the observation recorded while the context was open.
        // Why:  Every cleanup case must have opened one context.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const recorded = observation;
        // ```
        let recorded: ContextObservation = observation.expect("context was opened");
        // What: assembles the actual cleanup outcome.
        // Why:  It compares directly with the captured record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = { existsWhileOpen: recorded.existsWhileOpen, existsAfterClose: existsSync(recorded.path), ... };
        // ```
        let actual = ContextOutcome {
            // What: copies the while-open existence fact.
            // Why:  The fixture records it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // existsWhileOpen: recorded.existsWhileOpen
            // ```
            exists_while_open: recorded.exists_while_open,
            // What: checks whether the context path still exists after closing.
            // Why:  Cleanup on success and failure requires false.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // existsAfterClose: existsSync(recorded.path)
            // ```
            exists_after_close: recorded.path.exists(),
            // What: copies the base-created fact.
            // Why:  The fixture records recursive base creation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // baseCreated: recorded.baseCreated
            // ```
            base_created: recorded.base_created,
            // What: copies the prefix fact.
            // Why:  The fixture records the folder name shape.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // nameStartsWithPrefix: recorded.nameStartsWithPrefix
            // ```
            name_starts_with_prefix: recorded.name_starts_with_prefix,
            // What: copies the placement fact.
            // Why:  The fixture records direct placement under the base.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // underBase: recorded.underBase
            // ```
            under_base: recorded.under_base,
            // What: carries the returned failure sentence when the body failed.
            // Why:  The fixture records the thrown text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // thrown: caughtMessage ?? null
            // ```
            thrown: result.err(),
        };
        // What: compares all recorded cleanup facts.
        // Why:  Both success and failure must remove the context directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(caseRecord.outcome);
        // ```
        assert_eq!(actual, case_record.outcome, "{}", case_record.name);
    }
}
