//! What:
//!  Ports the reference service controls from `native-perf-service.unit.test.ts`.
//! Why:
//!  each ported control keeps the same behavior check on native stand-ins and disposable roots.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await describe({ name: makeService.name, children: [ ... ] }); await describe({ name: assertServiceAnswers.name, children: [ ... ] });
//! ```

/// Shared fixture helpers and fixed clock.
use crate::measure_git_support::{
    SequenceClock,
    fixture_directory,
    link_helper,
    read_text,
    short_directory_path,
    write_wrapper_status,
};
/// The service factory and answer check under control.
use git_policy_cli_bench::measure_git_service::make_service;
use git_policy_cli_bench::measure_git_service_checks::assert_service_answers;
/// The wrapper's own instance name function.
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
/// Local Unix socket connection check.
use std::os::unix::net::UnixStream;
/// File-system paths for disposable fixtures.
use std::path::Path;

/// Replaces TS test:
/// serves each worktree under the instance name and socket the wrapper derives,
/// and stops them all.
#[tokio::test]
async fn serves_each_worktree_under_the_instance_name_and_socket_the_wrapper_derives_and_stops_them_all()
 {
    // What: Build two worktree Git directories, a fake service and a short sockets parent.
    // Why:  serve must record the exact arguments for each derived instance socket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = await makeService({ program: fake, root, scratchParent: sockets.path });
    // await service.serve(first); await service.serve(second);
    // ```
    let temp = fixture_directory("measure-git-service-control-");
    let root = temp.path().join("root");
    std::fs::create_dir_all(root.join("home")).expect("home dir exists");
    std::fs::create_dir_all(root.join("tools")).expect("tools dir exists");
    std::fs::create_dir_all(root.join("bin")).expect("bin dir exists");
    let first = root.join("first").join(".git");
    let second = root.join("second").join(".git");
    std::fs::create_dir_all(first.as_path()).expect("first git dir exists");
    std::fs::create_dir_all(second.as_path()).expect("second git dir exists");
    let sockets = temp.path().join("sockets");
    std::fs::create_dir_all(sockets.as_path()).expect("sockets dir exists");
    let short = short_directory_path(sockets.as_path());
    let fake = link_helper(temp.path().join("programs").as_path(), "fake-service");
    let mut service = make_service(
        fake.as_path(),
        root.as_path(),
        Path::new(short.path.as_str()),
        None,
    )
    .expect("service factory succeeds");
    service.serve(first.as_path()).await.expect("first serves");
    service
        .serve(second.as_path())
        .await
        .expect("second serves");
    let first_name: String = instance_of(first.as_path());
    let second_name: String = instance_of(second.as_path());
    assert_ne!(first_name, second_name);
    let names: [&str; 2] = [first_name.as_str(), second_name.as_str()];
    let git_dirs: [&std::path::Path; 2] = [first.as_path(), second.as_path()];
    for index in 0..2 {
        // What: Check the socket accepts connections and recorded the exact service arguments.
        // Why:  the wrapper finds the service by instance and socket path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const socket = join(service.runtime, 'monochromatic-git-policy-cli', `${name}.sock`);
        // expect(await accepts(socket)).toBe(true);
        // ```
        let socket = service
            .runtime
            .join("monochromatic-git-policy-cli")
            .join(format!("{}.sock", names[index]));
        assert!(UnixStream::connect(socket.as_path()).is_ok());
        let recorded: Vec<String> = serde_json::from_str(
            read_text(Path::new(
                format!("{}.arguments", socket.to_string_lossy()).as_str(),
            ))
            .as_str(),
        )
        .expect("service arguments are JSON");
        let expected: Vec<String> = vec![
            String::from("monochromatic-git-policy-cli"),
            String::from("service"),
            String::from("run"),
            String::from("--journal"),
            root.join("journal").to_string_lossy().into_owned(),
            String::from("--path"),
            socket.to_string_lossy().into_owned(),
            String::from("--instance"),
            String::from(names[index]),
        ];
        assert_eq!(recorded, expected, "{}", git_dirs[index].display());
    }
    service.stop().await.expect("service stops");
    assert!(!service.runtime.exists());
}

