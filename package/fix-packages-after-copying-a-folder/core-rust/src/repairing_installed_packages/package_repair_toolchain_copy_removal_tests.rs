//! What:
//!  The controls of the two lines the removal says about a launcher record a killed pass kept aside:
//!  each of them is one event of level `error` whose fields name this file's tag
//!  and the route that makes it an entry of the program's service log,
//!  and a line that says neither is what fails here.
//! Why:
//!  The two lines are said when the wrapper cannot put a record back and cannot name it for the person either,
//!  and a person who reads the journal by priority must still find them there.
//!  A file of this library may name no file of the program,
//!  so the line carries the route as a field of its event,
//!  and this control reads the event itself with a subscriber of its own rather than through the program's door.
//!  The routing,
//!  and the journal entry it becomes,
//!  are a control of the program's own,
//!  which stands beside the entry point that answers the route.
//!  A control that read the program's door from here would be a test file of a lifted library that cannot compile
//!  in the lifted crate,
//!  which is what the split's round 5 counts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(eventsOf(() => removeWhatNoInstallRewrites(dest, []))).toEqual([{ level: 'error', tag: TAG, route: 'service-log' }]);
//! ```

/// The tag this file states on every line it says,
/// which the two controls hold the events to.
use super::super::names_and_bounds::TAG;
/// The launcher directory a record is kept in,
/// and the record's own key of the lock it names,
/// which the fixture writes so the aside reads as a record this release knows.
use super::super::names_and_bounds::{
    LAUNCHERS,
    LOCK_KEY,
    launchers_directory,
    toolchain_link_for,
};
/// Import the launcher record readers the retired folder name must not reach.
use super::super::launcher_records::{
    installed_program_of,
    stale_launch_records,
};
/// The removal the two lines are said from,
/// which the fixture reaches through the module they stand in.
use super::remove_what_no_install_rewrites;
/// A throwaway folder for one control.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
/// The borrowed and owned paths a fixture and its files are built from.
use std::path::{
    Path,
    PathBuf,
};
/// The shared record a recording subscriber fills,
/// whose straddling sibling `Rc` is neither `Send` nor `Sync` and the tracer requires both.
use std::sync::{
    Arc,
    Mutex,
};
/// The fields of one event,
/// which the recording subscriber reads by name.
use tracing::field::{
    Field,
    Visit,
};
/// The identifier a span is known by,
/// which no line of this file uses and the tracer's own trait still requires.
use tracing::span::Id;
/// One event and its metadata,
/// which are the level and the fields a control reads.
use tracing::{
    Event,
    Level,
    Metadata,
    Subscriber,
};

/// What:
///  `SERVICE_LOG_ROUTE` is the route the two error lines of this file state,
///  which makes each of them an entry of the program's service log rather than a diagnostic line.
/// Why:
///  The two lines are the ones the program's error macro wrote before the split,
///  and a person reads them from the journal by priority and by time;
///  this file may name no file of the program,
///  so it states the route word the program's output layer answers,
///  and the controls here and in the program hold both ends to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_LOG_ROUTE = 'service-log';
/// ```
const SERVICE_LOG_ROUTE: &str = "service-log";

/// What:
///  `WhatOneEventSaid` is what one control reads of the one event it recorded:
///  the level it was said at,
///  its tag and its route.
/// Why:
///  Those three are what this library's half of the contract is:
///  a level of `error`,
///  the file's tag,
///  and the route field;
///  what the program then does with them is the program's control's subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatOneEventSaid = { level: Level; tag: string; route: string };
/// ```
#[derive(Clone, Debug)]
struct WhatOneEventSaid {
    /// The level the event was said at.
    level: Level,
    /// The tag its `tag` field held.
    tag: String,
    /// The route its `route` field held,
    ///  which is empty for a line that states none.
    route: String,
}

