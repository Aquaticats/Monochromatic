//! Controls for a service whose branch write does not return:
//! the owner,
//! 2026-11-04,
//! "Never cut a branch write (Recommended)",
//! whose option read "a truly hung write keeps the service busy,
//! and later commits fail at their own 20-minute ceiling with an error naming it".
//! The write here waits for a release file instead of hanging for good,
//! so every control ends in seconds and leaves no process behind;
//! the ceilings of the clients are seconds too.

use super::tests::{
    World,
    land_with_failed_index,
    request,
    world,
};
use super::*;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_send_and_wait::submit;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_request_came_to::Submitted;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server::serve;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_serve_settings::ServeSettings;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_alive::while_test_lives;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use std::io::Write;
use std::os::unix::net::UnixListener;
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

/// The most a control waits for anything:
/// far beyond what a healthy run needs,
/// so only a hang reaches it.
pub(crate) const PATIENCE: Duration = Duration::from_secs(60);

/// How long the service's write runs before the service calls it stuck:
/// short,
/// so the controls need not wait a minute.
const STUCK_AFTER: Duration = Duration::from_secs(1);

/// The ceiling the second client gives the service's answer:
/// short,
/// so the control ends in moments.
const SECOND_CEILING: Duration = Duration::from_secs(2);

/// The ceiling the client inside the write gives the service's answer:
/// past the moment the service tells it,
/// which is the stuck threshold of the control plus up to one beat after the write began.
const INSIDE_CEILING: Duration = Duration::from_secs(5);

/// The ceiling the second client gives the service's answer to its withdrawal:
/// far past the control's own length,
/// so an answer
/// that arrives in seconds is the early answer,
/// not the ceiling.
const SECOND_WITHDRAWAL: Duration = Duration::from_secs(45);

/// The words a client is told when its own request is inside the service's write,
/// which the controls of this module count.
const INSIDE_THE_WRITE: &str = "this commit is inside a write of the commit service";

/// What:
///  The longest a control waits for that notice:
///  thirty times the wait the notice itself waits for before the person's wait has mattered,
///  which is `STUCK_AFTER`.
/// Why:
///  A notice is said only after the service's beat has read the journal and answered,
///  and after the client's own thread has taken its next look,
///  so a journal read that waits on storage,
///  and a host shared with other controls,
///  can each hold it for seconds.
///  A control whose own wait is one ceiling away from the notice's own bound loses the notice instead,
///  and which look it happened to take then decides what its person is told (issue 6524,
///  and the shape of issue 6519's control,
///  which waits thirty times the notice's own bound).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTICE_DUE_BY = STUCK_AFTER * 30; // the control's wait, never the notice's own promise
/// ```
const NOTICE_DUE_BY: Duration = STUCK_AFTER.saturating_mul(30);

/// A Git whose reference update of the landing (`update-ref --stdin`) touches `entered`,
/// then waits until `release` exists,
/// then does what the real one does.
/// It gives up on its own when the test is gone.
fn git_that_holds_the_branch_write(world: &World) -> (PathBuf, PathBuf, PathBuf) {
    let entered: PathBuf = world.root.join("write-entered");
    let release: PathBuf = world.root.join("write-release");
    let program: PathBuf = world.root.join("holding-update-ref-git");
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *\" update-ref -m \"*)\n    : > '{entered}'\n    while [ ! -e '{release}' ] && {alive}; do sleep 0.05; done\n    exec '{real}' \"$@\";;\n  *) exec '{real}' \"$@\";;\nesac\n",
        entered = entered.display(),
        release = release.display(),
        alive = while_test_lives(world.root.as_path()),
        real = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT
    );
    std::fs::write(&program, script).expect("script");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    return (program, entered, release);
}

/// The name of the socket inside its folder:
/// one byte,
/// so the path one socket address carries keeps that byte and the separator before it for the socket itself.
const SOCKET_NAME: &str = "s";

