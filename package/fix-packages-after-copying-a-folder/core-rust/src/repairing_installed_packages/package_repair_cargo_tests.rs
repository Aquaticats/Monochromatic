//! What:
//!  The Cargo repair's controls of a package Cargo cannot read:
//! a package broken in the source checkout and in the copy is passed over with one diagnostic line,
//! a package broken only in the copy is reported with a command naming a real member,
//!  and one repair of an add handles both in the same run.
//! Why:
//!  A copied folder that still holds a Cargo.toml whose manifest Cargo cannot read in the source either was
//! never made worse by the copy,
//!  so an add that printed a step for it gave advice that could not help and buried the real failures.
//! The controls read the findings through the repair's own renderer and the diagnostic line through a subscriber,
//!  so both the person's stream and that line are held to that rule.

/// Import the Cargo repair's awaited face,
/// which one call of an add runs.
use super::repair_cargo_awaiting;
/// Import the tag the Cargo repair's lines carry.
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::TAG;
/// Import the search for a manifest above the worktree,
/// whose end a control names.
use crate::repairing_installed_packages::package_repair_cargo_look_split::has_manifest_above_worktree;
/// Import the report values and renderer these controls read.
use crate::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
    render,
};
/// Import what one repair is asked and the environment its tools read.
use crate::repairing_installed_packages::package_repair_request::{
    CommonDirectoryAskedAtMostOnce,
    RepairEnvironment,
    RepairRequest,
    RepairSwitch,
};
/// Import the step record one repair measures its work in.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the program's own part of a repair,
/// which this control's failing packages never ask for.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import the disposable folder helpers that own a fixture and remove it.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
/// Import the writer that publishes an executable fixture program race-free.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
/// Import the borrowed and owned paths a scene and its manifests are made from.
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared cell the recording subscriber fills while a control runs.
use std::sync::{
    Arc,
    Mutex,
};
/// Import the clock type of the bounds these controls give a tool.
use std::time::Duration;
/// Import the field visitor a subscriber uses to read an event's text fields.
use tracing::field::{
    Field,
    Visit,
};
/// Import the span identifier the tracer's subscriber trait requires.
use tracing::span::Id;
/// Import the event,
/// level,
/// metadata and subscriber types the recorder implements.
use tracing::{
    Event,
    Level,
    Metadata,
    Subscriber,
};

/// A quiet window longer than any fake cargo run in these controls takes.
const A_WINDOW_NO_FAKE_CARGO_REACHES: Duration = Duration::from_secs(60);

/// A connected window whose value only fills the environment's required field.
const A_CONNECTED_WINDOW: Duration = Duration::from_secs(150);

/// The overall ceiling no fake cargo run in these controls reaches.
const A_CEILING_NO_FAKE_CARGO_REACHES: Duration = Duration::from_secs(60);

/// The delay at which a tool would be announced,
/// which no control waits out.
const NO_NOTICE_INSIDE_A_CONTROL: Duration = Duration::from_secs(3600);

/// The bound a fake cargo's start answers within.
const A_START_NO_FAKE_CARGO_REACHES: Duration = Duration::from_secs(60);

/// The bound a notice's write gets,
/// which no control fills.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: Duration = Duration::from_millis(250);

/// What one event said,
/// in the fields these controls judge.
#[derive(Clone, Debug)]
struct ASaidEvent {
    /// The level the event was recorded at.
    level: Level,
    /// The tag field the event carried.
    tag: String,
    /// The route field the event carried.
    route: String,
    /// The message field the event carried.
    message: String,
}

/// The text fields one event hands a subscriber.
#[derive(Default)]
struct TheFieldsOfAnEvent {
    /// The event's tag,
    /// or the empty text when it stated none.
    tag: String,
    /// The event's route,
    /// or the empty text when it stated none.
    route: String,
    /// The event's message,
    /// or the empty text when it stated none.
    message: String,
}

impl Visit for TheFieldsOfAnEvent {
    fn record_str(
        &mut self,
        field: &Field,
        value: &str,
    ) {
        match field.name() {
            "tag" => self.tag = String::from(value),
            "route" => self.route = String::from(value),
            "message" => self.message = String::from(value),
            _ => {}
        }
    }

    fn record_debug(
        &mut self,
        field: &Field,
        value: &dyn std::fmt::Debug,
    ) {
        if field.name() == "message" {
            self.message = format!("{value:?}");
        }
    }
}

/// A subscriber that records every event said on its thread.
struct ARecordingSubscriber {
    /// The events recorded so far,
    /// shared with the control that reads them.
    said: Arc<Mutex<Vec<ASaidEvent>>>,
}