/// What:
///  `TheFieldsOfOneEvent` keeps the two text fields a control reads off an event.
/// Why:
///  The tracer hands a subscriber a field set and no value,
///  so the subscriber visits it once and keeps what it knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { recordStr(field, value) { if (field.name === 'tag') tag = value; if (field.name === 'route') route = value; } }
/// ```
#[derive(Default)]
struct TheFieldsOfOneEvent {
    /// The tag the event stated.
    tag: String,
    /// The route the event stated,
    ///  which is empty for a line that states none.
    route: String,
}

/// What:
///  `impl Visit for TheFieldsOfOneEvent` reads a `tag` and a `route` field and drops every other one.
/// Why:
///  A control here is about those two fields,
///  and a message's words are no part of the contract this file states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // visit.recordStr(field, value)
/// ```
impl Visit for TheFieldsOfOneEvent {
    /// What:
    ///  `record_str(field, value)` keeps one text field this control knows by name.
    /// Why:
    ///  Both fields it reads are text,
    ///  and the tracer hands an `&str` value here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // recordStr(field, value) { if (field.name === 'tag' || field.name === 'route') kept[field.name] = value; }
    /// ```
    fn record_str(
        &mut self,
        field: &Field,
        value: &str,
    ) {
        match field.name() {
            "tag" => self.tag = String::from(value),
            "route" => self.route = String::from(value),
            _ => {}
        }
    }

    /// What:
    ///  `record_debug(field, value)` is the one visit method the trait requires,
    ///  and it keeps nothing:
    ///  this control reads no message.
    /// Why:
    ///  The trait has no default for it,
    ///  and a message recorded as a debug value is no part of what these controls assert.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // recordDebug() {}
    /// ```
    fn record_debug(
        &mut self,
        _field: &Field,
        _value: &dyn std::fmt::Debug,
    ) {
    }
}

/// What:
///  `ARecordingSubscriber` records every event said while a control runs its body,
///  as the level,
///  the tag and the route of each.
/// Why:
///  A control of this library reads the event its own release code says,
///  and the tracer's own `with_default` gives it that subscriber for the one call,
///  so nothing of the program is named and no state of the process is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const recording = (said) => ({ event(e) { said.push({ level: e.level, tag: e.fields.tag, route: e.fields.route }); } });
/// ```
struct ARecordingSubscriber {
    /// What the events said,
    ///  which the control reads after its body returns.
    said: Arc<Mutex<Vec<WhatOneEventSaid>>>,
}

/// What:
///  `impl Subscriber for ARecordingSubscriber` is the whole of this control's subscriber:
///  every event is recorded,
///  and no span is kept.
/// Why:
///  The trait asks for seven methods and this control uses one of them;
///  a subscriber that answered `false` in `enabled` would hear no event at all,
///  and the tracer caches that answer per callsite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class RecordingSubscriber extends Subscriber { enabled() { return true; } event(e) { ... } }
/// ```
impl Subscriber for ARecordingSubscriber {
    /// What:
    ///  `enabled(metadata)` answers whether an event of this callsite is built at all.
    /// Why:
    ///  Every event is recorded here,
    ///  and an answer that depended on anything would be cached at the first callsite.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // enabled() { return true; }
    /// ```
    fn enabled(
        &self,
        _metadata: &Metadata<'_>,
    ) -> bool {
        return true;
    }

    /// What:
    ///  `new_span(span)` answers the identifier of a span the tracer opened.
    /// Why:
    ///  This control says no span,
    ///  and the trait still requires an answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // newSpan() { return 1; }
    /// ```
    fn new_span(
        &self,
        _span: &tracing::span::Attributes<'_>,
    ) -> Id {
        return Id::from_u64(1);
    }

    /// What:
    ///  `record(span, values)` takes a value recorded on a span.
    /// Why:
    ///  Nothing is kept about a span.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // record() {}
    /// ```
    fn record(
        &self,
        _span: &Id,
        _values: &tracing::span::Record<'_>,
    ) {
    }

