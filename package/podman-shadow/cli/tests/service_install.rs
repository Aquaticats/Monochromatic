//! `podman-shadow lean service-install` run as a program,
//! against a stand-in `systemctl`,
//! a repository and a unit folder of the test's own.
//! No manager is asked anything.

use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Output,
    },
};

/// Hand-written stand-ins for one line of `systemctl --user list-units --all --no-pager --no-legend --plain`,
/// shaped like the lines captured in `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`.
const RUNNING_TIMER: &str =
    "podman-lean.timer loaded active waiting Start a podman-lean pass each hour\n";
/// The same for a timer the manager holds and does not run.
const DEAD_TIMER: &str =
    "podman-lean.timer loaded inactive dead Start a podman-lean pass each hour\n";
/// The same for a service whose pass is running.
const RUNNING_SERVICE: &str = "podman-lean.service loaded activating start Remove what Podman leaves behind, one pass (podman-lean)\n";
/// The same for a service whose last pass failed.
const FAILED_SERVICE: &str = "podman-lean.service loaded failed failed Remove what Podman leaves behind, one pass (podman-lean)\n";

/// The folders of one test.
struct World {
    /// Removed when the test ends.
    folder: tempfile::TempDir,
}

impl World {
    /// A repository with an installed program,
    /// and the stand-ins first on the PATH.
    fn new() -> World {
        let world: World = World {
            folder: tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a folder"),
        };
        fs::create_dir_all(world.state()).expect("state");
        fs::create_dir_all(world.path("programs")).expect("programs");
        for name in ["systemctl", "loginctl"] {
            std::os::unix::fs::symlink(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stand-in-manager.sh"),
                world.path("programs").join(name),
            )
            .expect("link");
        }
        fs::create_dir_all(world.repository()).expect("repository");
        let made: Output = Command::new("git")
            .args(["init", "--quiet"])
            .arg(world.repository())
            .output()
            .expect("git");
        assert!(
            made.status.success(),
            "{}",
            String::from_utf8_lossy(&made.stderr)
        );
        fs::create_dir_all(world.repository().join(".cache/chromapm-bin")).expect("tools");
        fs::write(world.program(), b"").expect("program");
        return world;
    }

    /// A path below the test's folder.
    fn path(
        &self,
        name: &str,
    ) -> PathBuf {
        return self
            .folder
            .path()
            .canonicalize()
            .expect("folder")
            .join(name);
    }

    /// The folder the stand-ins read and write.
    fn state(&self) -> PathBuf {
        return self.path("state");
    }

    /// The main checkout.
    fn repository(&self) -> PathBuf {
        return self.path("repository");
    }

    /// Where the install expects the program.
    fn program(&self) -> PathBuf {
        return self.repository().join(".cache/chromapm-bin/podman-shadow");
    }

    /// The unit folder.
    fn units(&self) -> PathBuf {
        return self.path("units");
    }

    /// Puts one of the stand-in's files in place.
    fn put(
        &self,
        name: &str,
        text: &str,
    ) {
        fs::write(self.state().join(name), text).expect("state file");
    }

    /// The command,
    /// with the stand-ins first on its PATH.
    fn command(&self) -> Command {
        let path: String = format!(
            "{}:{}",
            self.path("programs").display(),
            std::env::var("PATH").expect("PATH")
        );
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_podman-shadow"));
        command.arg("lean");
        command
            .env("PATH", path)
            .env("HOME", self.path("home"))
            .env("STAND_IN_STATE", self.state());
        return command;
    }

    /// Runs `service-install` with more arguments after it.
    fn install(
        &self,
        more: &[&str],
    ) -> Output {
        return self
            .command()
            .arg("--repository")
            .arg(self.repository())
            .arg("service-install")
            .arg("--unit-directory")
            .arg(self.units())
            .args(more)
            .output()
            .expect("podman-shadow lean");
    }

