//! Binary-level controls for traditional hooks never running through the wrapper,
//! and for what `git monochromatic-git-policy-cli doctor` says about the shims `git lfs` writes.
//! A hook file in the hooks directory writes a marker when it runs.
//! Forwarded commands,
//! the commit path,
//! the
//!  auto-push and the push-race integration start the real Git with `-c core.hooksPath=` pointing at a directory that
//!  never exists,
//! so no marker appears;
//! hooks defined in the configuration still run,
//! and a `-c core.hooksPath` the caller writes brings a directory back.
//! Real Git started directly is the positive control for every marker.

use super::commit::{
    remove_settled,
    run_commit,
    wrapped_commit,
};
use super::support::{
    decline_in_process_lfs_scan,
    wrapper_first_path,
};
/// The harness's own reading of the bound one command's line states.
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_directories::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use git_policy_cli::the_doctor_report_of_your_setup::checking_that_your_setup_works::lfs_shims::lfs_shim_text;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::time::Duration;

/// A repository with a bare origin,
/// hook files that write markers,
/// and a stand-in `git-lfs` that records its runs.
struct World {
    /// The working repository,
    /// on `main`.
    repo: PathBuf,
    /// The bare origin.
    origin: PathBuf,
    /// The markers the hook files write.
    markers: PathBuf,
    /// The runs of the stand-in `git-lfs`.
    lfs_runs: PathBuf,
}

/// Write an executable hook file `name` into the repository's hooks directory that appends `name` to the markers
///  and exits with `status`.
fn marker_hook(
    world: &World,
    name: &str,
    status: i32,
) {
    executable(
        world.repo.join(".git/hooks").join(name).as_path(),
        format!(
            "#!/bin/sh\necho {name} >> '{}'\nexit {status}\n",
            world.markers.display()
        )
        .as_bytes(),
    );
}

/// The hooks that ran,
/// one name per line.
fn markers(world: &World) -> String {
    return std::fs::read_to_string(&world.markers).unwrap_or_default();
}

/// How many times the stand-in `git-lfs` ran.
fn lfs_runs(world: &World) -> usize {
    return std::fs::read_to_string(&world.lfs_runs)
        .unwrap_or_default()
        .lines()
        .count();
}

/// Create the world;
/// `lfs` adds a Git LFS key to the repository configuration.
fn world(
    fixture: &Fixture,
    lfs: bool,
) -> World {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin.to_str().expect("UTF-8")],
    );
    if lfs {
        git(
            fixture,
            repo.as_path(),
            &["config", "lfs.url", "http://127.0.0.1:9/never-contacted"],
        );
    }
    let lfs_runs: PathBuf = fixture.root.join("lfs-runs.txt");
    executable(
        fixture.root.join("bin/git-lfs").as_path(),
        format!(
            "#!/bin/sh\ncat > /dev/null\necho \"$*\" >> '{}'\nexit 0\n",
            lfs_runs.display()
        )
        .as_bytes(),
    );
    return World {
        repo,
        origin,
        markers: fixture.root.join("markers.txt"),
        lfs_runs,
    };
}

/// Run a wrapped command in the repository.
fn wrapped(
    fixture: &Fixture,
    world: &World,
    arguments: &[&str],
) -> Observed {
    return observe(
        &mut wrapped_commit(fixture, world.repo.as_path(), arguments),
        b"",
    );
}