    /// What:
    ///  `record_follows_from(span, follows)` takes a causal link between two spans.
    /// Why:
    ///  Nothing is kept about a span.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // recordFollowsFrom() {}
    /// ```
    fn record_follows_from(
        &self,
        _span: &Id,
        _follows: &Id,
    ) {
    }

    /// What:
    ///  `event(event)` keeps the level,
    ///  the tag and the route of one event.
    /// Why:
    ///  Those are what this library states,
    ///  and a control reads them here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // event(e) { const fields = {}; e.record(fields); said.push({ level: e.level, tag: fields.tag, route: fields.route }); }
    /// ```
    fn event(
        &self,
        event: &Event<'_>,
    ) {
        // The two text fields this control reads, which the event carries.
        let mut fields: TheFieldsOfOneEvent = TheFieldsOfOneEvent::default();
        event.record(&mut fields);
        // The record the control reads once its body has returned.
        let mut said = self
            .said
            .lock()
            .expect("the record of this control's events");
        said.push(WhatOneEventSaid {
            level: *event.metadata().level(),
            tag: fields.tag,
            route: fields.route,
        });
    }

    /// What:
    ///  `enter(span)` takes that a span was entered.
    /// Why:
    ///  Nothing is kept about a span.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // enter() {}
    /// ```
    fn enter(
        &self,
        _span: &Id,
    ) {
    }

    /// What:
    ///  `exit(span)` takes that a span was left.
    /// Why:
    ///  Nothing is kept about a span.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // exit() {}
    /// ```
    fn exit(
        &self,
        _span: &Id,
    ) {
    }
}

/// What:
///  `the_one_event_of(body)` is the single event a body said that states a route,
///  as the level,
///  the tag and the route of it.
///  It fails by name when the body said none or more than one.
/// Why:
///  Each site is one routed line and therefore one routed event,
///  and an event that is missing says the line was not said at all:
///  which is what a line that took another door would look like.
///  The removal also says debug lines of its own,
///  which state no route,
///  so the control reads the routed ones and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theOneEventOf = (body) => { const said = []; withDefault(recording(said), body); expect(said).toHaveLength(1); return said[0]; }
/// ```
fn the_one_event_of(body: impl FnOnce()) -> WhatOneEventSaid {
    // What the events said, which the subscriber fills while the body runs.
    let said: Arc<Mutex<Vec<WhatOneEventSaid>>> = Arc::new(Mutex::new(Vec::new()));
    let subscriber: ARecordingSubscriber = ARecordingSubscriber {
        said: Arc::clone(&said),
    };
    tracing::subscriber::with_default(subscriber, body);
    // The events the subscriber kept, taken out of the lock once the body has returned.
    let kept: Vec<WhatOneEventSaid> = said
        .lock()
        .expect("the record of this control's events")
        .to_vec();
    // The events that state a route, which are the lines this file routes and no debug line of the removal.
    let routed: Vec<WhatOneEventSaid> = kept
        .iter()
        .filter(|event| return !event.route.is_empty())
        .cloned()
        .collect();
    assert_eq!(
        routed.len(),
        1,
        "one line of this file said one event at level `error` carrying the tag and the route, and this control heard {} routed of {} said: {kept:?}",
        routed.len(),
        kept.len()
    );
    return routed.into_iter().next().expect("the one routed event");
}

/// What:
///  `a_process_number_that_is_gone()` is a process number no live process holds,
///  which the aside's name must carry so the pass reads it as one a dead pass left.
/// Why:
///  A number that named a live process would make the pass leave the aside to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // aProcessNumberThatIsGone()
/// ```
fn a_process_number_that_is_gone() -> u32 {
    // The first number past this test binary's own, which no process of a fresh fixture holds.
    let mut candidate: u32 = std::process::id().saturating_add(1000);
    while Path::new(format!("/proc/{candidate}").as_str()).exists() {
        candidate = candidate.saturating_add(1);
    }
    return candidate;
}