impl Subscriber for ARecordingSubscriber {
    fn enabled(
        &self,
        _metadata: &Metadata<'_>,
    ) -> bool {
        return true;
    }

    fn new_span(
        &self,
        _span: &tracing::span::Attributes<'_>,
    ) -> Id {
        return Id::from_u64(1);
    }

    fn record(
        &self,
        _span: &Id,
        _values: &tracing::span::Record<'_>,
    ) {
    }

    fn record_follows_from(
        &self,
        _span: &Id,
        _follows: &Id,
    ) {
    }

    fn event(
        &self,
        event: &Event<'_>,
    ) {
        let mut fields: TheFieldsOfAnEvent = TheFieldsOfAnEvent::default();
        event.record(&mut fields);
        let mut said = self
            .said
            .lock()
            .expect("the record of this control's events");
        said.push(ASaidEvent {
            level: *event.metadata().level(),
            tag: fields.tag,
            route: fields.route,
            message: fields.message,
        });
    }

    fn enter(
        &self,
        _span: &Id,
    ) {
    }

    fn exit(
        &self,
        _span: &Id,
    ) {
    }
}

/// What:
///  Run one body with a subscriber of its own and answer what it returned and every event it said.
/// Why:
/// The body runs on the current thread's runtime,
/// so its events reach this thread's subscriber and no
///  process-wide state is changed for the other controls of a threaded run.
fn events_of<T>(body: impl FnOnce() -> T) -> (T, Vec<ASaidEvent>) {
    let said: Arc<Mutex<Vec<ASaidEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let subscriber: ARecordingSubscriber = ARecordingSubscriber {
        said: Arc::clone(&said),
    };
    let outcome: T = tracing::subscriber::with_default(subscriber, body);
    let recorded: Vec<ASaidEvent> = said
        .lock()
        .expect("the record of this control's events")
        .clone();
    return (outcome, recorded);
}

/// What:
/// One scene of a Cargo repair:
/// its roots,
/// its fixture program and the manifests one add would list.
/// Why:
///  Three controls share the same fixture shape and differ only in which packages are broken and where.
struct Scene {
    /// The disposable root that holds both checkouts and the bin directory.
    root: PathBuf,
    /// The source checkout,
    /// canonicalized so fixture paths match a tool's working directory.
    source: PathBuf,
    /// The copied worktree,
    /// canonicalized so fixture paths match a tool's working directory.
    destination: PathBuf,
    /// The directory holding the fixture cargo program.
    bin: PathBuf,
    /// The file every fake cargo call appends its arguments and working directory to.
    calls: PathBuf,
    /// The directories of the copied manifests,
    /// as Git's listing would give them.
    manifest_directories: Vec<PathBuf>,
}

/// What:
///  Make a scene with one manifest directory in the copy and its source counterpart.
/// Why:
///  The fake cargo reads the working directory to tell a source call from a copy call and to answer
///  each package with the state the control asks for.
fn cargo_repair_scene(
    name: &str,
    packages: &[&str],
) -> Scene {
    let root: PathBuf = fixture(name);
    let named_source: PathBuf = root.join("source");
    let named_destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    for directory in [&named_source, &named_destination, &bin] {
        std::fs::create_dir_all(directory.as_path()).expect("the scene directory");
    }
    let source: PathBuf =
        std::fs::canonicalize(named_source.as_path()).expect("the canonical source root");
    let destination: PathBuf =
        std::fs::canonicalize(named_destination.as_path()).expect("the canonical copy root");
    let mut manifest_directories: Vec<PathBuf> = Vec::new();
    for package in packages {
        for checkout in [&source, &destination] {
            let package_directory: PathBuf = checkout.join(package);
            std::fs::create_dir_all(package_directory.as_path()).expect("the package directory");
            std::fs::write(
                package_directory.join("Cargo.toml"),
                b"[package]\nname = \"fixture\"\n",
            )
            .expect("the package manifest");
        }
        manifest_directories.push(destination.join(package));
    }
    let calls: PathBuf = root.join("calls");
    // What: a fake cargo that records every run and answers by the package it was started in.
    // Why:  Each broken package needs its copy to fail for a reason the control chooses,
    //       and one package's source to answer metadata naming a real member.
    // The failure text is a stand-in for Cargo's output,
    // not a capture: these controls judge
    // which directory was asked and when,
    // not Cargo's own wording.
    let script: String = format!(
        "#!/bin/sh\nprintf '%s | %s\\n' \"$*\" \"$(pwd -P)\" >> '{calls}'\nhere=$(pwd -P)\ncase \"$here\" in\n  '{source}/broken-in-both')\n    printf 'error: failed to read `%s/missing/Cargo.toml`\\n' \"$here\" >&2\n    exit 101\n    ;;\n  '{destination}/broken-in-both')\n    printf 'error: failed to read `%s/missing/Cargo.toml`\\n' \"$here\" >&2\n    exit 101\n    ;;\n  '{destination}/broken-only-here')\n    printf 'error: failed to read `%s/only-here/Cargo.toml`\\n' \"$here\" >&2\n    exit 101\n    ;;\n  '{source}/broken-only-here')\n    printf '{{\"packages\":[{{\"name\":\"real-member\"}}],\"workspace_root\":\"%s\",\"build_directory\":\"%s/target\",\"target_directory\":\"%s/target\"}}\\n' \"$here\" \"$here\" \"$here\"\n    ;;\n  *)\n    printf '{{\"packages\":[{{\"name\":\"healthy-member\"}}],\"workspace_root\":\"%s\",\"build_directory\":\"%s/target\",\"target_directory\":\"%s/target\"}}\\n' \"$here\" \"$here\" \"$here\"\n    ;;\nesac\n",
        calls = calls.display(),
        source = source.display(),
        destination = destination.display(),
    );
    executable(bin.join("cargo").as_path(), script.as_bytes());
    return Scene {
        root,
        source,
        destination,
        bin,
        calls,
        manifest_directories,
    };
}

