//! What:
//!  A commit made through the service where the runtime directory's path is long:
//!  as long as a socket path may be,
//!  one byte past that,
//!  and short.
//! Why:
//!  A Unix socket address carries 107 bytes of path,
//! and the runtime directory is the person's to choose:
//! a scratch folder under an agent's home,
//! a container's private directory and a nested session's directory all reach past the forty bytes a path form leaves.
//! Before the abstract form existed the commit failed there while real Git made the commit
//! (owner's rule,
//!  "Commits should never fail").
//! Each control runs the built wrapper through `git` on a fixture PATH,
//!  with a service the fixture starts in a runtime directory the control chose,
//!  or with no service of the fixture's at all where the control's subject is the start a command makes itself,
//!  so what is checked is the program a person runs and the address it really reaches.

use super::commit::{
    COMMIT_BOUND_SECONDS,
    git_text,
    remove_settled,
    wrapped_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_readiness::{
    end_what_answers,
    retire_the_services_of_this_guest,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_fixture_services_of_the_worktrees::start_fixture_service_in;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::{
    socket_address_of,
    the_address_is_there,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    longest_runtime_directory,
    socket_path,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::{
    Bind,
    address_text,
};
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;
use std::time::Duration;

/// What:
///  The bound one commit of these controls runs under,
///  read as a span from the text its own command line states.
/// Why:
///  `COMMIT_BOUND_SECONDS` is this target's own bound for one commit under host load (`binary_commit_tests.rs`),
///  and the command line `wrapped_commit` builds carries exactly that `timeout`,
///  so the control's wait names that same bound rather than a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommitCeiling(): number { return Number(COMMIT_BOUND_SECONDS) * 1000; }   // throws when it is no number
/// ```
fn a_commit_ceiling() -> Duration {
    // What: the bound as a count of seconds, parsed from the text the command line takes.
    // Why:  a text and a span are not one type, and this is the one place the conversion happens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(COMMIT_BOUND_SECONDS);
    // ```
    let seconds: u64 = COMMIT_BOUND_SECONDS
        .parse()
        .expect("the commit bound is a count of seconds");
    // What: the span those seconds name.
    // Why:  the wait below takes a span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000;
    // ```
    return Duration::from_secs(seconds);
}

/// The subject of the newest commit,
/// which is what says the commit was made.
const SUBJECT: &str = "through a long runtime directory";

/// The bytes a digest of a tag takes in a runtime directory's name,
/// which is the room this control asks for where the tag itself does not fit.
const DIGEST_NAME_BYTES: usize = 8;

/// What:
///  A runtime directory with a path of exactly `length` bytes,
///  made under the longest folder this fixture may use that leaves room for its name.
/// Why:
///   The boundary the kernel has is a count of bytes,
/// so a control that guessed the length would prove nothing about it,
/// and the fixture root under the build directory is far too long to build one under.
/// The room below the folder is what is left once its own path and the name are taken,
/// and it is shorter where the home directory's path is longer:
/// a home directory of two hundred bytes leaves nothing under `$HOME/temp/agent`,
/// where a name of `at-the-longest` plus padding needs thirteen.
/// So the folder is asked for by the room the name needs,
/// from the fixture that owns it,
/// and a control here never depends on how long this account's home directory is.
fn runtime_directory_of_length(
    fixture: &Fixture,
    length: usize,
    tag: &str,
) -> PathBuf {
    let name_length: usize = tag.len().min(DIGEST_NAME_BYTES);
    let longest_parent: usize = length.saturating_sub(1 + name_length);
    let parent: PathBuf = fixture
        .socket_folders
        .lock()
        .expect("the fixture's socket folders")
        .folder("lr", longest_parent);
    let room: usize = length
        .checked_sub(parent.as_os_str().len() + 1)
        .expect("a runtime directory longer than the folder it stands in");
    // The name holds the tag where there is room for it and padding to the byte the control asks for. A tag that does not
    //  fit is replaced by a digest of itself: two controls still get two directories, whichever number this process runs
    //  as, and the room the digest needs was what the folder above was chosen for.
    let name: String = if room >= tag.len() {
        format!("{tag}{}", "x".repeat(room - tag.len()))
    } else {
        let mut digest: String =
            git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::digest_of_bytes(tag.as_bytes());
        digest.truncate(room);
        digest
    };
    let runtime: PathBuf = parent.join(name);
    std::fs::create_dir_all(&runtime).expect("the runtime directory");
    assert_eq!(
        runtime.as_os_str().len(),
        length,
        "the directory is exactly as long as the control asks"
    );
    return runtime;
}

/// A repository with one committed file and an edit of it waiting for a commit.
fn edited(name: &str) -> (Fixture, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("a.txt"), "base\nmore\n").expect("edit");
    return (fixture, repo);
}

/// What:
///  Commits `a.txt` through a service the fixture starts in `runtime`.
/// Why:
///   The runtime directory is the control's to place,
/// and the service is started at whatever address the wrapper's own function gives that directory,
/// which is the address the commit computes for itself.
/// The service is left in the fixture,
///  so it runs until the control ends and the assertion that its address really answers is made while it does.
fn commit_through(
    fixture: &Fixture,
    repo: &Path,
    runtime: PathBuf,
) -> Output {
    let service = start_fixture_service_in(runtime.clone());
    service.serve(fixture, repo.join(".git").as_path());
    *fixture.service.lock().expect("the fixture's service lock") = Some(service);
    let mut command = wrapped_commit(
        fixture,
        repo,
        &["commit", "--message", SUBJECT, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    // What: `output_of_within_bound` waits for the wrapped commit and ends it at the bound its own command line states.
    // Why:  `Command::output` waits with no end, and a commit that never answers must fail this control
    //  rather than hold the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outputOfWithinBound(command, aCommitCeiling());
    // ```
    // What: the bound this wait is given, declared on its own line so the wait's own argument list names it.
    // Why:  a helper call inside the wait's argument list is a bound a reader cannot find by name,
    //  and this crate's style is one declared ceiling handed to every call that waits under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = a_commit_ceiling();
    // ```
    let bound: Duration = a_commit_ceiling();
    return output_of_within_bound(&mut command, bound).expect(
        "the wrapped commit runs and ends within the bound every commit of this target carries",
    );
}

/// What:
///  A commit is made through the service where the runtime directory is as long as a socket path may be,
///  and the socket is the file it has always been.
/// Why:
///   This is the longest runtime directory that keeps the path form,
/// and the commit must be one no person can tell from any other.
/// The path form is what the sentence is about,
/// so it is said before the commit runs:
/// one byte longer would be waited at by a name,
/// and the socket file beside it would answer nothing.
#[test]
fn a_commit_is_made_where_the_runtime_directory_is_as_long_as_a_socket_path_allows() {
    let (fixture, repo) = edited("long-runtime-at-the-longest");
    let instance: String = instance_of(repo.join(".git").as_path());
    let runtime: PathBuf = runtime_directory_of_length(
        &fixture,
        longest_runtime_directory(instance.as_str()),
        "at-the-longest",
    );
    let socket: PathBuf = socket_path(runtime.as_path(), instance.as_str());
    assert!(
        matches!(
            socket_address_of(runtime.as_path(), instance.as_str()),
            Bind::Path(_)
        ),
        "a runtime directory at the longest keeps the path form, whose socket path is {} bytes",
        socket.as_os_str().len()
    );
    let output: Output = commit_through(&fixture, &repo, runtime.clone());
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(
        git_text(&fixture, &repo, &["log", "-1", "--format=%s"]).trim(),
        SUBJECT,
        "the commit was made"
    );
    assert!(
        socket.exists(),
        "the service listens at the socket file the path form names: {}",
        socket.display()
    );
    remove_settled(&fixture);
}

/// What:
///  A commit is made through the service where the runtime directory is one byte too long for a socket path,
///  and the service answers at the abstract name that directory takes.
/// Why:
///   This is the failure the change removes:
/// the kernel refuses a socket path of 108 bytes,
/// so before the abstract form the manager bound nothing and the commit ended,
/// while real Git made the commit in the same directory.
#[test]
#[cfg(target_os = "linux")]
fn a_commit_is_made_where_the_runtime_directory_is_past_what_a_socket_path_carries() {
    let (fixture, repo) = edited("long-runtime-past-the-longest");
    let instance: String = instance_of(repo.join(".git").as_path());
    let runtime: PathBuf = runtime_directory_of_length(
        &fixture,
        longest_runtime_directory(instance.as_str()) + 1,
        "past-the-longest",
    );
    let output: Output = commit_through(&fixture, &repo, runtime.clone());
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(
        git_text(&fixture, &repo, &["log", "-1", "--format=%s"]).trim(),
        SUBJECT,
        "the commit was made"
    );
    let Bind::Abstract(name) = socket_address_of(runtime.as_path(), instance.as_str()) else {
        panic!("a runtime directory this long is served at an abstract name")
    };
    assert!(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::the_address_is_there(
            &Bind::Abstract(name.clone())
        ),
        "the service answers at the abstract name {name}"
    );
    assert!(
        !socket_path(runtime.as_path(), instance.as_str()).exists(),
        "no socket file can stand at a path this long, so the file form is not what answered"
    );
    remove_settled(&fixture);
}

/// What:
///  The same commit with a runtime directory that a socket path carries with room to spare is made exactly as it is today.
/// Why:
///   Every ordinary session has such a runtime directory,
/// and the control of the two long cases means nothing unless this one is green beside them.
#[test]
fn a_commit_with_a_short_runtime_directory_is_made_as_it_is_today() {
    let (fixture, repo) = edited("long-runtime-short");
    let service = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    let mut command = wrapped_commit(
        &fixture,
        &repo,
        &["commit", "--message", SUBJECT, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", service.runtime.as_path());
    // What: the bound this wait is given, declared on its own line so the wait's own argument list names it.
    // Why:  a helper call inside the wait's argument list is a bound a reader cannot find by name,
    //  and this crate's style is one declared ceiling handed to every call that waits under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = a_commit_ceiling();
    // ```
    let bound: Duration = a_commit_ceiling();
    let output: Output = output_of_within_bound(&mut command, bound).expect(
        "the wrapped commit runs and ends within the bound every commit of this target carries",
    );
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(
        git_text(&fixture, &repo, &["log", "-1", "--format=%s"]).trim(),
        SUBJECT,
        "the commit was made"
    );
    assert!(
        socket_path(
            service.runtime.as_path(),
            instance_of(repo.join(".git").as_path()).as_str()
        )
        .exists(),
        "the short runtime directory keeps the socket file"
    );
    remove_settled(&fixture);
}

/// What:
///  A first commit is made where the long runtime directory is spelled with a `..` part and is not there yet.
/// Why:
///  The client's address and the service's bind are one name made from one spelling
///  (`the_place_a_directory_names`),
///  and the client makes its name before anything exists.
/// A `..` part over a directory that was not there gave those two names different places once,
/// so the stand-in manager started the service where the unit named it and the commit waited at an address nothing
/// held,
///  which is a commit real Git makes in the same directory.
/// The command starts its own service now
///  (`service_server_start_by_the_wrapper.rs`),
///  so what this control reads is both ends of the spelling inside one program:
///  the commit lands,
///  and the service answers at the name the folded place makes.
/// The manager stand-in and its bus are gone with the layer that provisioned a service through a manager:
///  the wait they kept had no end and no command connects to a bus its start no longer asks.
/// That measurement is in `doc/the-relative-part-control-left-the-manager-it-no-longer-meets-and-keeps-a-bound.md`.
#[test]
#[cfg(target_os = "linux")]
fn a_first_commit_is_made_where_the_long_runtime_directory_has_a_relative_part_and_is_not_there_yet()
 {
    let (fixture, repo) = edited("long-runtime-relative-part");
    let instance: String = instance_of(repo.join(".git").as_path());
    let (holder, runtime): (PathBuf, PathBuf) =
        runtime_directory_spelled_through_a_missing_directory(&fixture, &instance, "relative-part");
    // What: the place the spelling names once the file system walks its `..` part, which is the place the address is
    //  a name of.
    // Why:  the `..` steps back over the missing directory to the one that holds it, so the place is
    //  `<holder>/name/run` and not `<holder>/run`;
    //  a control that read the other one would assert on a directory nothing makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const place = join(holder, 'name', 'run');
    // ```
    let place: PathBuf = holder.join("name").join("run");
    assert!(
        !runtime.exists() && !place.exists(),
        "neither the spelling nor the place it names is there when the first commit starts: {} and {}",
        runtime.display(),
        place.display()
    );
    assert!(
        !holder.join("name").exists(),
        "the directory the `..` part steps back over is not there either: {}",
        holder.join("name").display()
    );
    // What: the commit the built wrapper makes, with this spelling as its runtime directory and no session bus named.
    // Why:  the gate asks a manager only where the named bus sits inside this command's own runtime directory
    //  (`server_start_through_the_service_manager.rs` of the program library),
    //  and a command whose directory carries a `..` part the file system has to fold has no such bus to name,
    //  so the service the command starts is the whole of what answers here.
    let mut command = wrapped_commit(
        &fixture,
        &repo,
        &["commit", "--message", SUBJECT, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    // What: `Duration` is a span of time (siblings: an `Instant`, a reading of the clock; a `SystemTime`), and
    //  `output_of_within_bound` is the package's command wait that carries a ceiling of its own.
    // Why:  the wait this control used to keep had no end at all, so a commit that never ends must fail here
    //  and not at the run's own bound;
    //  the ceiling is the bound every commit of this target already runs under, and the command's own supervisor
    //  ends it at that same bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, seconds(COMMIT_BOUND_SECONDS));
    // ```
    let ceiling: Duration = Duration::from_secs(
        COMMIT_BOUND_SECONDS
            .parse()
            .expect("the commit bound is a number of seconds"),
    );
    let output: Output = output_of_within_bound(&mut command, ceiling).expect(
        "the wrapped commit runs, and ends within the bound every commit of this target carries",
    );
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the commit was made: {stderr}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["log", "-1", "--format=%s"]).trim(),
        SUBJECT,
        "the commit was made"
    );
    assert!(
        place.is_dir(),
        "the commit made the directory this spelling names: {}",
        place.display()
    );
    // What: one address, asked of the spelling and of the place the file system folds it to.
    // Why:  a client that connected from the spelling and a service that bound from the folded place are one name
    //  only where these two answers are equal, which is the whole of what this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(socketAddressOf(place, instance)).toEqual(socketAddressOf(spelling, instance));
    // ```
    let at_the_place: Bind = socket_address_of(place.as_path(), instance.as_str());
    assert_eq!(
        at_the_place,
        socket_address_of(runtime.as_path(), instance.as_str()),
        "one address from the spelling and from the place it folds to"
    );
    assert!(
        the_address_is_there(&at_the_place),
        "the service the commit started answers at {} while the directory this spelling names is {}",
        address_text(&at_the_place),
        place.display()
    );
    // What: `end_what_answers` asks whatever answers at an address to retire, and returns once nothing does.
    // Why:  the service the command started outlives the command by design, so a control that ended here and left
    //  it listening would hold an address of a fixture that is gone.
    end_what_answers(&at_the_place);
    remove_settled(&fixture);
}

/// What:
///  A runtime directory spelled through a directory that is not there yet,
/// and the holder of that spelling,
/// long enough that no socket path carries its socket.
/// Why:
///   The holder is one byte longer than the longest runtime directory whose socket keeps the path form,
/// so the spelling past it is an abstract name whatever this account's paths are;
/// the plain spelling is what the other controls use,
///  and this one is the spelling the file system has to fold.
/// At a holder this long the address is an abstract name,
/// because the socket's own folder and name are past the runtime directory.
/// The holder is the fixture's own folder,
/// so it goes with the fixture however the control ends:
/// a folder under the account's home stayed behind on every run of this control that failed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { holder, spelled } = runtimeDirectorySpelledThroughAMissingDirectory(fixture, instance, 'relative-part');
/// // holder: the fixture's own folder, one byte longer than a runtime directory whose socket keeps the path form
/// // spelled: `${holder}/name/missing/../run`, a directory the file system has to fold
/// ```
fn runtime_directory_spelled_through_a_missing_directory(
    fixture: &Fixture,
    instance: &str,
    tag: &str,
) -> (PathBuf, PathBuf) {
    // What: the holder of the spelling, exactly one byte longer than the longest runtime directory a socket path
    //  carries.
    // Why:  the socket's own folder and name come after the runtime directory, so a holder this long leaves the path
    //  form no room and the address is the abstract name this control is about.
    let holder: PathBuf =
        runtime_directory_of_length(fixture, longest_runtime_directory(instance) + 1, tag);
    // What: `<holder>/name/missing` does not exist, and the `..` after it steps back over that name.
    // Why:  a `..` part the file system has to walk before the directory exists is the state the two ends of a commit
    //  once disagreed about.
    let spelled: PathBuf = holder.join("name").join("missing").join("..").join("run");
    assert!(
        spelled.as_os_str().len() > longest_runtime_directory(instance),
        "the spelling is long enough for a name: {} bytes",
        spelled.as_os_str().len()
    );
    return (holder, spelled);
}

/// What:
///  A commit service listening at an abstract name under a runtime folder one byte past the longest socket path
///  is gone after the setup's retirement pass ran.
/// Why:
///  Such a service has no socket file,
///  so a pass that scans socket files leaves it alive,
///  and it claims the next control's work with this control's holds.
#[test]
#[cfg(target_os = "linux")]
fn a_service_at_a_long_runtime_folder_is_retired_by_the_setup() {
    let (fixture, repo) = edited("long-runtime-retired-by-setup");
    let instance: String = instance_of(repo.join(".git").as_path());
    let runtime: PathBuf = runtime_directory_of_length(
        &fixture,
        longest_runtime_directory(instance.as_str()) + 1,
        "retired-by-setup",
    );
    let address: Bind = socket_address_of(runtime.as_path(), instance.as_str());
    assert!(
        matches!(address, Bind::Abstract(_)),
        "a runtime folder past the longest socket path gives an abstract name"
    );
    let service = start_fixture_service_in(runtime.clone());
    service.serve(&fixture, repo.join(".git").as_path());
    *fixture.service.lock().expect("the fixture's service lock") = Some(service);
    assert!(
        the_address_is_there(&address),
        "the service answers before the setup retires it"
    );
    retire_the_services_of_this_guest(std::slice::from_ref(&runtime), instance.as_str());
    assert!(
        !the_address_is_there(&address),
        "the service is gone after the setup retired the services of this guest"
    );
    remove_settled(&fixture);
}