/// What:
///  `a_record_a_dead_pass_left_aside(name, has_a_git_directory)` is a worktree whose launcher directory holds
///  the record's own name taken by one file,
///  and beside it a record a dead pass left aside,
///  so the pass cannot put the aside back and must name it for the person.
/// Why:
///  The two lines are told apart by the reason the record could not be named:
///  no Git directory at all,
///  or one whose notice cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const scene = (name, hasGit) => { ... }
/// ```
fn a_record_a_dead_pass_left_aside(
    name: &str,
    has_a_git_directory: bool,
) -> PathBuf {
    // The root of a disposable folder, whose own name a stranger needs no context to read.
    let root: PathBuf = fixture(name);
    let destination: PathBuf = root.join("destination");
    let launchers: PathBuf = destination.join(LAUNCHERS);
    std::fs::create_dir_all(launchers.as_path()).expect("the launcher directory");
    // The record's own name, taken by a file the pass may not replace, so putting the aside back fails.
    std::fs::write(launchers.join(THE_RECORD), "another record holds this name")
        .expect("the record");
    // The aside a dead pass left: a record this release reads, named for a process number nothing holds.
    let aside: String = format!(
        "{THE_RECORD}.removing-{}-0123456789abcdef",
        a_process_number_that_is_gone()
    );
    std::fs::write(
        launchers.join(aside.as_str()),
        format!("{{\"{LOCK_KEY}\":\"/tools/own\"}}"),
    )
    .expect("the aside");
    if !has_a_git_directory {
        return destination;
    }
    // A Git directory whose notices folder cannot be made, because a file stands where it would go.
    let git_directory: PathBuf = destination.join(".git");
    std::fs::create_dir_all(git_directory.as_path()).expect("the Git directory");
    std::fs::write(
        git_directory.join("monochromatic-git-policy-cli"),
        "a file where the notices folder would go",
    )
    .expect("the blocker");
    return destination;
}

/// The name of the launcher record both sites are about.
const THE_RECORD: &str = "own.launch";

/// A record that no install rewrites,
///  kept aside by a dead pass in a worktree with no Git directory,
///  is one event of level `error` carrying this file's tag and the service log's route.
#[test]
fn the_line_about_a_kept_record_with_no_git_directory_is_an_error_event_of_the_route() {
    let destination: PathBuf =
        a_record_a_dead_pass_left_aside("toolchain-kept-record-with-no-git-directory", false);
    let said: WhatOneEventSaid = the_one_event_of(|| {
        remove_what_no_install_rewrites(
            destination.as_path(),
            &[],
            &the_program_with_no_git_directory(),
        );
    });
    assert_eq!(
        said.level,
        Level::ERROR,
        "the line about a kept record is said at the error level, and this event was at {:?}",
        said.level
    );
    assert_eq!(
        said.tag, TAG,
        "the event does not carry this file's tag: {:?}",
        said.tag
    );
    assert_eq!(
        said.route, SERVICE_LOG_ROUTE,
        "the event does not carry the service log's route, so a person reading the journal by priority would not find \
         the line: {:?}",
        said.route
    );
    remove(destination.parent().expect("the fixture root"));
}

/// A record kept aside by a dead pass in a worktree whose own Git directory cannot take the notice
///  is one event of level `error` carrying this file's tag and the service log's route.
#[test]
fn the_line_about_a_kept_record_whose_notice_cannot_be_written_is_an_error_event_of_the_route() {
    let destination: PathBuf = a_record_a_dead_pass_left_aside(
        "toolchain-kept-record-whose-notice-cannot-be-written",
        true,
    );
    let said: WhatOneEventSaid = the_one_event_of(|| {
        remove_what_no_install_rewrites(
            destination.as_path(),
            &[],
            &the_program_that_refuses_the_write(),
        );
    });
    assert_eq!(
        said.level,
        Level::ERROR,
        "the line about a kept record is said at the error level, and this event was at {:?}",
        said.level
    );
    assert_eq!(
        said.tag, TAG,
        "the event does not carry this file's tag: {:?}",
        said.tag
    );
    assert_eq!(
        said.route, SERVICE_LOG_ROUTE,
        "the event does not carry the service log's route, so a person reading the journal by priority would not find \
         the line: {:?}",
        said.route
    );
    remove(destination.parent().expect("the fixture root"));
}