/// What:
///  The program's own part of a repair that these controls' broken packages never reach.
/// Why:
///  The repair takes the program's part as a value;
///  every package in these controls either fails metadata
///  or has no build directory to hand over,
/// so each method here only keeps the trait complete.
struct NoFillingIsHandedOver;

impl TheProgramsOwnPartOfARepair for NoFillingIsHandedOver {
    fn carry_the_relink_record<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        _tools: &'a [&'a str],
        _steps: &'a StepTimesMeasured,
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
                reason: String::from("this control hands nothing over"),
                queued: None,
            };
        });
    }

    fn record_a_notice(
        &self,
        _worktree: &Path,
        _id: &str,
        _text: &str,
    ) -> Result<bool, String> {
        return Ok(false);
    }

    fn hand_the_cargo_filling_over<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        _entries: &'a [crate::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry],
        _common_dir: Option<&'a Path>,
        _steps: &'a StepTimesMeasured,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Finding> + Send + 'a>> {
        return Box::pin(async move {
            return Finding {
                tool: Tool::Cargo,
                outcome: Outcome::Repaired {
                    detail: String::from("no filling was handed over"),
                    millis: 0,
                },
                note: None,
            };
        });
    }
}

/// The answer of an ask for the common Git directory,
/// which these controls' repairs never use.
async fn no_common_directory() -> Result<PathBuf, String> {
    return Err(String::from("this control has no common directory"));
}

/// The exclusive write a repair takes,
/// which these controls never call.
fn unused_exclusive_write(
    _path: &Path,
    _bytes: &[u8],
) -> std::io::Result<()> {
    return Ok(());
}

/// The path encoder a repair takes,
/// which these controls never call.
fn encoded_name_of(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// What:
/// Run one Cargo repair of the scene and answer its findings,
/// the events it said and its cargo calls.
/// Why:
/// The findings are rendered through the repair's own renderer,
/// so a notice is judged as the person reads it,
///  and the call record says which questions the repair asked the source checkout.
fn run_cargo_repair(scene: &Scene) -> (Vec<Finding>, Vec<ASaidEvent>, String) {
    let common_directory: CommonDirectoryAskedAtMostOnce =
        CommonDirectoryAskedAtMostOnce::of(Box::new(|| return Box::pin(no_common_directory())));
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(scene.bin.clone().into_os_string()),
        quiet_window: A_WINDOW_NO_FAKE_CARGO_REACHES,
        connected_window: A_CONNECTED_WINDOW,
        ceiling: A_CEILING_NO_FAKE_CARGO_REACHES,
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_FAKE_CARGO_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        workers: 2,
        cargo_build_environment_is_set: false,
        last_folder_searched_for_a_manifest_above: None,
        start_directory: Ok(scene.root.clone()),
    };
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(scene.manifest_directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: scene.source.as_path(),
        destination: scene.destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: unused_exclusive_write,
        encoded_name_of_a_path: encoded_name_of,
    };
    let steps: StepTimesMeasured = StepTimesMeasured::default();
    let program: Arc<dyn TheProgramsOwnPartOfARepair> = Arc::new(NoFillingIsHandedOver);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the control's current-thread runtime starts");
    let (findings, events): (Vec<Finding>, Vec<ASaidEvent>) = events_of(|| {
        return runtime.block_on(repair_cargo_awaiting(&request, &steps, &program));
    });
    let calls: String = std::fs::read_to_string(scene.calls.as_path()).unwrap_or_default();
    return (findings, events, calls);
}