/// A hook file does not run for a forwarded command,
/// and runs for real Git started directly.
#[test]
fn a_forwarded_command_does_not_run_a_hook_file() {
    let fixture: Fixture = fixture("hooks-off-forwarded");
    let world: World = world(&fixture, false);
    marker_hook(&world, "post-checkout", 0);
    let switched: Observed = wrapped(&fixture, &world, &["checkout", "--quiet", "main"]);
    assert_eq!(switched.code, Some(0), "{}", stderr_of(&switched));
    assert_eq!(
        markers(&world),
        "",
        "the hook file must not run through the wrapper"
    );
    // Positive control: the same command straight to real Git runs the hook file.
    let mut control_command: std::process::Command = direct(&fixture);
    control_command
        .current_dir(&world.repo)
        .args(["checkout", "--quiet", "main"]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the command where the line does.
    let control_within: Duration = line_bound_of(&control_command).kept;
    let control: std::process::Output =
        output_of_within_bound(&mut control_command, control_within).expect("git starts");
    assert!(control.status.success());
    assert_eq!(
        markers(&world),
        "post-checkout\n",
        "real Git started directly runs the hook file"
    );
    remove_settled(&fixture);
}

/// A hook defined in the configuration never runs through the wrapper:
/// the wrapper supports no external hook program.
#[test]
fn a_configured_hook_never_runs_for_a_forwarded_command() {
    let fixture: Fixture = fixture("hooks-off-configured");
    let world: World = world(&fixture, false);
    marker_hook(&world, "post-checkout", 1);
    let script: PathBuf = fixture.root.join("configured-hook");
    executable(
        script.as_path(),
        format!(
            "#!/bin/sh\necho configured >> '{}'\n",
            world.markers.display()
        )
        .as_bytes(),
    );
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "hook.control.event", "post-checkout"],
    );
    git(
        &fixture,
        world.repo.as_path(),
        &[
            "config",
            "hook.control.command",
            script.to_str().expect("UTF-8"),
        ],
    );
    let switched: Observed = wrapped(&fixture, &world, &["checkout", "--quiet", "main"]);
    assert_eq!(switched.code, Some(0), "{}", stderr_of(&switched));
    assert_eq!(markers(&world), "");
    remove_settled(&fixture);
}

/// A `-c core.hooksPath` the caller writes cannot bring the hook file back:
/// the wrapper's options follow it.
#[test]
fn a_hooks_path_of_the_caller_does_not_bring_the_hook_file_back() {
    let fixture: Fixture = fixture("hooks-off-caller");
    let world: World = world(&fixture, false);
    marker_hook(&world, "post-checkout", 0);
    let hooks: String = world.repo.join(".git/hooks").display().to_string();
    let option: String = format!("core.hooksPath={hooks}");
    let switched: Observed = wrapped(
        &fixture,
        &world,
        &["-c", option.as_str(), "checkout", "--quiet", "main"],
    );
    assert_eq!(switched.code, Some(0), "{}", stderr_of(&switched));
    assert_eq!(markers(&world), "");
    remove_settled(&fixture);
}

/// The repository's own `core.hooksPath` directory does not run either,
/// and a configuration query still reports it.
#[test]
fn a_configured_hooks_directory_is_not_used_and_is_still_reported() {
    let fixture: Fixture = fixture("hooks-off-configured-directory");
    let world: World = world(&fixture, false);
    let hooks: PathBuf = fixture.root.join("other-hooks");
    std::fs::create_dir(&hooks).expect("hooks");
    executable(
        hooks.join("post-checkout").as_path(),
        format!("#!/bin/sh\necho other >> '{}'\n", world.markers.display()).as_bytes(),
    );
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "core.hooksPath", hooks.to_str().expect("UTF-8")],
    );
    let switched: Observed = wrapped(&fixture, &world, &["checkout", "--quiet", "main"]);
    assert_eq!(switched.code, Some(0), "{}", stderr_of(&switched));
    assert_eq!(markers(&world), "");
    let reported: Observed = wrapped(&fixture, &world, &["config", "--get", "core.hooksPath"]);
    assert_eq!(
        String::from_utf8_lossy(&reported.stdout).trim(),
        hooks.to_str().expect("UTF-8")
    );
    let listed: Observed = wrapped(&fixture, &world, &["config", "--list"]);
    assert!(!String::from_utf8_lossy(&listed.stdout).contains("cli-git-no-hooks"));
    remove_settled(&fixture);
}