/// What:
///  The program's own part of a repair,
///  as a stand-in for a control whose subject is the library's lane:
///  it records every notice it is asked for and hands nothing of the relink,
///  which these controls never ask of it.
/// Why:
///  A control of the toolchain lane asks the library's repair,
///  and the library takes the program's part as a value;
///  a stand-in keeps the library's own test files naming no file of the program,
///  and what the program does with a notice is the program's own control's subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStandInForTheProgramsPart { recordANotice() { return { written: true }; } carryTheRelinkRecord() { return { kind: 'not-held', reason: 'a stand-in takes no record' }; } }
/// ```
/// What a stand-in answers when it is asked for a notice.
/// Why:
///  The two lines of the route are the answers `Ok(false)` and `Err`,
/// so a control picks the one its subject is about.
#[derive(Default)]
enum AnAnswerAboutTheNotice {
    /// The words were written.
    #[default]
    Written,
    /// The worktree holds no Git directory this release can read.
    NoGitDirectory,
    /// The write was refused.
    Refused,
}

#[derive(Default)]
struct AStandInForTheProgramsPart {
    /// The answer this value gives when it is asked for a notice.
    notice: AnAnswerAboutTheNotice,
}

impl crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair
    for AStandInForTheProgramsPart
{
    /// Hand nothing of the relink,
    /// which no control of this file asks for.
    fn carry_the_relink_record<'a>(
        &'a self,
        _request: &'a crate::repairing_installed_packages::package_repair_request::RepairRequest<'_>,
        _tools: &'a [&'a str],
        _steps: &'a crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::repairing_installed_packages::package_repair_the_programs_own_part::WhatTheCommitServiceAnswered,
                > + Send
                + 'a,
        >,
    >{
        return Box::pin(async move {
            return crate::repairing_installed_packages::package_repair_the_programs_own_part::WhatTheCommitServiceAnswered::NotHeld {
                reason: String::from("a stand-in takes no record"),
                queued: None,
            };
        });
    }

    /// Say that the words were written,
    /// because no control of this file reads them.
    fn record_a_notice(
        &self,
        _worktree: &std::path::Path,
        _id: &str,
        _text: &str,
    ) -> Result<bool, String> {
        return match self.notice {
            AnAnswerAboutTheNotice::Written => Ok(true),
            AnAnswerAboutTheNotice::NoGitDirectory => Ok(false),
            AnAnswerAboutTheNotice::Refused => Err(String::from("the disk refused it")),
        };
    }

    /// Hand no filling to the service,
    /// which no control of this file asks for.
    fn hand_the_cargo_filling_over<'a>(
        &'a self,
        _request: &'a crate::repairing_installed_packages::package_repair_request::RepairRequest<'_>,
        _entries: &'a [crate::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry],
        _common_dir: Option<&'a std::path::Path>,
        _steps: &'a crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::repairing_installed_packages::package_repair_report::Finding>
                + Send
                + 'a,
        >,
    > {
        return Box::pin(async move {
            return crate::repairing_installed_packages::package_repair_report::Finding {
                tool: crate::repairing_installed_packages::package_repair_report::Tool::Cargo,
                outcome: crate::repairing_installed_packages::package_repair_report::Outcome::Repaired {
                    detail: String::from("a stand-in hands no filling to the service"),
                    millis: 0,
                },
                note: None,
            };
        });
    }
}