/// What:
///  The call record's number of cargo metadata runs made in one directory.
/// Why:
///  A control shows that the source question is asked once for a failed copy package and that the ordinary
///  package whose copy metadata succeeds is asked nothing extra in the source.
fn metadata_runs_in(
    calls: &str,
    directory: &Path,
) -> usize {
    let expected_end: String = format!("| {}", directory.display());
    return calls
        .lines()
        .filter(|line: &&str| {
            return line.starts_with("metadata ") && line.ends_with(expected_end.as_str());
        })
        .count();
}

/// The lines that say a package was passed over.
fn passed_over_lines(events: &[ASaidEvent]) -> Vec<&ASaidEvent> {
    return events
        .iter()
        .filter(|event: &&ASaidEvent| {
            return event.message.contains("passed over the Cargo package");
        })
        .collect();
}

/// A package broken in the source checkout and in the copy prints no notice,
/// asks the source once,
/// and writes one diagnostic line naming the package and its reason.
#[test]
fn a_package_broken_in_the_source_and_in_the_copy_is_passed_over_with_one_diagnostic_line() {
    let scene: Scene = cargo_repair_scene("cargo-repair-broken-both", &["broken-in-both"]);
    let package: PathBuf = scene.destination.join("broken-in-both");
    let source_package: PathBuf = scene.source.join("broken-in-both");
    let (findings, events, calls): (Vec<Finding>, Vec<ASaidEvent>, String) =
        run_cargo_repair(&scene);
    let printed: String = render(scene.destination.as_path(), findings.as_slice(), false);
    assert_eq!(
        findings.len(),
        0,
        "a package broken in the source and in the copy is passed over, so it has no finding: {findings:?}\n{printed}\n{calls}"
    );
    assert_eq!(printed, "", "the person reads no notice for it: {printed}");
    let passed_over: Vec<&ASaidEvent> = passed_over_lines(events.as_slice());
    assert_eq!(
        passed_over.len(),
        1,
        "one diagnostic line is written for the passed-over package: {events:?}\n{calls}"
    );
    assert_eq!(
        passed_over[0].level,
        Level::DEBUG,
        "the diagnostic line is shown by the verbose switch alone: {:?}",
        passed_over[0]
    );
    assert_eq!(
        passed_over[0].tag, TAG,
        "the diagnostic line carries the repair's tag: {:?}",
        passed_over[0]
    );
    assert_eq!(
        passed_over[0].route, "",
        "the diagnostic line states no route, because an add prints a line of the service log's route to the person: {:?}",
        passed_over[0]
    );
    assert!(
        passed_over[0]
            .message
            .contains(package.to_str().expect("utf8"))
            && passed_over[0].message.contains("failed to read")
            && passed_over[0].message.lines().count() == 1,
        "the diagnostic line names the package and the reason on one line: {:?}",
        passed_over[0]
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), package.as_path()),
        1,
        "the copy's metadata was asked once: {calls}"
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), source_package.as_path()),
        1,
        "the source's metadata was asked once, after the copy failed: {calls}"
    );
    remove(scene.root.as_path());
}

/// A package broken only in the copy is still reported,
/// and its command names a real member from the source.
#[test]
fn a_package_broken_only_in_the_copy_keeps_its_notice_with_a_real_member() {
    let scene: Scene = cargo_repair_scene("cargo-repair-broken-only-here", &["broken-only-here"]);
    let package: PathBuf = scene.destination.join("broken-only-here");
    let source_package: PathBuf = scene.source.join("broken-only-here");
    let (findings, events, calls): (Vec<Finding>, Vec<ASaidEvent>, String) =
        run_cargo_repair(&scene);
    let printed: String = render(scene.destination.as_path(), findings.as_slice(), false);
    assert_eq!(
        findings.len(),
        1,
        "a package Cargo reads in the source and not in the copy is still reported: {findings:?}\n{printed}\n{calls}"
    );
    assert_eq!(printed.lines().count(), 1, "one notice line: {printed}");
    assert!(
        printed.contains("still needs one step"),
        "the notice is the report's pending line: {printed}"
    );
    assert!(
        printed.contains("--package real-member"),
        "the advice names a real member of the workspace: {printed}"
    );
    assert!(
        !printed.contains("<member>"),
        "the advice holds no placeholder a person cannot paste: {printed}"
    );
    let passed_over: Vec<&ASaidEvent> = passed_over_lines(events.as_slice());
    assert_eq!(
        passed_over.len(),
        0,
        "a package that is reported writes no passed-over diagnostic line: {events:?}"
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), package.as_path()),
        1,
        "the copy's metadata was asked once: {calls}"
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), source_package.as_path()),
        1,
        "the source's metadata was asked once, to name the member: {calls}"
    );
    remove(scene.root.as_path());
}