/// What:
///  A folder one socket's path fits in,
///  made and removed by this test thread's fixtures.
/// Why:
///   One socket address carries `LONGEST_SOCKET_PATH` bytes of path:
///  107,
///  which is `sun_path`'s 108 bytes less the zero that ends the name,
///  and the fixture folders this package makes under the build directory are far longer than that,
///  so the folder stands in a place this account offers for short names.
///  `runtime_directory_parent` picks that place,
///  names the folder with a random token and makes it exclusively,
///  and hands it to the thread's fixtures,
///  which remove it however this control ends,
///  a panic included:
///  the helper this replaced read the process's real home and put `hw-<process id>-<name>` under it,
///  which no control removed,
///  so every control that panicked or failed left its folder and its socket behind (issue 6561).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = runtimeDirectoryParent(`hw-${name}`, LONGEST_SOCKET_PATH - (1 + SOCKET_NAME.length));
/// ```
fn socket_folder(name: &str) -> PathBuf {
    // What: the most bytes the folder may take,
    //  while the socket's own name and the separator before it still fit in the path one socket address carries.
    // Why: a folder longer than this leaves the socket's name nowhere to end,
    //  and the kernel refuses that path when the control binds it.
    let longest: usize =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::LONGEST_SOCKET_PATH - (1 + SOCKET_NAME.len());
    // What: the folder's own name carries the control's name,
    //  so a person who finds one knows which control made it;
    //  `runtime_directory_parent` adds six random digits of its own,
    //  so two runs never meet in one folder.
    // Why: the name a leftover folder carries is what a person reads to know where it came from.
    let prefix: String = format!("hw-{name}");
    // What: `&prefix` is a borrowed view of the text,
    //  which the chooser reads and does not keep.
    // Why: the chooser takes borrowed text,
    //  and the folder it answers with is already this thread's fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runtimeDirectoryParent(prefix, longest);
    // ```
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_parent(&prefix, longest);
}

/// A service on a socket of its own,
/// serving on a thread until the control ends.
pub(super) struct Serving {
    /// Where the clients connect.
    /// Its folder is one this thread's fixtures made,
    /// and they remove it when the thread ends.
    socket: PathBuf,
}

/// Start the service of `context` with the stuck threshold of the controls.
fn serve_on_a_thread(
    context: LandContext,
    name: &str,
) -> Serving {
    return serve_on_a_thread_stuck_after(context, name, STUCK_AFTER);
}

/// Start the service of `context` with the given threshold after which a write counts as stuck.
fn serve_on_a_thread_stuck_after(
    context: LandContext,
    name: &str,
    stuck_after: Duration,
) -> Serving {
    let mut settings: ServeSettings = ServeSettings::new(PATIENCE);
    settings.stuck_after = stuck_after;
    return serve_on_a_thread_with_settings(context, name, settings);
}

/// Start the service of `context` with the settings of the run,
/// which a control shortens so it ends in seconds.
pub(super) fn serve_on_a_thread_with_settings(
    context: LandContext,
    name: &str,
    settings: ServeSettings,
) -> Serving {
    let directory: PathBuf = socket_folder(name);
    let socket: PathBuf = directory.join(SOCKET_NAME);
    let listener: UnixListener = UnixListener::bind(&socket).expect("bind");
    std::thread::spawn(move || {
        serve(listener, &context, &settings);
    });
    return Serving {
        socket,
    };
}

/// A client of the service with the given ceilings.
pub(crate) fn client(
    serving: &Serving,
    answer_ceiling: Duration,
    withdraw_ceiling: Duration,
) -> ClientConfig {
    return client_with_extra_wait(
        serving,
        answer_ceiling,
        withdraw_ceiling,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT,
    );
}

/// A client of the service with the given ceilings and the given extra wait for a request inside the branch write.
fn client_with_extra_wait(
    serving: &Serving,
    answer_ceiling: Duration,
    withdraw_ceiling: Duration,
    extra_wait: Duration,
) -> ClientConfig {
    return ClientConfig {
        started_by_this_command: false,
        address: Bind::Path(serving.socket.clone()),
        activation: Activation::Managed,
        start_wait: PATIENCE,
        heartbeat_silence: PATIENCE,
        start_watch: None,
        keep_fresh: None,
        answer_ceiling,
        withdraw_ceiling,
        waiting_notice_after: PATIENCE,
        extra_wait,
        start_ceiling: PATIENCE,
    };
}

/// A client running on a thread of its own,
/// which is waited for no longer than `PATIENCE`,
/// so a regression that waits for ever fails the control and does not hang it.
pub(super) struct Submitting {
    /// Where the client sends what it ended with and printed.
    ended: std::sync::mpsc::Receiver<(Result<Submitted, ClientFailure>, String)>,
    /// What the client has said so far,
    /// which a control reads while the client still waits.
    pub(super) told: Told,
}

impl Submitting {
    /// What the client ended with and printed,
    /// or an error when it was still waiting after `PATIENCE`.
    pub(crate) fn join(self) -> Result<(Result<Submitted, ClientFailure>, String), String> {
        return self.ended.recv_timeout(PATIENCE).map_err(|_| {
            return String::from("the client was still waiting after the longest a control waits");
        });
    }
}