    /// The calls the stand-ins received,
    /// one a line.
    fn calls(&self) -> Vec<String> {
        return fs::read_to_string(self.state().join("calls"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect();
    }
}

/// Both streams of a run.
fn printed(output: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The place of the first call that ends with these words.
fn place_of(
    calls: &[String],
    words: &str,
) -> usize {
    return calls
        .iter()
        .position(|call| return call.ends_with(words))
        .unwrap_or_else(|| panic!("no call ends with `{words}`: {calls:#?}"));
}

/// Fails when a call reloads the manager,
/// or enables or starts the service.
fn assert_no_reload_and_no_service_start(calls: &[String]) {
    for call in calls {
        assert!(!call.contains("daemon-reload"), "{calls:#?}");
        if call.contains(" enable ") {
            assert!(call.contains("--no-reload"), "{calls:#?}");
        }
        if call.contains(" enable ") || call.contains(" start ") {
            assert!(!call.ends_with(".service"), "{calls:#?}");
        }
    }
}

#[test]
fn installing_writes_both_units_and_enables_the_timer_without_a_reload() {
    let world: World = World::new();
    let output: Output = world.install(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", printed(&output));
    let service: String =
        fs::read_to_string(world.units().join("podman-lean.service")).expect("service");
    assert!(
        service.contains(&format!(
            "ExecStart=:\"{}\" lean --repository \"{}\"",
            world.program().display(),
            world.repository().display()
        )),
        "{service}"
    );
    assert!(world.units().join("podman-lean.timer").is_file());
    let calls: Vec<String> = world.calls();
    assert_no_reload_and_no_service_start(&calls);
    assert!(
        place_of(&calls, "--plain podman-lean.service podman-lean.timer")
            < place_of(&calls, "enable --no-reload --now podman-lean.timer"),
        "{calls:#?}"
    );
    assert!(
        printed(&output).contains("journalctl --user --unit=podman-lean.service"),
        "{}",
        printed(&output)
    );
}

#[test]
fn without_enabling_both_units_are_written_and_no_manager_is_asked() {
    let world: World = World::new();
    let output: Output = world.install(&["--no-enable"]);
    assert_eq!(output.status.code(), Some(0), "{}", printed(&output));
    assert!(world.units().join("podman-lean.service").is_file());
    assert!(world.units().join("podman-lean.timer").is_file());
    assert_eq!(world.calls(), Vec::<String>::new());
}

#[test]
fn a_held_timer_is_stopped_and_let_go_of_before_it_is_enabled_and_no_service_is_stopped() {
    let world: World = World::new();
    world.put("held-timer", RUNNING_TIMER);
    world.put("lets-go", "");
    let output: Output = world.install(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", printed(&output));
    let calls: Vec<String> = world.calls();
    assert_no_reload_and_no_service_start(&calls);
    assert!(
        place_of(&calls, "stop podman-lean.timer")
            < place_of(&calls, "enable --no-reload --now podman-lean.timer"),
        "{calls:#?}"
    );
    assert!(
        !calls
            .iter()
            .any(|call| return call.ends_with("stop podman-lean.service")),
        "a pass that is running is not cut: {calls:#?}"
    );
}

#[test]
fn a_held_service_of_a_failed_pass_is_cleared_before_the_timer_is_enabled() {
    let world: World = World::new();
    world.put("held-service", FAILED_SERVICE);
    world.put("lets-go", "");
    let output: Output = world.install(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", printed(&output));
    let calls: Vec<String> = world.calls();
    assert_no_reload_and_no_service_start(&calls);
    assert!(
        place_of(&calls, "reset-failed podman-lean.service")
            < place_of(&calls, "enable --no-reload --now podman-lean.timer"),
        "{calls:#?}"
    );
}

#[test]
fn a_running_timer_the_manager_will_not_let_go_of_is_started_again_on_the_older_words() {
    let world: World = World::new();
    world.put("held-timer", RUNNING_TIMER);
    let output: Output = world.install(&[]);
    let said: String = printed(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    let calls: Vec<String> = world.calls();
    assert_no_reload_and_no_service_start(&calls);
    assert!(
        place_of(&calls, "stop podman-lean.timer") < place_of(&calls, " start podman-lean.timer"),
        "{calls:#?}"
    );
    assert!(
        !calls.iter().any(|call| return call.contains(" enable ")),
        "{calls:#?}"
    );
    assert!(
        said.contains("the timer runs again, with the OLDER words"),
        "{said}"
    );
    assert!(said.contains(RUNNING_TIMER.trim()), "{said}");
    assert!(said.contains("which is the next boot"), "{said}");
    assert!(
        said.contains("doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md"),
        "{said}"
    );
}

#[test]
fn a_running_pass_whose_service_alone_stays_held_is_told_as_the_older_service() {
    let world: World = World::new();
    world.put("held-timer", RUNNING_TIMER);
    world.put("held-service", RUNNING_SERVICE);
    world.put("lets-go", "");
    world.put("keeps-service", "");
    let output: Output = world.install(&[]);
    let said: String = printed(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(
        said.contains("the timer runs again from the file just written"),
        "{said}"
    );
    assert!(said.contains(RUNNING_SERVICE.trim()), "{said}");
    assert!(!said.contains(RUNNING_TIMER.trim()), "{said}");
    let calls: Vec<String> = world.calls();
    assert_no_reload_and_no_service_start(&calls);
    place_of(&calls, " start podman-lean.timer");
}

#[test]
fn a_held_copy_without_a_running_timer_starts_and_enables_nothing() {
    for (name, line) in [("held-timer", DEAD_TIMER), ("held-service", FAILED_SERVICE)] {
        let world: World = World::new();
        world.put(name, line);
        let output: Output = world.install(&[]);
        let said: String = printed(&output);
        assert_eq!(output.status.code(), Some(1), "{said}");
        assert!(said.contains("no timer was enabled or started"), "{said}");
        let calls: Vec<String> = world.calls();
        assert!(
            !calls
                .iter()
                .any(|call| return call.contains(" enable ") || call.contains(" start ")),
            "{calls:#?}"
        );
    }
}

#[test]
fn a_manager_that_does_not_answer_gets_nothing_stopped_or_enabled() {
    let world: World = World::new();
    world.put("no-answer", "");
    let output: Output = world.install(&[]);
    let said: String = printed(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(
        said.contains("could not ask the user manager which units it holds"),
        "{said}"
    );
    assert!(world.units().join("podman-lean.timer").is_file());
    let calls: Vec<String> = world.calls();
    assert_eq!(calls.len(), 1, "{calls:#?}");
}

#[test]
fn a_program_that_is_not_there_is_refused_and_nothing_is_written() {
    let world: World = World::new();
    fs::remove_file(world.program()).expect("remove");
    let output: Output = world.install(&[]);
    let said: String = printed(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(
        said.contains(".cache/chromapm-bin/podman-shadow does not exist"),
        "{said}"
    );
    assert!(!world.units().exists());
    assert_eq!(world.calls(), Vec::<String>::new());
}

#[test]
fn asking_for_a_dry_run_installs_nothing() {
    let world: World = World::new();
    let output: Output = world
        .command()
        .args(["--dry-run", "--repository"])
        .arg(world.repository())
        .args(["service-install", "--unit-directory"])
        .arg(world.units())
        .output()
        .expect("podman-shadow lean");
    assert_eq!(output.status.code(), Some(2), "{}", printed(&output));
    assert!(!world.units().exists());
    assert_eq!(world.calls(), Vec::<String>::new());
}