/// One add with both kinds of broken package reports only the copy-broken one,
/// passes the other over with one diagnostic line,
/// and asks no source question for a healthy package whose copy metadata succeeded.
#[test]
fn one_add_reports_the_copy_broken_package_and_passes_the_source_broken_one_over() {
    let scene: Scene = cargo_repair_scene(
        "cargo-repair-both-kinds",
        &["broken-in-both", "broken-only-here", "healthy"],
    );
    let copy_broken_both: PathBuf = scene.destination.join("broken-in-both");
    let source_broken_both: PathBuf = scene.source.join("broken-in-both");
    let copy_broken_only_here: PathBuf = scene.destination.join("broken-only-here");
    let source_broken_only_here: PathBuf = scene.source.join("broken-only-here");
    let copy_healthy: PathBuf = scene.destination.join("healthy");
    let source_healthy: PathBuf = scene.source.join("healthy");
    std::fs::remove_dir_all(source_healthy.as_path())
        .expect("the healthy package has no source counterpart");
    let (findings, events, calls): (Vec<Finding>, Vec<ASaidEvent>, String) =
        run_cargo_repair(&scene);
    let printed: String = render(scene.destination.as_path(), findings.as_slice(), false);
    assert_eq!(
        findings.len(),
        1,
        "one add reports the package broken only in the copy and passes the other over: {findings:?}\n{printed}\n{calls}"
    );
    assert_eq!(printed.lines().count(), 1, "one notice line: {printed}");
    assert!(
        printed.contains("--package real-member"),
        "the notice's advice names the real member: {printed}"
    );
    assert!(
        !printed.contains("<member>") && !printed.contains("broken-in-both"),
        "the source-broken package appears in no notice: {printed}"
    );
    let passed_over: Vec<&ASaidEvent> = passed_over_lines(events.as_slice());
    assert_eq!(
        passed_over.len(),
        1,
        "one diagnostic line is written for the one passed-over package: {events:?}\n{calls}"
    );
    assert!(
        passed_over[0]
            .message
            .contains(copy_broken_both.to_str().expect("utf8")),
        "the diagnostic line names the passed-over package: {:?}",
        passed_over[0]
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), copy_broken_both.as_path()),
        1,
        "the passed-over package's copy metadata was asked once: {calls}"
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), source_broken_both.as_path()),
        1,
        "the passed-over package's source metadata was asked once: {calls}"
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), copy_broken_only_here.as_path()),
        1,
        "the copy-broken package's copy metadata was asked once: {calls}"
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), source_broken_only_here.as_path()),
        1,
        "the copy-broken package's source metadata was asked once: {calls}"
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), copy_healthy.as_path()),
        1,
        "the healthy package's copy metadata was asked once: {calls}"
    );
    assert_eq!(
        metadata_runs_in(calls.as_str(), source_healthy.as_path()),
        0,
        "a healthy package whose copy metadata succeeded asks the source nothing for this check: {calls}"
    );
    remove(scene.root.as_path());
}

/// A manifest above the last folder looked into is not seen,
/// one in that folder is,
/// and without a last folder the search goes on above it.
#[test]
fn the_search_for_a_manifest_above_ends_at_the_folder_a_control_names() {
    let scene: Scene = cargo_repair_scene("cargo-repair-manifest-above", &[]);
    let root: PathBuf = std::fs::canonicalize(scene.root.as_path()).expect("the canonical root");
    let inner: PathBuf = root.join("inner");
    let worktree: PathBuf = inner.join("worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    std::fs::write(root.join("Cargo.toml"), b"[workspace]\n").expect("the manifest above");
    assert!(
        !has_manifest_above_worktree(worktree.as_path(), Some(inner.as_path())),
        "a manifest above the last folder is not looked for"
    );
    assert!(
        has_manifest_above_worktree(worktree.as_path(), Some(root.as_path())),
        "a manifest in the last folder is seen"
    );
    assert!(
        has_manifest_above_worktree(worktree.as_path(), None),
        "without a last folder the search goes on above it"
    );
    remove(scene.root.as_path());
}