/// What:
///  Where a client's notices are kept while it waits:
///  one list the client writes into and the control reads,
///  so the control can see that its person was told before the wait ended.
/// Why:
///  A notice is worth its line only while the wait is still on,
///  and the `String` a client ends with arrives too late to tell a person told at the start from one told at the
///  ceiling;
///  the sibling a reader might expect is that `String`,
///  which says what was said and never when.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const told = new Told(); // told.text() while the client still waits, and the same text after it ends
/// ```
#[derive(Clone)]
pub(super) struct Told(Arc<Mutex<Vec<u8>>>);

impl Told {
    /// An empty list of notices.
    fn new() -> Told {
        return Told(Arc::new(Mutex::new(Vec::new())));
    }

    /// Everything said so far.
    fn text(&self) -> String {
        let said: Vec<u8> = self
            .0
            .lock()
            .expect("the notices of a client are kept here")
            .clone();
        return String::from_utf8(said).expect("a client's notices are UTF-8");
    }
}

impl Write for Told {
    /// Appends one notice.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.0
            .lock()
            .expect("the notices of a client are kept here")
            .extend_from_slice(bytes);
        return Ok(bytes.len());
    }

    /// Nothing is held back:
    /// a notice is complete as soon as it is written.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// A client that submits `request` on a thread of its own,
/// whose notices the caller can read while it waits.
pub(super) fn submit_on_a_thread(
    config: ClientConfig,
    request: CommitRequest,
) -> Submitting {
    let (sender, ended) = std::sync::mpsc::channel();
    let told: Told = Told::new();
    let writing: Told = told.clone();
    std::thread::spawn(move || {
        let mut notices: Told = writing;
        let answered = submit(&config, &request, &mut notices);
        let _sent = sender.send((answered, notices.text()));
    });
    return Submitting {
        ended,
        told,
    };
}