/// A failing `pre-push` hook file blocks neither a typed push nor the auto-push after a commit.
#[test]
fn a_failing_pre_push_hook_file_blocks_neither_a_push_nor_an_auto_push() {
    let fixture: Fixture = fixture("hooks-off-pre-push");
    let world: World = world(&fixture, false);
    marker_hook(&world, "pre-push", 1);
    let pushed: Observed = wrapped(&fixture, &world, &["push", "origin", "main"]);
    assert_eq!(pushed.code, Some(0), "{}", stderr_of(&pushed));
    std::fs::write(world.repo.join("a.txt"), b"one\n").expect("a.txt");
    git(&fixture, world.repo.as_path(), &["add", "--", "a.txt"]);
    let landed: Observed = run_commit(
        &fixture,
        world.repo.as_path(),
        &["commit", "--quiet", "--message=one", "--", "a.txt"],
    );
    let stderr: String = stderr_of(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert!(!stderr.contains("auto-push to origin failed"), "{stderr}");
    assert_eq!(markers(&world), "", "no hook file ran");
    // Both reads are one query of real Git each, and each wait keeps the bound its own command's line states
    //  (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared backstop), read by the harness's own reader of that line.
    let mut head_query: std::process::Command = direct(&fixture);
    head_query
        .current_dir(&world.repo)
        .args(["rev-parse", "HEAD"]);
    let head_within: Duration = line_bound_of(&head_query).kept;
    let head: std::process::Output =
        output_of_within_bound(&mut head_query, head_within).expect("git starts");
    let mut published_query: std::process::Command = direct(&fixture);
    published_query
        .current_dir(&world.origin)
        .args(["rev-parse", "refs/heads/main"]);
    let published_within: Duration = line_bound_of(&published_query).kept;
    let published: std::process::Output =
        output_of_within_bound(&mut published_query, published_within).expect("git starts");
    assert_eq!(
        head.stdout, published.stdout,
        "the auto-push published the commit"
    );
    remove_settled(&fixture);
}

/// Configure a `pre-push` hook that appends `configured` to the markers.
fn configured_pre_push(
    fixture: &Fixture,
    world: &World,
) {
    let script: PathBuf = fixture.root.join("configured-pre-push");
    executable(
        script.as_path(),
        format!(
            "#!/bin/sh\necho configured >> '{}'\n",
            world.markers.display()
        )
        .as_bytes(),
    );
    git(
        fixture,
        world.repo.as_path(),
        &["config", "hook.control.event", "pre-push"],
    );
    git(
        fixture,
        world.repo.as_path(),
        &[
            "config",
            "hook.control.command",
            script.to_str().expect("UTF-8"),
        ],
    );
}

/// A configured `pre-push` hook does not run for a normal push,
/// and neither does the wrapper's scope probe's copy of it.
#[test]
fn a_configured_pre_push_hook_does_not_run_for_a_normal_push() {
    let fixture: Fixture = fixture("hooks-off-probe-once");
    let world: World = world(&fixture, false);
    configured_pre_push(&fixture, &world);
    let pushed: Observed = wrapped(&fixture, &world, &["push", "origin", "main"]);
    assert_eq!(pushed.code, Some(0), "{}", stderr_of(&pushed));
    assert_eq!(markers(&world), "");
    remove_settled(&fixture);
}

/// A configured `pre-push` hook does not run for the auto-push of a commit that landed.
#[test]
fn a_configured_pre_push_hook_does_not_run_for_an_auto_push() {
    let fixture: Fixture = fixture("hooks-off-auto-once");
    let world: World = world(&fixture, false);
    configured_pre_push(&fixture, &world);
    std::fs::write(world.repo.join("a.txt"), b"one\n").expect("a.txt");
    git(&fixture, world.repo.as_path(), &["add", "--", "a.txt"]);
    let landed: Observed = run_commit(
        &fixture,
        world.repo.as_path(),
        &["commit", "--quiet", "--message=one", "--", "a.txt"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(markers(&world), "");
    remove_settled(&fixture);
}

/// A lost race runs the hook for none of its pushes:
/// the typed push,
/// the three probes and the stacked push.
#[test]
fn a_configured_pre_push_hook_does_not_run_for_a_lost_race_push() {
    let fixture: Fixture = fixture("hooks-off-probe-race");
    let world: World = world(&fixture, false);
    configured_pre_push(&fixture, &world);
    // The origin gets `main` from a clone that is not the pushing repository, so the push loses.
    git(
        &fixture,
        world.repo.as_path(),
        &["push", "--quiet", "--no-verify", "origin", "main"],
    );
    let rival: PathBuf = fixture.root.join("rival");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "clone",
            "--quiet",
            world.origin.to_str().expect("UTF-8"),
            "rival",
        ],
    );
    std::fs::write(rival.join("rival.txt"), b"rival\n").expect("rival.txt");
    git(&fixture, rival.as_path(), &["add", "--", "rival.txt"]);
    git(
        &fixture,
        rival.as_path(),
        &["commit", "--quiet", "--message=rival", "--", "rival.txt"],
    );
    git(
        &fixture,
        rival.as_path(),
        &["push", "--quiet", "--no-verify", "origin", "HEAD:main"],
    );
    commit_directly(&fixture, &world, "local.txt");
    let pushed: Observed = wrapped(&fixture, &world, &["push", "origin", "main"]);
    assert_eq!(pushed.code, Some(0), "{}", stderr_of(&pushed));
    assert!(
        stderr_of(&pushed).contains("had new commits"),
        "{}",
        stderr_of(&pushed)
    );
    assert_eq!(markers(&world), "");
    remove_settled(&fixture);
}

/// A local-path remote runs its own server-side hooks:
/// the setting does not follow the push into the remote.
#[test]
fn a_local_remotes_server_side_hook_still_runs() {
    let fixture: Fixture = fixture("hooks-off-remote-hook");
    let world: World = world(&fixture, false);
    executable(
        world.origin.join("hooks/post-receive").as_path(),
        format!(
            "#!/bin/sh\necho post-receive >> '{}'\n",
            world.markers.display()
        )
        .as_bytes(),
    );
    let pushed: Observed = wrapped(&fixture, &world, &["push", "origin", "main"]);
    assert_eq!(pushed.code, Some(0), "{}", stderr_of(&pushed));
    assert_eq!(markers(&world), "post-receive\n");
    remove_settled(&fixture);
}

/// A regenerated `pre-push` shim does not upload a second time:
/// only the wrapper's own step runs `git-lfs`.
#[test]
fn a_regenerated_pre_push_shim_does_not_double_the_upload() {
    let fixture: Fixture = fixture("hooks-off-shim-double");
    let world: World = world(&fixture, true);
    // The repository holds no pointer, so only a scan by `git-lfs` makes the wrapper's own step run the program.
    decline_in_process_lfs_scan(&fixture, world.repo.as_path());
    executable(
        world.repo.join(".git/hooks/pre-push").as_path(),
        lfs_shim_text("pre-push").as_bytes(),
    );
    let pushed: Observed = wrapped(&fixture, &world, &["push", "origin", "main"]);
    assert_eq!(pushed.code, Some(0), "{}", stderr_of(&pushed));
    assert_eq!(lfs_runs(&world), 1, "one upload step, not two");
    // Positive control: real Git started directly (with the wrapper first on PATH for the shim's own `git`) runs the
    // shim, and so uploads through it.
    commit_directly(&fixture, &world, "b.txt");
    let mut shim_push: std::process::Command = direct(&fixture);
    shim_push
        .current_dir(&world.repo)
        .env("PATH", wrapper_first_path(&fixture))
        .args(["push", "origin", "main"]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the push where the line does.
    let shim_push_within: Duration = line_bound_of(&shim_push).kept;
    let control: std::process::Output =
        output_of_within_bound(&mut shim_push, shim_push_within).expect("git starts");
    assert!(
        control.status.success(),
        "{}",
        String::from_utf8_lossy(&control.stderr)
    );
    assert_eq!(
        lfs_runs(&world),
        2,
        "the shim ran when real Git was started directly"
    );
    remove_settled(&fixture);
}

/// Commit a file with real Git,
/// so no auto-push runs.
fn commit_directly(
    fixture: &Fixture,
    world: &World,
    name: &str,
) {
    std::fs::write(world.repo.join(name), b"x\n").expect("fixture file");
    git(fixture, world.repo.as_path(), &["add", "--", name]);
    git(
        fixture,
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            &format!("--message={name}"),
            "--",
            name,
        ],
    );
}

/// Run `git monochromatic-git-policy-cli doctor` through the wrapper.
fn doctor(
    fixture: &Fixture,
    world: &World,
) -> Observed {
    return wrapped(
        fixture,
        world,
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
}

/// Only the shims `git lfs` writes:
/// status 0,
/// nothing on standard output,
/// the explanation on standard error.
#[test]
fn doctor_explains_the_git_lfs_shims_and_exits_zero() {
    let fixture: Fixture = fixture("hooks-off-doctor-shims");
    let world: World = world(&fixture, true);
    for name in ["pre-push", "post-checkout", "post-commit", "post-merge"] {
        executable(
            world.repo.join(".git/hooks").join(name).as_path(),
            lfs_shim_text(name).as_bytes(),
        );
    }
    let report: Observed = doctor(&fixture, &world);
    let stderr: String = stderr_of(&report);
    assert_eq!(report.code, Some(0), "{stderr}");
    assert!(
        report.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&report.stdout)
    );
    assert!(
        stderr.contains("the Git LFS shims, byte for byte, and nothing needs doing"),
        "{stderr}"
    );
    assert!(stderr.contains("this is normal"), "{stderr}");
    assert!(
        stderr.contains(
            world
                .repo
                .join(".git/hooks/pre-push")
                .to_str()
                .expect("UTF-8")
        ),
        "{stderr}"
    );
    remove_settled(&fixture);
}

/// Any other hook beside the shims keeps status 1 and the unsupported report.
#[test]
fn doctor_keeps_reporting_other_hooks_beside_the_shims() {
    let fixture: Fixture = fixture("hooks-off-doctor-foreign");
    let world: World = world(&fixture, true);
    executable(
        world.repo.join(".git/hooks/pre-push").as_path(),
        lfs_shim_text("pre-push").as_bytes(),
    );
    marker_hook(&world, "pre-commit", 0);
    let report: Observed = doctor(&fixture, &world);
    assert_eq!(report.code, Some(1), "{}", stderr_of(&report));
    assert_eq!(
        String::from_utf8_lossy(&report.stdout),
        format!("{}\n", world.repo.join(".git/hooks/pre-commit").display())
    );
    assert!(
        stderr_of(&report).contains("never run through monochromatic-git-policy-cli"),
        "{}",
        stderr_of(&report)
    );
    remove_settled(&fixture);
}

/// Outside a repository the command still fails with status 2.
#[test]
fn doctor_outside_a_repository_still_exits_two() {
    let fixture: Fixture = fixture("hooks-off-doctor-outside");
    let _world: World = world(&fixture, false);
    let report: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            fixture.root.as_path(),
            &["monochromatic-git-policy-cli", "doctor", "--every-line"],
        ),
        b"",
    );
    assert_eq!(report.code, Some(2), "{}", stderr_of(&report));
    remove_settled(&fixture);
}