/// Replaces TS test:
/// fails naming the worktree when its service ends without listening.
#[tokio::test]
async fn fails_naming_the_worktree_when_its_service_ends_without_listening() {
    // What: Start a failing service for one disposable Git directory.
    // Why:  serve must name the worktree in its refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(service.serve(gitDir)).rejects.toThrow(gitDir);
    // ```
    let temp = fixture_directory("measure-git-failing-service-");
    let root = temp.path().join("root");
    let git_dir = root.join("repo").join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git dir exists");
    std::fs::create_dir_all(root.join("home")).expect("home dir exists");
    let sockets = temp.path().join("sockets");
    std::fs::create_dir_all(sockets.as_path()).expect("sockets dir exists");
    let short = short_directory_path(sockets.as_path());
    let failing = link_helper(temp.path().join("programs").as_path(), "failing-service");
    let mut service = make_service(
        failing.as_path(),
        root.as_path(),
        Path::new(short.path.as_str()),
        None,
    )
    .expect("service factory succeeds");
    let error = service
        .serve(git_dir.as_path())
        .await
        .expect_err("failing service refuses to listen");
    assert!(
        error
            .to_string()
            .contains(git_dir.to_string_lossy().as_ref())
    );
    service.stop().await.expect("service stops");
}

/// Replaces TS test:
/// fails before starting a service whose socket path a socket cannot bind.
#[tokio::test]
async fn fails_before_starting_a_service_whose_socket_path_a_socket_cannot_bind() {
    // What: Give the service a runtime parent deep enough for an overlong socket path.
    // Why:  serve refuses the path before spawning a service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(service.serve(gitDir)).rejects.toThrow('longer than');
    // ```
    let temp = fixture_directory("measure-git-long-socket-");
    let root = temp.path().join("root");
    let git_dir = root.join("repo").join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git dir exists");
    std::fs::create_dir_all(root.join("home")).expect("home dir exists");
    let deep = root.join("x".repeat(100));
    std::fs::create_dir_all(deep.as_path()).expect("deep dir exists");
    let fake = link_helper(temp.path().join("programs").as_path(), "fake-service");
    let mut service = make_service(fake.as_path(), root.as_path(), deep.as_path(), None)
        .expect("service factory succeeds");
    let error = service
        .serve(git_dir.as_path())
        .await
        .expect_err("overlong socket path is refused");
    assert!(error.to_string().contains("longer than"));
    service.stop().await.expect("service stops");
}

/// Replaces TS test:
/// passes when the wrapper reports that the worktree service answers,
/// and asks with the run runtime directory.
#[tokio::test]
async fn passes_when_the_wrapper_reports_that_the_worktree_service_answers_and_asks_with_the_run_runtime_directory()
 {
    // What: Install a succeeding wrapper stand-in that requires XDG_RUNTIME_DIR.
    // Why:  a missing runtime directory makes the stand-in exit 98 and fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await assertServiceAnswers({ root, runtime: join(root, 'rt'), directory: root });
    // ```
    let temp = fixture_directory("measure-git-answer-pass-");
    let root = temp.path().join("root");
    std::fs::create_dir_all(root.join("bin")).expect("bin dir exists");
    std::fs::create_dir_all(root.join("home")).expect("home dir exists");
    std::fs::create_dir_all(root.join("tools")).expect("tools dir exists");
    link_helper(root.join("bin").as_path(), "git");
    write_wrapper_status(root.join("home").as_path(), "0", "");
    let runtime = root.join("rt");
    let clock = SequenceClock::from_durations(&[1.0]);
    assert_service_answers(root.as_path(), runtime.as_path(), root.as_path(), &clock)
        .await
        .expect("service answer check passes");
}

/// Replaces TS test:
/// fails naming the repository and the wrapper words when the service does not answer.
#[tokio::test]
async fn fails_naming_the_repository_and_the_wrapper_words_when_the_service_does_not_answer() {
    // What: Install a failing wrapper stand-in with the captured refusal words.
    // Why:  the refusal names the repository and the wrapper's stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(assertServiceAnswers({ root, runtime: join(root, 'rt'), directory: root })).rejects.toThrow(...);
    // ```
    let temp = fixture_directory("measure-git-answer-fail-");
    let root = temp.path().join("root");
    std::fs::create_dir_all(root.join("bin")).expect("bin dir exists");
    std::fs::create_dir_all(root.join("home")).expect("home dir exists");
    std::fs::create_dir_all(root.join("tools")).expect("tools dir exists");
    link_helper(root.join("bin").as_path(), "git");
    write_wrapper_status(root.join("home").as_path(), "1", "does not answer here");
    let runtime = root.join("rt");
    let clock = SequenceClock::from_durations(&[1.0]);
    let error = assert_service_answers(root.as_path(), runtime.as_path(), root.as_path(), &clock)
        .await
        .expect_err("failing service answer check rejects");
    let message: String = error.to_string();
    assert!(message.contains(root.to_string_lossy().as_ref()));
    assert!(message.contains("does not answer here"));
}