/// Waits until the client has said `wanted`,
/// and fails at `bound` with everything it did say.
fn wait_until_told(
    told: &Told,
    wanted: &str,
    bound: Duration,
) {
    let began: Instant = Instant::now();
    loop {
        let said: String = told.text();
        if said.contains(wanted) {
            return;
        }
        assert!(
            began.elapsed() < bound,
            "the client never said {wanted:?} within {bound:?}: {said}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Waits until `path` exists.
fn wait_for(path: &Path) {
    let began: Instant = Instant::now();
    while !path.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "{} never appeared",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Waits until the service has finished with the batches it landed:
/// none is open,
/// its markers are gone and the index lock is given up.
/// The service goes on working in the fixture after the answer (the index build,
/// the records),
/// and a fixture removed under it is not empty when the removal reaches it.
pub(super) fn wait_until_settled(world: &World) {
    let began: Instant = Instant::now();
    loop {
        let open: usize =
            crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::list_intents(
                world.context.journal.as_path(),
                crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION,
            )
            .len();
        // The landing thread removes the markers of its group after it has answered.
        // A withdrawal's tombstone stays by design; what must be gone is a request still marked as the landing thread's, and the step.
        let marked: bool =
            std::fs::read_dir(world.context.journal.join("busy")).is_ok_and(|entries| {
                return entries.flatten().any(|entry| {
                    return entry.file_name() == "step"
                        || std::fs::read_to_string(entry.path()).is_ok_and(|content| {
                            return content == "landing";
                        });
                });
            });
        if open == 0 && !marked && !world.repo.join(".git/index.lock").exists() {
            break;
        }
        assert!(
            began.elapsed() < PATIENCE,
            "the service never finished with its batches"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // The after-commit work (push, upkeep) of the last landing starts a moment after the answer.
    std::thread::sleep(Duration::from_millis(500));
}

/// The subjects on the branch after `base`,
/// oldest first.
fn subjects_since(
    world: &World,
    base: &str,
) -> String {
    return git_text(
        world.repo.as_path(),
        &[
            "log",
            "--reverse",
            "--format=%s",
            format!("{base}..HEAD").as_str(),
        ],
    );
}

/// What:
///  `steps_of(world, serving)` is the control's own reading of the instants its fixture's steps were reached:
///  one line per step,
///  each with the milliseconds since the first of them,
///  and the scope each was recorded under cut to the part that names the fixture.
/// Why:
///   A control that fails in a run of many threads of one process has to say which step was late,
///   and the words of a failure alone cannot say it:
///   the steps are read here,
///  from the monotonic clock the steps themselves recorded,
///   and never from a line of the service's log
///   (`doc/troubleshooting/git-policy-cli-the-module-service-land-threaded-run-on-one-processor.md`).
///   The four scopes are the fixture's own:
///  the socket its clients reach,
///   the journal its service keeps,
///   the board folder inside that journal,
///   and the repository its requests name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stepsOf(world, serving) // '+0.000 fixture/first-sent\n+0.004 client/greeted\n...'
/// ```
fn steps_of(
    world: &World,
    serving: &Serving,
) -> String {
    // What: The folder the landing's board keeps its records in, which is the journal's `busy` folder.
    // Why:  The service's connection tasks and its landing record their steps under it, and a control reads them and its
    //       journal's own steps together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const board = join(world.context.journal, 'busy');
    // ```
    let board: PathBuf = world.context.journal.join("busy");
    // What: The scopes this fixture's steps are recorded under, in the order a reader meets them.
    // Why:  A step of any other control's fixture is under a path this list does not hold, so it never reaches this answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scopes = [serving.socket, world.context.journal, board, world.repo, world.root];
    // ```
    // What: The five scopes of this fixture, and the one no fixture holds, which carries why a connection of this process
    //       ended.
    // Why:  A read that answered nothing knows no socket, so the reason it ended is kept under that scope; a reader of a red
    //       has to see it beside this fixture's own steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scopes = [serving.socket, journal, board, world.repo, world.root, 'no-fixture/a-connection-that-ended'];
    // ```
    let no_fixture: &Path = Path::new("no-fixture/a-connection-that-ended");
    let scopes: [&Path; 6] = [
        serving.socket.as_path(),
        world.context.journal.as_path(),
        board.as_path(),
        world.repo.as_path(),
        world.root.as_path(),
        no_fixture,
    ];
    // What: The steps of those scopes, oldest first.
    // Why:  The first of them is the instant every later one is printed as an offset from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = stepsOfTheScopes(scopes);
    // ```
    let steps: Vec<(Instant, String, String)> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::kept::steps_of_the_scopes(&scopes[..]);
    // What: The first step of the fixture, or nothing when no step of it was recorded at all.
    // Why:  A control that recorded no step says so rather than printing an empty timeline that reads like a fixture that
    //       did nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = steps[0];
    // if (first === undefined) return 'the fixture recorded no steps';
    // ```
    let Some(first) = steps.first() else {
        return String::from("the fixture recorded no steps");
    };
    // What: The lines of the timeline, one per step, filled below.
    // Why:  One string is what a failure message carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = [];
    // ```
    let mut lines: Vec<String> = Vec::with_capacity(steps.len());
    for (at, scope, name) in &steps {
        // What: The milliseconds from the fixture's first step to this one, as one decimal.
        // Why:  The whole measurement is a difference of two of these, so the unit and its precision are stated here once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const offset = (at - first.at) / 1e3;
        // ```
        let offset: String = format!(
            "{:.1}",
            at.saturating_duration_since(first.0).as_secs_f64() * 1000.0
        );
        // What: The scope as the last part of its path, which is the folder that names this fixture.
        // Why:  The whole path is the build folder's and says nothing a reader of the timeline needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const place = scope.split('/').slice(-1)[0];
        // ```
        let place: String = Path::new(scope.as_str())
            .file_name()
            .map_or_else(String::new, |one| return one.to_string_lossy().to_string());
        lines.push(format!("+{offset:>10}ms {place:<24} {name}"));
    }
    return lines.join("\n");
}

/// A commit queued behind a branch write that does not return is withdrawn at its own ceiling,
/// in seconds and not after the withdrawal ceiling,
/// with the error naming the write;
/// the write is never ended;
/// when it returns,
/// the commit that was in it lands
/// and the withdrawn one never does.
#[test]
fn a_commit_queued_behind_a_branch_write_that_does_not_return_is_withdrawn_at_its_ceiling_naming_the_write()
 {
    let world: World = world("service-hung-write-queued");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let (hanging, entered, release) = git_that_holds_the_branch_write(&world);
    let mut context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    context.git.real_git = hanging;
    // What: The steps this control's own fixture takes, recorded so a red reads what the test did beside what its request did.
    // Why:  A panic at an assertion unwinds and removes the fixture, and a timeline that held only the client's and the
    //       service's steps could not say whether the write was still held when the control ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(world.root, 'fixture/service-started');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/service-started");
    let serving: Serving = serve_on_a_thread(context, "queued");
    let first = submit_on_a_thread(
        client(&serving, PATIENCE, PATIENCE),
        request(&world, "first", "first.txt", "first\n"),
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        world.root.as_path(),
        "fixture/first-client-started",
    );
    wait_for(entered.as_path());
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/write-entered");
    std::thread::sleep(STUCK_AFTER + Duration::from_secs(1));
    let began: Instant = Instant::now();
    let second = submit_on_a_thread(
        client(&serving, SECOND_CEILING, SECOND_WITHDRAWAL),
        request(&world, "second", "second.txt", "second\n"),
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        world.root.as_path(),
        "fixture/second-client-started",
    );
    let (second_answer, second_notices) = second.join().expect("second client");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        world.root.as_path(),
        "fixture/second-client-joined",
    );
    let steps_so_far: String = steps_of(&world, &serving);
    let waited: Duration = began.elapsed();
    let Err(ClientFailure::StillWithService {
        blocker,
        ..
    }) = &second_answer
    else {
        panic!("{second_answer:?} {second_notices}\n{steps_so_far}")
    };
    let words: &str = blocker
        .as_deref()
        .expect("the error names what the service was stuck in");
    assert!(
        words.contains("git update-ref --stdin") && words.contains("never ends a write"),
        "{words}\n{steps_so_far}"
    );
    assert!(
        waited < SECOND_WITHDRAWAL / 2,
        "withdrawn at its own ceiling, not at the withdrawal ceiling: {waited:?}\n{steps_so_far}"
    );
    assert!(
        second_notices.contains("git update-ref --stdin"),
        "the client was told while it waited: {second_notices}\n{steps_so_far}"
    );
    // The write is still held: nothing ended it, and nothing landed.
    assert_eq!(
        subjects_since(&world, base.as_str()),
        "",
        "the held write has not landed anything\n{steps_so_far}"
    );
    std::fs::write(&release, b"").expect("let the write go");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/write-released");
    let (first_answer, first_notices) = first.join().expect("first client");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        world.root.as_path(),
        "fixture/first-client-joined",
    );
    assert!(
        matches!(first_answer, Ok(Submitted::Landed { .. })),
        "{first_answer:?} {first_notices}\n{}",
        steps_of(&world, &serving)
    );
    // A third commit lands after the second would have, so the second's absence is the withdrawal and not timing.
    let third = submit_on_a_thread(
        client(&serving, PATIENCE, PATIENCE),
        request(&world, "third", "third.txt", "third\n"),
    );
    let (third_answer, third_notices) = third.join().expect("third client");
    assert!(
        matches!(third_answer, Ok(Submitted::Landed { .. })),
        "{third_answer:?} {third_notices}"
    );
    assert_eq!(
        subjects_since(&world, base.as_str()),
        "message of first\nmessage of third",
        "the withdrawn commit never landed"
    );
    wait_until_settled(&world);
    remove(world.root.as_path());
}

/// What:
///  A commit whose record folder was taken away after its service started still lands,
///  and the service's own folder is there again afterwards.
/// Why:
///  The folder `journal/busy` holds nothing but this service's own records,
///  so a request that decided nothing is refused nothing:
///  a run of this module as threads of one process on one processor answered a commit `unavailable`
///  with `No such file or directory` and its client ended `MayNotHaveLanded`
///  (`doc/troubleshooting/git-policy-cli-the-module-service-land-threaded-run-on-one-processor.md`).
///  The project's rule is that a commit never fails,
///  and the folder being absent is a state the service can mend instead of a reason to refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serve(); await waitFor(join(journal, 'busy')); rmSync(join(journal, 'busy'), { recursive: true });
/// expect(await submit(request('first'))).toEqual(landed());
/// ```
#[test]
fn a_commit_whose_record_folder_was_taken_away_after_the_service_started_still_lands() {
    // What: the fixture of one control: a repository, a journal and the context a service is started with.
    // Why:  the journal is this control's own, so the folder taken away below is the service's own and no other
    //       control's.
    let world: World = world("service-record-folder-taken-away");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    // What: the folder the landing board owns, which the service makes as it starts (`service_busy.rs`).
    // Why:  the control names it before the service starts so it can take the very folder that service made.
    let record: PathBuf = world.context.journal.join("busy");
    let context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    let serving: Serving = serve_on_a_thread(context, "record-folder");
    // What: the control waits until the service has made its folder, so the removal below is the removal of a live
    //       service's folder and never a race with its start.
    // Why:  a removal before the service made it would stage nothing and could pass for the wrong reason.
    wait_for(record.as_path());
    std::fs::remove_dir_all(record.as_path()).expect("take the record's folder away");
    let first = submit_on_a_thread(
        client(&serving, PATIENCE, PATIENCE),
        request(&world, "first", "first.txt", "first\n"),
    );
    let (first_answer, first_notices) = first.join().expect("first client");
    assert!(
        matches!(first_answer, Ok(Submitted::Landed { .. })),
        "{first_answer:?} {first_notices}"
    );
    assert_eq!(
        subjects_since(&world, base.as_str()),
        "message of first",
        "the commit the service admitted is on the branch"
    );
    assert!(
        record.is_dir(),
        "the folder the service owns is there again at {}",
        record.display()
    );
    wait_until_settled(&world);
    remove(world.root.as_path());
}

/// What:
///  A commit the service lands after a wait is told its place on the wire,
/// and its client prints it:
/// the whole path from the batch to the person.
/// Why:
///   The place was never sent to a lone request before,
/// so a control that only reads the deciding function does not prove the settings,
/// the socket and the client's words line up.
/// The service's threshold is zero here,
/// so the place of a batch that begins at once is sent,
/// and the client's is zero too,
/// which makes what it prints the whole of what it is told.
///   The person is told the place alone,
/// or the line saying the service has not said where the commit stands and then the place (issue 6564):
/// that first line says only that the client's look found no message already here,
/// so a host that held the client's thread up until the place was buffered leaves it out,
/// and a control that demands both lines asserts the host's scheduling rather than the path.
/// The landing is held after its objects,
/// which is after the place was sent and before the answer,
/// until the control has read the place:
/// so the place is said to a wait that is still on whichever of the two messages the client's first look met.
#[test]
fn a_commit_the_service_takes_is_told_its_place_on_the_wire() {
    let world: World = world("service-place-of-a-commit");
    // What:
    //  The file whose appearance lets the held landing go on.
    // Why:
    //  The control keeps the answer away until it has read the place and ends the hold itself,
    //  rather than by a sleep.
    let release: PathBuf = world.root.join("let-the-landing-go");
    let waiting: PathBuf = release.clone();
    let hold: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        // Bounded, so a control that fails before it lets go cannot hold the landing thread for ever.
        let began: Instant = Instant::now();
        while !waiting.exists() && began.elapsed() < PATIENCE {
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    let mut settings: ServeSettings = ServeSettings::new(PATIENCE);
    settings.place_after = Duration::ZERO;
    let context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: Some(hold),
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    let serving: Serving = serve_on_a_thread_with_settings(context, "place", settings);
    let config: ClientConfig = ClientConfig {
        started_by_this_command: false,
        waiting_notice_after: Duration::ZERO,
        ..client(&serving, PATIENCE, PATIENCE)
    };
    let placed = submit_on_a_thread(config, request(&world, "placed", "placed.txt", "placed\n"));
    let place: String =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_wait_for_the_service::position_notice(1, 1);
    // The place while the wait is still on: said at the ceiling instead, or never, this fails and prints what the
    // client did say.
    wait_until_told(&placed.told, place.as_str(), PATIENCE);
    // The landing goes on now that the place has been read, so the commit lands and its client ends with the answer.
    std::fs::write(&release, b"").expect("let the landing go");
    let (answer, notices) = placed.join().expect("client");
    assert!(
        matches!(answer, Ok(Submitted::Landed { .. })),
        "{answer:?} {notices}"
    );
    // What:
    //  The two shapes a person's whole notice of this wait may have.
    // Why:
    //  The place is news of a wait that is still on and is said once, and last;
    //  the line saying the service has not said where the commit stands is said by a look that found nothing,
    //  so it is said at most once and never after the place.
    // A landing that goes on past one beat of the service is also told that it is inside the update of the index,
    //  which this client says at once because its own wait before a notice is zero. Whether a beat falls there depends
    //  on how long the update takes, so those lines are left out of what is judged here.
    let lines: Vec<&str> = notices
        .lines()
        .filter(|line| {
            return !line.contains("`the update of the index in ");
        })
        .collect();
    assert!(
        !lines.is_empty(),
        "the place the service sent reached the person: {notices:?}"
    );
    let before_the_place: usize = lines.len() - 1;
    assert_eq!(
        lines[before_the_place], place,
        "the place is the last thing it says: {notices:?}"
    );
    assert!(
        before_the_place <= 1,
        "only the line saying the service has not said where the commit stands comes before the place: {notices:?}"
    );
    for line in &lines[..before_the_place] {
        assert!(
            line.contains("has not said where this commit stands"),
            "the line before the place says the service has not said where the commit stands: {notices:?}"
        );
    }
    wait_until_settled(&world);
    remove(world.root.as_path());
}

/// The commit whose own branch write does not return:
/// its client reaches its ceiling,
/// asks to be withdrawn,
/// and the service cannot say whether it landed,
/// so the error says the result is not known,
/// names the write and where the commit is,
/// and the commit lands
/// when the write returns.
#[test]
fn the_commit_inside_a_branch_write_that_does_not_return_is_reported_as_not_known_and_lands_when_the_write_returns()
 {
    let world: World = world("service-hung-write-inside");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let (hanging, entered, release) = git_that_holds_the_branch_write(&world);
    let mut context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    context.git.real_git = hanging;
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/service-started");
    let serving: Serving = serve_on_a_thread(context, "inside");
    // The withdrawal ceiling is far past the control: a client that was told its request is inside the write does not wait for it.
    let extra_wait: Duration = Duration::from_secs(2);
    let only = submit_on_a_thread(
        client_with_extra_wait(&serving, INSIDE_CEILING, SECOND_WITHDRAWAL, extra_wait),
        request(&world, "only", "only.txt", "only\n"),
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/client-started");
    wait_for(entered.as_path());
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/write-entered");
    let began: Instant = Instant::now();
    let (answer, notices) = only.join().expect("client");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/client-joined");
    let waited: Duration = began.elapsed();
    assert!(
        waited < SECOND_WITHDRAWAL / 3,
        "returned at its own bound plus the extra wait, not at the withdrawal ceiling: {waited:?}\n{}",
        steps_of(&world, &serving)
    );
    let Err(ClientFailure::WithdrawalUnconfirmed {
        blocker,
    }) = &answer
    else {
        panic!("{answer:?} {notices}\n{}", steps_of(&world, &serving))
    };
    let words: &str = blocker.as_deref().expect("the error names the write");
    assert!(
        words.contains("git update-ref --stdin")
            && words.contains("refs/worktree/cli-git-service/"),
        "{words}\n{}",
        steps_of(&world, &serving)
    );
    let text: String =
        crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&answer.clone().expect_err("an error"));
    assert!(
        text.contains("git log -1")
            && text.contains("not known whether the commit was made")
            && text.contains(words.trim()),
        "{text}"
    );
    std::fs::write(&release, b"").expect("let the write go");
    let released_at: Instant = Instant::now();
    while subjects_since(&world, base.as_str()) != "message of only" {
        assert!(
            released_at.elapsed() < PATIENCE,
            "the commit never landed: {}",
            subjects_since(&world, base.as_str())
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    wait_until_settled(&world);
    remove(world.root.as_path());
}

/// The error for a commit withdrawn behind a hung write names the log and the stop,
/// the way out when the write never returns.
#[test]
fn the_error_for_a_commit_behind_a_hung_write_names_the_way_out() {
    let failure: ClientFailure = ClientFailure::StillWithService {
        minutes: 20,
        blocker: Some(String::from(
            "monochromatic-git-policy-cli: the commit service has been inside a write for 21 minutes",
        )),
    };
    let text: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure);
    assert!(
        text.contains("21 minutes")
            && text.contains(crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::STOP_THE_SERVICE_COMMAND)
            && text.contains(crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::LOG_COMMAND),
        "{text}"
    );
}

/// A request whose commit is on the branch but whose batch is still open (the index update did not install,
/// so the batch waits for a restart to finish it) is never answered "withdrawn" by a connection thread,
/// whatever the landing thread is stuck in:
/// the landing thread knows the commit landed and answers "already" when the write returns.
/// The finished batches are not enough to tell it:
/// this one is open.
/// A request that is neither in flight nor named by any batch is withdrawn,
/// as the control that must move.
#[test]
fn a_request_whose_commit_is_on_the_branch_in_an_open_batch_is_not_withdrawn_early() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-hung-write-open-batch");
        let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
        land_with_failed_index(&world, 1, &[landed]);
        let board: std::sync::Arc<crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard> =
            crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard::new(
                world.context.journal.clone(),
                Duration::ZERO,
            );
        // What: the record of the write this landing is stuck in, at the board folder the words read.
        // Why:  the board reads the step file a landing's record writes, so the control writes it the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const steps = CurrentStepRecord.inTheLandingAt(board.directory);
        // ```
        let steps: crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord =
            crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord::in_the_landing_at(
                board.directory.clone(),
            );
        assert_eq!(
            board.begin_group(&[String::from("stuck")]),
            crate::the_background_commit_helper::landing_commits::service_busy_answers_and_name_checks::GroupAdmission::default()
        );
        let _step = steps.enter("git update-ref --stdin in /repo");
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(
            board.withdraw_early("landed"),
            crate::the_background_commit_helper::landing_commits::service_busy_answers_and_name_checks::EarlyAnswer::Queued,
            "its commit is on the branch"
        );
        assert!(
            matches!(
                board.withdraw_early("never-seen"),
                crate::the_background_commit_helper::landing_commits::service_busy_answers_and_name_checks::EarlyAnswer::Withdrawn(_)
            ),
            "a request no batch names is withdrawn"
        );
        remove(world.root.as_path());
    });
}

/// The client whose request is inside the write is told so when the write starts,
/// not after the write has been stuck for the service's threshold (sol-1:
/// the seven-second path was missed when the write began near the ceiling):
/// the control makes that threshold an hour,
/// and its person is told of the write once that wait has mattered,
/// which the control's short `waiting_notice_after` reaches.
/// The wait for the notice is the control's own,
/// and not the client's ceiling:
/// `NOTICE_DUE_BY` is thirty times the notice's own bound,
/// so a journal read that waits on storage,
/// or a thread the run holds up,
/// spends the control's wait and never the notice's own promise.
#[test]
fn a_client_is_told_it_is_inside_the_write_when_the_write_starts() {
    let world: World = world("service-hung-write-told-at-start");
    let (hanging, entered, release) = git_that_holds_the_branch_write(&world);
    let mut context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    context.git.real_git = hanging;
    let serving: Serving =
        serve_on_a_thread_stuck_after(context, "told-at-start", Duration::from_secs(3600));
    // The client waits longer than the control does for the notice, so the notice is always said while the wait is
    // still on; the control ends the wait as soon as it has seen it.
    let told_once_the_wait_matters: ClientConfig = ClientConfig {
        started_by_this_command: false,
        waiting_notice_after: STUCK_AFTER,
        ..client_with_extra_wait(&serving, NOTICE_DUE_BY, SECOND_WITHDRAWAL, STUCK_AFTER)
    };
    // The identity names this control's own request, so the note its beat reads is this control's and no other
    // control's of this module, three of which send a request called `only`.
    let only = submit_on_a_thread(
        told_once_the_wait_matters,
        request(&world, "told-at-start", "only.txt", "only\n"),
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/client-started");
    wait_for(entered.as_path());
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/write-entered");
    // The notice while the wait is still on: said at the ceiling instead, this fails and prints what the client did
    // say.
    wait_until_told(&only.told, INSIDE_THE_WRITE, NOTICE_DUE_BY);
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/notice-seen");
    // The write returns, so the commit whose request was told lands and its client ends without its ceiling.
    std::fs::write(&release, b"").expect("let the write go");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/write-released");
    let (answer, notices) = only.join().expect("client");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/client-joined");
    assert_eq!(
        notices.matches(INSIDE_THE_WRITE).count(),
        1,
        "said once: {notices}\n{}",
        steps_of(&world, &serving)
    );
    assert!(
        matches!(answer, Ok(Submitted::Landed { .. })),
        "the commit whose write returned lands: {answer:?} {notices}\n{}",
        steps_of(&world, &serving)
    );
    wait_until_settled(&world);
    remove(world.root.as_path());
}

/// What:
///  A commit whose own write is held says nothing of that write while the person's wait has not mattered,
///  and still ends as the commit inside the write:
/// the words are held,
/// not dropped.
/// Why:
///  The service says it when the write begins,
/// and a write that takes what writes take is over in milliseconds:
/// the line reached the standard error of commits that exited 0,
/// on a loaded disk (2026-11-11,
/// `commit-exit-zero-prints-no-false-write-notice`).
#[test]
fn a_commit_inside_a_write_says_nothing_of_it_before_its_wait_has_mattered() {
    let world: World = world("service-hung-write-says-nothing");
    let (hanging, entered, release) = git_that_holds_the_branch_write(&world);
    let mut context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    context.git.real_git = hanging;
    let serving: Serving = serve_on_a_thread(context, "says-nothing");
    // The wait for a notice is the longest a control waits, as the package's binary controls give a commit that must
    // print nothing: only a wait that reaches it is worth a line.
    let extra_wait: Duration = Duration::from_secs(1);
    let only = submit_on_a_thread(
        client_with_extra_wait(&serving, SECOND_CEILING, SECOND_WITHDRAWAL, extra_wait),
        request(&world, "only", "only.txt", "only\n"),
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/client-started");
    wait_for(entered.as_path());
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/write-entered");
    let (answer, notices) = only.join().expect("client");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(world.root.as_path(), "fixture/client-joined");
    let Err(ClientFailure::WithdrawalUnconfirmed {
        blocker,
    }) = &answer
    else {
        panic!("{answer:?} {notices}\n{}", steps_of(&world, &serving))
    };
    assert!(
        blocker.as_deref().is_some_and(|words| {
            return words.contains("git update-ref --stdin");
        }),
        "the client was told of the write: {answer:?}\n{}",
        steps_of(&world, &serving)
    );
    assert!(
        !notices.contains("inside a write of the commit service")
            && !notices.contains("has been inside a write"),
        "nothing of it is said this early: {notices}\n{}",
        steps_of(&world, &serving)
    );
    std::fs::write(&release, b"").expect("let the write go");
    wait_until_settled(&world);
    remove(world.root.as_path());
}