/// What:
///  A worktree whose retired cache folders hold a launcher directory,
///  a program link and a launcher record is seen by
///  none of the repair's readers,
///  and the chromapm-named folders are seen.
/// Why:
///  Step two retired the older folder names,
///  so a worktree left with them must repair against the new folders alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(launchersDirectory(dest)).toBeUndefined()
/// expect(toolchainLinkFor(dest, 'cargo')).toBeUndefined()
/// expect(staleLaunchRecords(dest)).toEqual([])
/// ```
#[test]
fn the_repair_reads_only_the_chromapm_named_cache_folders() {
    let root: PathBuf = fixture("repair-retired-cache-folder-names");
    let destination: PathBuf = root.join("destination");
    let retired_bin: String = format!(".cache/{}-bin", ["toolchain"].join(""));
    let retired_launchers: String = format!(".cache/{}-launchers", ["toolchain"].join(""));
    let program: PathBuf = root.join("chromapm-program");
    std::fs::write(program.as_path(), b"").expect("program");
    std::fs::create_dir_all(destination.join(retired_bin.as_str()).as_path()).expect("retired bin");
    std::fs::write(destination.join(retired_bin.as_str()).join("chromapm"), b"")
        .expect("retired link");
    let retired_launcher_path: PathBuf = destination.join(retired_launchers.as_str());
    std::fs::create_dir_all(retired_launcher_path.as_path()).expect("retired launchers");
    std::fs::write(
        retired_launcher_path.join("chromapm.launch"),
        format!(
            "{{\"lockFile\":\"/other/chromapm.lock.json\",\"real\":\"{}\"}}",
            program.display()
        ),
    )
    .expect("retired record");
    assert!(launchers_directory(destination.as_path()).is_none());
    assert!(toolchain_link_for(destination.as_path(), "chromapm").is_none());
    assert!(stale_launch_records(destination.as_path()).is_empty());
    assert!(installed_program_of(destination.as_path()).is_none());
    std::fs::create_dir_all(destination.join(LAUNCHERS).as_path()).expect("new launchers");
    std::fs::write(
        destination.join(LAUNCHERS).join("chromapm.launch"),
        format!(
            "{{\"lockFile\":\"/other/chromapm.lock.json\",\"real\":\"{}\"}}",
            program.display()
        ),
    )
    .expect("new record");
    std::fs::create_dir_all(destination.join(".cache/chromapm-bin").as_path()).expect("new bin");
    std::fs::write(
        destination.join(".cache/chromapm-bin").join("chromapm"),
        b"",
    )
    .expect("new link");
    assert!(launchers_directory(destination.as_path()).is_some());
    assert!(toolchain_link_for(destination.as_path(), "chromapm").is_some());
    assert_eq!(stale_launch_records(destination.as_path()).len(), 1);
    assert_eq!(installed_program_of(destination.as_path()), Some(program));
}

/// What:
///  The program's part of one repair,
///  as the control that reads the service-log line for a worktree with no readable Git directory hands it:
///  the notice is not written and no reason is given.
/// Why:
///  That line is the library's answer to `Ok(false)`,
///  so the control's value is what puts the library in that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theProgramWithNoGitDirectory = () => ({ recordANotice: () => ({ written: false }) });
/// ```
fn the_program_with_no_git_directory() -> std::sync::Arc<
    dyn crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
>{
    return std::sync::Arc::new(AStandInForTheProgramsPart {
        notice: AnAnswerAboutTheNotice::NoGitDirectory,
    });
}

/// What:
///  The program's part of one repair,
///  as the control that reads the service-log line for a notice that could not be written hands it:
///  the write is refused with a reason.
/// Why:
///  That line is the library's answer to `Err`,
///  so the control's value is what puts the library in that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theProgramThatRefusesTheWrite = () => ({ recordANotice: () => { throw new Error('the disk refused it') } });
/// ```
fn the_program_that_refuses_the_write() -> std::sync::Arc<
    dyn crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
>{
    return std::sync::Arc::new(AStandInForTheProgramsPart {
        notice: AnAnswerAboutTheNotice::Refused,
    });
}