/// The text a person sees is the text git-lfs itself wrote:
/// this compares the recognized bytes with a real file.
#[test]
fn the_recognized_shim_bytes_are_the_ones_the_real_git_lfs_writes() {
    let Some(program) = super::real_git_lfs_the_run_requires::required(
        "the bytes the real `git-lfs` writes into a repository's hooks folder",
    ) else {
        return;
    };
    let fixture: Fixture = fixture("hooks-off-real-shim");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::os::unix::fs::symlink(program, fixture.root.join("bin/git-lfs")).expect("git-lfs link");
    for (key, value) in [
        ("filter.lfs.clean", "git-lfs clean -- %f"),
        ("filter.lfs.smudge", "git-lfs smudge -- %f"),
        ("filter.lfs.process", "git-lfs filter-process"),
        ("filter.lfs.required", "true"),
    ] {
        git(&fixture, repo.as_path(), &["config", key, value]);
    }
    std::fs::write(
        repo.join(".gitattributes"),
        b"*.bin filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("attributes");
    std::fs::write(repo.join("x.bin"), b"hello\n").expect("x.bin");
    let hooks: PathBuf = repo.join(".git/hooks");
    let written = |name: &str| -> Option<Vec<u8>> {
        return std::fs::read(hooks.join(name)).ok();
    };
    // Through the wrapper the clean filter inherits the hooks-off option, so git-lfs finds no hooks directory it can
    // write to and leaves the repository without shims.
    let added: Observed = observe(
        &mut wrapped_commit(&fixture, repo.as_path(), &["add", "--", "x.bin"]),
        b"",
    );
    assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    for name in ["pre-push", "post-checkout", "post-commit", "post-merge"] {
        assert_eq!(
            written(name),
            None,
            "{name} must not be written through the wrapper"
        );
    }
    // Positive control: the same add by real Git started directly writes the four shims, with the recognized bytes.
    std::fs::write(repo.join("y.bin"), b"world\n").expect("y.bin");
    let mut shim_add: std::process::Command = direct(&fixture);
    shim_add
        .current_dir(&repo)
        .env("PATH", wrapper_first_path(&fixture))
        .args(["add", "--", "y.bin"]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the add where the line does.
    let shim_add_within: Duration = line_bound_of(&shim_add).kept;
    let control: std::process::Output =
        output_of_within_bound(&mut shim_add, shim_add_within).expect("git starts");
    assert!(
        control.status.success(),
        "{}",
        String::from_utf8_lossy(&control.stderr)
    );
    for name in ["pre-push", "post-checkout", "post-commit", "post-merge"] {
        assert_eq!(
            written(name),
            Some(lfs_shim_text(name).into_bytes()),
            "{name}"
        );
    }
    remove_settled(&fixture);
}

/// What:
///  A run that states the real `git-lfs` must be there fails the shim comparison,
///  rather than passing it without reading the program's own bytes.
/// Why:
///   The gate image installs `git-lfs` and sets `CLI_GIT_REQUIRE_REAL_GIT_LFS`,
/// so an image that lost the program has to be red,
/// and the decision the comparison makes is what turns the old line into a failure.
///  The absence and the statement are passed in because a control cannot change this process's environment beside the
/// other controls of this binary;
/// the variable itself is proved where a child process can set it
///  (`the_real_git_and_the_stand_ins_a_control_starts/real_git_lfs_the_run_requires_tests.rs`).
#[test]
#[should_panic(expected = "CLI_GIT_REQUIRE_REAL_GIT_LFS")]
fn the_shim_comparison_fails_where_the_run_requires_the_program_and_path_finds_none() {
    let _absent: Option<PathBuf> = super::real_git_lfs_the_run_requires::decided(
        "the bytes the real `git-lfs` writes into a repository's hooks folder",
        None,
        true,
    );
}

/// The Git these tests start on their own starts no automatic maintenance,
/// so no detached process of it holds the output of an ended command.
///  One maintenance task is due at every start,
/// and the hook maintenance runs before a due task leaves a file when it runs.
#[test]
fn a_fixtures_own_commit_starts_no_automatic_maintenance() {
    let fixture: Fixture = fixture("fixture-git-no-maintenance");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // `auto=-1` makes this task due whatever the repository holds (Git 2.56.1, `git maintenance run --auto`).
    git(
        &fixture,
        repo.as_path(),
        &["config", "maintenance.reflog-expire.enabled", "true"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "maintenance.reflog-expire.auto", "-1"],
    );
    let ran: PathBuf = fixture.root.join("maintenance-ran");
    executable(
        repo.join(".git/hooks/pre-auto-gc").as_path(),
        format!("#!/bin/sh\necho ran >> '{}'\n", ran.display()).as_bytes(),
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=again"],
    );
    assert!(!ran.exists(), "the fixture's commit started maintenance");
    remove_settled(&fixture);
}
