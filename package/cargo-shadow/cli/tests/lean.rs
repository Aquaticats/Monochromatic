//! Integration tests of `cargo-shadow lean`:
//! the built binary run in a disposable repository with a `CARGO_HOME` that holds no configuration,
//! so nothing outside the fixture is read or removed.
//! Each run puts fake `cargo`,
//! `rustup`,
//! `podman` and `systemctl` programs first on `PATH` that log every start,
//! so the tests show what the tool started and what it never starts.

mod paths_of_a_replayed_build;

use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// The programs the tool might start,
/// each replaced by a logging fake.
const FAKES: [&str; 6] = ["cargo", "rustup", "podman", "systemctl", "loginctl", "zfs"];

/// One disposable world.
struct World {
    /// Keeps the directory alive.
    _guard: tempfile::TempDir,
    /// The repository root (a main checkout with an empty `.git` directory).
    repository: PathBuf,
    /// Where the fakes are.
    fakes: PathBuf,
    /// The log the fakes append to.
    log: PathBuf,
    /// An empty Cargo home.
    cargo_home: PathBuf,
    /// An empty rustup home,
    /// so no nightly of this account is ever judged by a run.
    rustup_home: PathBuf,
    /// The fixture's `XDG_STATE_HOME`,
    /// so a run's own records stay inside the fixture.
    state_home: PathBuf,
}

impl World {
    /// The folder that holds the repository,
    /// the Cargo home,
    /// the rustup home and the state home,
    /// which is the run's `HOME`.
    fn root(&self) -> PathBuf {
        return self
            .cargo_home
            .parent()
            .expect("the world root")
            .to_path_buf();
    }

    /// The folder this tool keeps its own records in,
    /// which is `$XDG_STATE_HOME/cargo-shadow`.
    fn state_directory(&self) -> PathBuf {
        return self.state_home.join("cargo-shadow");
    }
}

/// Makes a world with a repository that holds one in-tree build with a stale unit and a current one.
fn make_world() -> World {
    let guard: tempfile::TempDir = tempfile::tempdir_in(scratch_root()).expect("scratch directory");
    let repository: PathBuf = guard.path().join("repository");
    let fakes: PathBuf = guard.path().join("fakes");
    let cargo_home: PathBuf = guard.path().join("cargo-home");
    let log: PathBuf = guard.path().join("started.log");
    for directory in [repository.join(".git"), fakes.clone(), cargo_home.clone()] {
        std::fs::create_dir_all(directory).expect("directory");
    }
    for name in FAKES {
        let program: PathBuf = fakes.join(name);
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\necho \"{name} $@\" >> \"{}\"\nexit 0\n",
                log.display()
            ),
        )
        .expect("fake");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
            .expect("executable");
    }
    let profile: PathBuf = repository
        .join("package")
        .join("x")
        .join("y")
        .join("target")
        .join("debug");
    for directory in [".fingerprint", "deps", "build", "incremental"] {
        std::fs::create_dir_all(profile.join(directory)).expect("profile directory");
    }
    std::fs::write(profile.join(".cargo-build-lock"), b"").expect("lock file");
    let rustup_home: PathBuf = guard.path().join("rustup");
    let state_home: PathBuf = guard.path().join("state");
    for directory in [rustup_home.clone(), state_home.clone()] {
        std::fs::create_dir_all(directory).expect("directory");
    }
    return World {
        _guard: guard,
        repository,
        fakes,
        log,
        cargo_home,
        rustup_home,
        state_home,
    };
}

/// Writes a unit into the fixture's profile directory.
fn add_unit(
    world: &World,
    name: &str,
    compiler: u64,
    age_seconds: u64,
) -> PathBuf {
    return add_unit_in(
        &world.repository.join("package/x/y/target/debug"),
        name,
        compiler,
        age_seconds,
    );
}

/// Writes a unit into one profile directory of a fixture,
/// dated `age_seconds` back.
fn add_unit_in(
    profile: &Path,
    name: &str,
    compiler: u64,
    age_seconds: u64,
) -> PathBuf {
    let fingerprint: PathBuf = profile
        .join(".fingerprint")
        .join(format!("{name}-0123456789abcdef"));
    std::fs::create_dir_all(&fingerprint).expect("fingerprint");
    std::fs::write(
        fingerprint.join(format!("lib-{name}.json")),
        format!("{{\"rustc\":{compiler}}}"),
    )
    .expect("json");
    let stamp: PathBuf = fingerprint.join("invoked.timestamp");
    std::fs::write(&stamp, b"").expect("stamp");
    let modified: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(age_seconds);
    std::fs::File::open(&stamp)
        .expect("open")
        .set_modified(modified)
        .expect("time");
    std::fs::write(
        profile
            .join("deps")
            .join(format!("lib{name}-0123456789abcdef.rlib")),
        vec![1_u8; 4096],
    )
    .expect("artifact");
    return fingerprint;
}

/// Runs the binary under its own name with the fakes first on `PATH`.
fn run(
    world: &World,
    directory: &Path,
    arguments: &[&str],
) -> Output {
    let path: String = format!(
        "{}:{}",
        world.fakes.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    return Command::new(built_executable())
        .args(arguments)
        .current_dir(directory)
        .env("PATH", path)
        .env("CARGO_HOME", &world.cargo_home)
        .env("HOME", world.root())
        .env("RUSTUP_HOME", &world.rustup_home)
        .env("XDG_STATE_HOME", &world.state_home)
        .env_remove("RUSTUP_TOOLCHAIN")
        .output()
        .expect("start the binary");
}

/// What the fakes logged.
fn started(world: &World) -> String {
    return std::fs::read_to_string(&world.log).unwrap_or_default();
}

const FIFTEEN_DAYS: u64 = 15 * 86_400;
const ONE_HOUR: u64 = 3_600;

#[test]
fn a_run_reads_the_profile_directory_keeps_both_units_and_starts_no_other_program() {
    // What: the stale unit's modification time is fifteen days old and its status-change time is the moment this fixture wrote it,
    // which is the one time a fixture cannot date back.
    // Why:
    // The sweep reads the later of the two,
    // so a unit written a moment ago is inside the grace period and stays,
    // and the removal itself is shown by the crate's own controls, which state the three times a file carries.
    // What this test shows is the wiring: the directory is read, the line is printed, and no other program is started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const world = makeWorld(); const stale = addUnit(world, 'alpha', 111, FIFTEEN_DAYS); const current = addUnit(world, 'beta', 222, ONE_HOUR);
    // const output = run(world, world.repository, ['lean', 'run', '--only', 'units']);
    // expect(output.stdout).toContain('older-compiler sweep: 1 of 1 profile directories read; removed 0 units');
    // ```
    let world = make_world();
    let stale: PathBuf = add_unit(&world, "alpha", 111, FIFTEEN_DAYS);
    let current: PathBuf = add_unit(&world, "beta", 222, ONE_HOUR);
    let output: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--only", "units"],
    );
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{stdout} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stale.exists() && current.exists());
    assert!(
        stdout.contains("older-compiler sweep: 1 of 1 profile directories read; removed 0 units"),
        "{stdout}"
    );
    assert!(
        stdout.contains("age by access time:"),
        "the units pass says what the age rule did: {stdout}"
    );
    assert_eq!(
        started(&world),
        "",
        "the units mechanism starts no other program"
    );
}

#[test]
fn a_dry_run_removes_nothing_and_says_so() {
    let world = make_world();
    let stale: PathBuf = add_unit(&world, "alpha", 111, FIFTEEN_DAYS);
    add_unit(&world, "beta", 222, ONE_HOUR);
    let output: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "units"],
    );
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(stale.exists());
    assert!(
        stdout.contains("dry run (nothing is removed)") && stdout.contains("would remove 0 units"),
        "{stdout}"
    );
}

#[test]
fn the_full_run_starts_only_podman_and_the_containment_probe_never_cargo_or_itself() {
    let world = make_world();
    let output: Output = run(&world, &world.repository, &["lean", "run", "--dry-run"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let log: String = started(&world);
    assert!(
        !log.lines().any(|line| {
            return line.starts_with("cargo ");
        }),
        "{log}"
    );
    // The only `systemctl` calls are the bounded runner's own probe of the delegated control group (`src/bounded_run.rs`).
    for line in log.lines().filter(|line| {
        return line.starts_with("systemctl ");
    }) {
        assert!(
            line.contains("app.slice"),
            "unexpected systemctl call: {line}"
        );
    }
    assert!(
        log.lines().any(|line| {
            return line.starts_with("podman images ");
        }),
        "the Podman listing must have been asked for: {log}"
    );
    assert!(!log.contains("cargo-shadow"), "{log}");
}

#[test]
fn a_full_run_prints_the_cheap_mechanisms_before_the_units_pass() {
    let world = make_world();
    let output: Output = run(&world, &world.repository, &["lean", "run", "--dry-run"]);
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{stdout} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let at = |prefix: &str| -> usize {
        return stdout
            .lines()
            .position(|line| {
                return line.starts_with(prefix);
            })
            .unwrap_or_else(|| panic!("no line starts with `{prefix}`: {stdout}"));
    };
    // The units pass is the one the run's deadline cuts off, so it must be last;
    // the passes behind it in the plan's order are the ones that starved (measured 2026-11-08),
    // and Podman comes first of the short steps because it frees the drive space they need (issue 7254).
    let short_first: [&str; 5] = [
        "build folders:",
        "podman:",
        "run records:",
        "toolchains:",
        "older-compiler sweep:",
    ];
    let mut previous: usize = 0;
    for prefix in short_first {
        let here: usize = at(prefix);
        assert!(
            here >= previous,
            "`{prefix}` comes before an earlier mechanism: {stdout}"
        );
        previous = here;
    }
}

#[test]
fn outside_a_checkout_the_run_says_so_and_fails() {
    let world = make_world();
    let outside: PathBuf = world.fakes.join("not-a-checkout");
    std::fs::create_dir_all(&outside).expect("directory");
    let output: Output = run(&world, &outside, &["lean", "run", "--dry-run"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("is not inside a Git checkout"));
    // A run that judges nothing ends before it corrects its mount record.
    assert!(!world.state_directory().join("lean-mount-points").exists());
}

/// Writes the installed binary of the fixture and returns where the units go.
fn installed_binary(world: &World) -> PathBuf {
    let toolchain_bin: PathBuf = world.repository.join(".cache").join("chromapm-bin");
    std::fs::create_dir_all(&toolchain_bin).expect("toolchain bin");
    std::fs::write(toolchain_bin.join("cargo-shadow"), b"").expect("binary");
    return world.fakes.join("units");
}

#[test]
fn service_install_without_enabling_writes_the_continuous_service_and_runs_no_systemctl() {
    let world = make_world();
    let units: PathBuf = installed_binary(&world);
    let output: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "service-install",
            "--no-enable",
            "--unit-directory",
            units.to_str().expect("text"),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let service: String =
        std::fs::read_to_string(units.join("cargo-shadow-lean.service")).expect("service unit");
    assert!(service.contains(&format!(
        "ExecStart={}/.cache/chromapm-bin/cargo-shadow lean run",
        world.repository.display()
    )));
    assert!(service.contains("Restart=always") && service.contains("WantedBy=default.target"));
    assert!(
        !units.join("cargo-shadow-lean.timer").exists(),
        "the install writes no timer"
    );
    assert_eq!(started(&world), "");
}

/// A hand-written stand-in for one line of the manager's `systemctl --user list-units --all --no-pager --no-legend --plain`
/// answer,
/// shaped like the `pi-plugins-refresh.service` line captured in
/// `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md` and naming this package's unit:
/// no capture of this unit exists here.
const HELD_SERVICE_LINE: &str = "cargo-shadow-lean.service loaded active running Remove build folders, run records, toolchains and container images nothing needs, continuously (cargo-shadow lean run)";

/// Replaces one of the fixture's fake programs with the script this case needs.
fn replace_fake(
    world: &World,
    name: &str,
    script: &str,
) {
    let program: PathBuf = world.fakes.join(name);
    std::fs::write(&program, script).expect("fake");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
}

/// A hand-written stand-in for `systemctl` that logs every call,
/// answers `list-units` with {@link HELD_SERVICE_LINE} while the `held` marker exists,
/// and deletes the marker on `stop` when the manager is to let go of its copy.
fn write_manager_stand_in(
    world: &World,
    held: &Path,
    lets_go_on_stop: bool,
) {
    let stop_action: String = if lets_go_on_stop {
        format!("rm --force \"{}\"\n", held.display())
    } else {
        String::new()
    };
    let script: String = format!(
        "#!/bin/sh\necho \"systemctl $@\" >> \"{}\"\ncase \" $* \" in\n  *\" list-units \"*)\n    if [ -s \"{}\" ]; then printf '%s\\n' \"{HELD_SERVICE_LINE}\"; fi\n    ;;\n  *\" stop \"*)\n    {stop_action}    ;;\nesac\nexit 0\n",
        world.log.display(),
        held.display(),
    );
    replace_fake(world, "systemctl", &script);
}

#[test]
fn service_install_stops_and_disables_the_once_a_day_timer_before_it_starts_the_service() {
    let world = make_world();
    let units: PathBuf = installed_binary(&world);
    std::fs::create_dir_all(&units).expect("units");
    let timer: PathBuf = units.join("cargo-shadow-lean.timer");
    std::fs::write(&timer, "the unit the daily timer was installed from").expect("old timer");
    let output: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "service-install",
            "--unit-directory",
            units.to_str().expect("text"),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !timer.exists(),
        "the file the daily timer was installed from must go"
    );
    let log: String = started(&world);
    assert!(
        !log.contains("daemon-reload"),
        "the install asks the manager for no reload: {log}"
    );
    let at = |needle: &str| -> usize {
        return log
            .lines()
            .position(|line| {
                return line.contains(needle);
            })
            .unwrap_or_else(|| panic!("no `systemctl` call contains `{needle}`: {log}"));
    };
    let stopped: usize = at("disable --no-reload --now cargo-shadow-lean.timer");
    let asked: usize =
        at("list-units --all --no-pager --no-legend --plain cargo-shadow-lean.service");
    let enabled: usize = at("enable --no-reload --now cargo-shadow-lean.service");
    assert!(
        stopped < asked && asked < enabled,
        "the old timer goes, the manager is asked what it holds, and the service starts without a reload: {log}"
    );
}

#[test]
fn service_install_makes_the_manager_let_go_of_a_copy_it_holds_before_enabling_without_a_reload() {
    let world = make_world();
    let units: PathBuf = installed_binary(&world);
    let held: PathBuf = world.root().join("manager-holds-service");
    std::fs::write(&held, b"held\n").expect("held marker");
    write_manager_stand_in(&world, &held, true);
    let output: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "service-install",
            "--unit-directory",
            units.to_str().expect("text"),
        ],
    );
    let printed: String = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(0), "{printed}");
    let log: String = started(&world);
    assert!(
        !log.contains("daemon-reload"),
        "the install asks the manager for no reload: {log}"
    );
    let at = |needle: &str| -> usize {
        return log
            .lines()
            .position(|line| {
                return line.contains(needle);
            })
            .unwrap_or_else(|| panic!("no `systemctl` call contains `{needle}`: {log}"));
    };
    let reset: usize = at("reset-failed cargo-shadow-lean.service");
    let stop: usize = at("stop cargo-shadow-lean.service");
    let enabled: usize = at("enable --no-reload --now cargo-shadow-lean.service");
    assert!(
        reset < stop && stop < enabled,
        "the manager clears the failed state and stops the service before enabling it: {log}"
    );
    assert!(
        log.lines()
            .filter(|line| {
                return line.contains("list-units") && line.contains("cargo-shadow-lean.service");
            })
            .count()
            >= 2,
        "the manager is asked what it holds before and after the stop: {log}"
    );
}

#[test]
fn service_install_says_the_service_runs_the_older_words_when_the_manager_will_not_let_go() {
    let world = make_world();
    let units: PathBuf = installed_binary(&world);
    let held: PathBuf = world.root().join("manager-holds-service");
    std::fs::write(&held, b"held\n").expect("held marker");
    write_manager_stand_in(&world, &held, false);
    replace_fake(
        &world,
        "loginctl",
        &format!(
            "#!/bin/sh\necho \"loginctl $@\" >> \"{}\"\necho Linger=yes\nexit 0\n",
            world.log.display()
        ),
    );
    let output: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "service-install",
            "--unit-directory",
            units.to_str().expect("text"),
        ],
    );
    let printed: String = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(1), "{printed}");
    let log: String = started(&world);
    assert!(
        !log.contains("daemon-reload"),
        "the install asks the manager for no reload: {log}"
    );
    assert!(
        log.contains("reset-failed cargo-shadow-lean.service"),
        "{log}"
    );
    assert!(log.contains("stop cargo-shadow-lean.service"), "{log}");
    assert!(
        !log.lines().any(|line| {
            return line.contains("enable");
        }),
        "nothing is enabled on words the manager holds instead of the file's: {log}"
    );
    let started_again: usize = log
        .lines()
        .position(|line| {
            return line.contains("start cargo-shadow-lean.service");
        })
        .unwrap_or_else(|| panic!("no start of the service on the words the manager holds: {log}"));
    let stopped: usize = log
        .lines()
        .position(|line| {
            return line.contains("stop cargo-shadow-lean.service");
        })
        .expect("the stop before the start");
    assert!(
        stopped < started_again,
        "the service is stopped, then started again with the words the manager holds: {log}"
    );
    assert!(
        printed.contains("OLDER words the manager holds"),
        "the report says which words run: {printed}"
    );
    assert!(printed.contains(HELD_SERVICE_LINE), "{printed}");
    assert!(
        printed.contains("which is the next boot, or after a reload a person runs with `systemctl --user daemon-reload`"),
        "the report says when the written file counts and names the reload as the person's own: {printed}"
    );
    assert!(
        printed
            .contains("doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md"),
        "the report cites the recorded reload failure beside the command: {printed}"
    );
    assert!(
        units.join("cargo-shadow-lean.service").is_file(),
        "the written file stays in place for the manager's next read"
    );
}

#[test]
fn service_install_stops_before_enabling_when_the_manager_will_not_say_which_units_it_holds() {
    let world = make_world();
    let units: PathBuf = installed_binary(&world);
    replace_fake(
        &world,
        "systemctl",
        &format!(
            "#!/bin/sh\necho \"systemctl $@\" >> \"{}\"\ncase \" $* \" in\n  *\" list-units \"*)\n    echo 'Failed to connect to bus: No such file or directory' >&2\n    exit 1\n    ;;\nesac\nexit 0\n",
            world.log.display()
        ),
    );
    let output: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "service-install",
            "--unit-directory",
            units.to_str().expect("text"),
        ],
    );
    let printed: String = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(1), "{printed}");
    assert!(
        printed.contains("could not ask the user manager which units it holds"),
        "{printed}"
    );
    let log: String = started(&world);
    assert!(
        !log.lines().any(|line| {
            return line.contains("enable");
        }),
        "nothing is enabled when the manager did not say what it holds: {log}"
    );
}

#[test]
fn a_user_manager_that_cannot_stop_the_old_timer_stops_the_install_before_it_writes_anything() {
    let world = make_world();
    let units: PathBuf = installed_binary(&world);
    let manager: PathBuf = world.fakes.join("systemctl");
    std::fs::write(
        &manager,
        "#!/bin/sh\necho 'Failed to connect to bus: No medium found' >&2\nexit 1\n",
    )
    .expect("fake systemctl");
    std::fs::set_permissions(&manager, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let output: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "service-install",
            "--unit-directory",
            units.to_str().expect("text"),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("could not stop cargo-shadow-lean.timer"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !units.join("cargo-shadow-lean.service").exists(),
        "nothing is written while the daily pass could still run"
    );
}

#[test]
fn the_old_timer_install_name_says_what_it_does_now_and_installs_the_continuous_service() {
    let world = make_world();
    let units: PathBuf = installed_binary(&world);
    std::fs::create_dir_all(&units).expect("units");
    std::fs::write(
        units.join("cargo-shadow-lean.timer"),
        "the unit the daily timer was installed from",
    )
    .expect("old timer");
    let output: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "timer-install",
            "--no-enable",
            "--unit-directory",
            units.to_str().expect("text"),
        ],
    );
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{stdout} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("service-install") && stdout.contains("continuous"),
        "the old name must say what it does now: {stdout}"
    );
    let service: String =
        std::fs::read_to_string(units.join("cargo-shadow-lean.service")).expect("service unit");
    assert!(service.contains("Restart=always"), "{service}");
    assert!(!units.join("cargo-shadow-lean.timer").exists());
}

//region The two states of the mount rule: a build folder whose file system is not mounted, and a mount point that holds a stray file

/// The dated nightly the two states' fixtures install and pin.
const THE_NIGHTLY: &str = "nightly-2026-10-01";
/// Its installed spelling,
/// which is the folder rustup keeps it in and the folder the build base keys trees under.
const THE_INSTALLED_NIGHTLY: &str = "nightly-2026-10-01-x86_64-unknown-linux-gnu";
/// How long ago the fixtures installed their nightly,
/// which is past the seven-day grace period.
const THIRTY_DAYS: u64 = 30 * 86_400;
/// How long ago the fixtures last wrote their build tree,
/// which is past the seven-day idle bar.
const TEN_DAYS: u64 = 10 * 86_400;

/// A world whose Cargo configuration names a build base inside the fixture,
/// with a rustup home and a state home of its own,
/// so no pass of it reads or writes anything of this account.
fn make_mount_world() -> World {
    let world: World = make_world();
    let base: PathBuf = base_of(&world);
    std::fs::write(
        world.cargo_home.join("config.toml"),
        format!(
            "[build]\nbuild-dir = \"{}/{{workspace-path-hash}}\"\n",
            base.display()
        ),
    )
    .expect("Cargo configuration");
    return world;
}

/// The build base the fixture's Cargo configuration names.
fn base_of(world: &World) -> PathBuf {
    return world.root().join("build-base");
}

/// Moves one entry's modification time `seconds` back.
fn dated_back(
    path: &Path,
    seconds: u64,
) {
    let when: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(seconds);
    std::fs::File::open(path)
        .expect("open for its times")
        .set_modified(when)
        .expect("set the time");
}

/// Moves the modification time of every entry below `path`,
/// and of `path` itself,
/// `seconds` back.
fn age_everything(
    path: &Path,
    seconds: u64,
) {
    for entry in std::fs::read_dir(path).expect("a listing of the fixture") {
        let found: PathBuf = entry.expect("an entry").path();
        if found.is_dir() {
            age_everything(&found, seconds);
        }
        dated_back(&found, seconds);
    }
    dated_back(path, seconds);
}

/// Installs the fixture's dated nightly in the fixture's own rustup home,
/// past the grace period.
fn add_installed_nightly(world: &World) -> PathBuf {
    let installed: PathBuf = world
        .rustup_home
        .join("toolchains")
        .join(THE_INSTALLED_NIGHTLY);
    std::fs::create_dir_all(installed.join("bin")).expect("the installed toolchain");
    std::fs::write(installed.join("bin").join("rustc"), b"").expect("a program of it");
    age_everything(&installed, THIRTY_DAYS);
    return installed;
}

/// Writes a `rust-toolchain.toml` that pins the fixture's nightly.
fn pin_the_nightly(directory: &Path) {
    std::fs::create_dir_all(directory).expect("the folder the pin goes in");
    std::fs::write(
        directory.join("rust-toolchain.toml"),
        format!("[toolchain]\nchannel = \"{THE_NIGHTLY}\"\n"),
    )
    .expect("a pin file");
}

/// Makes the keyed build tree a workspace named by its ledger has,
/// ten days idle,
/// with one unit in it.
fn add_keyed_tree(
    world: &World,
    workspace: &Path,
) -> PathBuf {
    let tree: PathBuf = cargo_shadow::lean_keyed_folder::keyed_build_dir(
        &base_of(world),
        THE_INSTALLED_NIGHTLY,
        workspace,
    );
    let profile: PathBuf = tree.join("debug");
    for directory in [".fingerprint", "deps", "build", "incremental"] {
        std::fs::create_dir_all(profile.join(directory)).expect("a profile directory");
    }
    std::fs::write(profile.join(".cargo-build-lock"), b"").expect("a lock file");
    add_unit_in(&profile, "alpha", 111, 0);
    std::fs::write(
        tree.join(".cargo-shadow-workspace"),
        format!("{}\n", workspace.display()),
    )
    .expect("the ledger");
    age_everything(&tree, TEN_DAYS);
    return tree;
}

/// What the binary printed on both streams,
/// so a failure names everything the run said.
fn everything(output: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Medium 1 of the second-pass read of `0.1.5-alpha.26`:
/// the build folder's own file system is not mounted,
/// so the base is an ordinary folder that holds nothing,
/// every ledger under it answers `NotFound`,
/// and the one nightly the ledger-named workspace pins was retired with no line about the base.
/// The state is built as the read built it:
/// the base folder is there and empty,
/// and the same fixture with the base in place is the control that shows the nightly is otherwise kept.
#[test]
fn a_build_base_whose_file_system_is_not_mounted_retires_no_nightly_and_the_line_names_the_folder()
{
    let world: World = make_mount_world();
    let nightly: PathBuf = add_installed_nightly(&world);
    let workspace: PathBuf = world.root().join("live").join("only-a-ledger-names-this");
    pin_the_nightly(&workspace);
    let tree: PathBuf = add_keyed_tree(&world, &workspace);
    // What: the base is there, so the pin of the workspace the ledger names is read and the nightly is kept for it.
    // Why: this arm is the control of the other: the same fixture answers `would retire 1` only when the base's contents are gone.
    let there: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains,trees"],
    );
    let printed: String = everything(&there);
    assert_eq!(there.status.code(), Some(0), "{printed}");
    assert!(
        printed.contains("1 dated nightlies judged; would retire 0"),
        "the nightly the workspace pins is kept while the base is there: {printed}"
    );
    assert!(
        printed.contains("rust-toolchain.toml"),
        "the line names the pin file that keeps the nightly: {printed}"
    );
    assert!(tree.exists());
    // What: the dataset that holds the base is not mounted, so the base is an ordinary empty folder.
    // Why: nothing about the fixture changes but that, so any difference in the answer is the base's state.
    std::fs::remove_dir_all(base_of(&world)).expect("the base's contents go");
    std::fs::create_dir_all(base_of(&world)).expect("the mount point stays an empty folder");
    let unmounted: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains,trees"],
    );
    let after: String = everything(&unmounted);
    assert_eq!(unmounted.status.code(), Some(0), "{after}");
    assert!(
        after.contains("would retire 0"),
        "no nightly is retired while the base may be a file system that is not mounted: {after}"
    );
    assert!(
        after.contains("no dated nightly is retired"),
        "one line says that the nightlies are kept for a folder the pass could not read: {after}"
    );
    assert!(
        after.contains(&format!("{}", base_of(&world).display())),
        "the line names the folder that could not be read: {after}"
    );
    assert!(
        after.contains("mount it and run again")
            || after.contains("a file system that is not mounted there answers as this does"),
        "the line says what a person does about it: {after}"
    );
    assert!(
        nightly.exists(),
        "the nightly is still installed after the dry run"
    );
    assert!(
        !started(&world).contains("toolchain uninstall"),
        "no uninstall was started: {}",
        started(&world)
    );
}

//region The mount point is the fact, wherever it stands above the missing path

/// What:
/// `fn the_mount_record(world: &World) -> PathBuf` is where the fixture's pass keeps the mount points it saw.
/// Why:
/// Every state of this region is told by one file,
/// and a state a pass has not written yet is a state no arm may rest on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMountRecord = (world: World): string => join(world.stateDirectory(), 'lean-mount-points');
/// ```
fn the_mount_record(world: &World) -> PathBuf {
    return world.state_directory().join("lean-mount-points");
}

/// Writes a record naming these mount points,
/// the way a pass that saw them writes it:
/// `mount <path>`,
/// one to a line under the header the record's writer writes,
/// and the mark of a whole record after them,
/// which a reader of this version requires before it reads a line.
fn record_mount_points(
    world: &World,
    points: &[&Path],
) {
    std::fs::create_dir_all(world.state_directory()).expect("the state directory");
    let mut text: String = String::from(
        "# the mount points a pass of cargo-shadow has seen a file system mounted at, one to a line\n",
    );
    for point in points {
        text.push_str(&format!("mount {}\n", point.display()));
    }
    text.push_str("# end of the record: every line above it was written by one pass\n");
    std::fs::write(the_mount_record(world), text).expect("the record of a mount point");
}

/// Writes a record whose mount points were last mounted from a ZFS pool that is not imported,
/// which the fake `zfs` of a fixture lists none of,
/// so the forgetting rule keeps every one of the lines:
/// a run judges without a line it forgets,
/// and these arms are about a line it keeps.
fn record_mount_points_of_an_exported_pool(
    world: &World,
    points: &[&Path],
) {
    std::fs::create_dir_all(world.state_directory()).expect("the state directory");
    let mut text: String = String::from(
        "# the mount points a pass of cargo-shadow has seen a file system mounted at, one to a line\n",
    );
    for point in points {
        text.push_str(&format!(
            "mount {}\n# zfs-pool an-exported-pool\n",
            point.display()
        ));
    }
    text.push_str("# end of the record: every line above it was written by one pass\n");
    std::fs::write(the_mount_record(world), text).expect("the record of a mount point");
}

/// Two absent workspaces can hide each other behind the first pin error.
/// Each ledger for the same folder counts toward the hold while the report names that folder once.
#[test]
fn one_pass_names_both_folders_that_block_pin_checks() {
    let world: World = make_mount_world();
    let installed: PathBuf = add_installed_nightly(&world);
    let remembered: PathBuf = world.root().join("removed clone: north");
    let empty: PathBuf = world.root().join("old scratch: south");
    std::fs::create_dir(&empty).expect("empty scratch directory");
    record_mount_points_of_an_exported_pool(&world, &[&remembered]);
    for workspace in [
        remembered.join("first"),
        remembered.join("second"),
        empty.join("third"),
    ] {
        add_keyed_tree(&world, &workspace);
    }

    let output: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let printed: String = everything(&output);
    assert_eq!(output.status.code(), Some(0), "{printed}");
    assert!(printed.contains("would retire 0"), "{printed}");
    assert!(printed.contains("retirement frozen by"), "{printed}");
    let rows: Vec<&str> = printed
        .lines()
        .filter(|line| return line.contains(" blocked by "))
        .collect();
    assert_eq!(rows.len(), 2, "{printed}");
    for (folder, cause) in [(&remembered, "remembered mount"), (&empty, "empty folder")] {
        assert!(
            rows.iter()
                .any(|line| return line.contains(&format!("blocked by {cause} {folder:?}"))),
            "{printed}"
        );
    }
    let blocked: usize = rows
        .iter()
        .map(|line| {
            return line
                .split_whitespace()
                .next()
                .expect("a count")
                .parse::<usize>()
                .expect("pin checks");
        })
        .sum();
    assert!(blocked >= 3, "{printed}");
    assert!(
        printed.contains(&format!("retirement frozen by {blocked} ")),
        "{printed}"
    );
    assert!(installed.is_dir());
    assert!(recorded_mount_points(&world).contains(&remembered.display().to_string()));
    assert!(
        std::fs::read_dir(empty)
            .expect("empty directory")
            .next()
            .is_none()
    );
    assert!(!started(&world).contains("toolchain uninstall"));
}

/// One more registered worktree than the row limit must leave exactly one entry out.
/// Each remembered mount blocks the whole checkout before its individual pin files are read.
#[test]
fn nine_blocked_folders_print_eight_rows_and_the_omitted_count() {
    let world: World = make_world();
    add_installed_nightly(&world);

    // What: give each remembered mount its own registered checkout in this fixture.
    // Why: an empty directory by itself is not a checkout and would never reach the pin reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of names) writeFile(join(git, 'worktrees', name, 'gitdir'), join(root, name, '.git'))
    // ```
    let mut blocked: Vec<PathBuf> = Vec::new();
    for index in 1..=9 {
        let name: String = format!("blocked-{index}");
        let folder: PathBuf = world.root().join(&name);
        let entry: PathBuf = world.repository.join(".git/worktrees").join(&name);
        std::fs::create_dir_all(&entry).expect("a worktree registration");
        std::fs::create_dir(&folder).expect("a bare mount point");
        std::fs::write(entry.join("gitdir"), format!("{}/.git\n", folder.display()))
            .expect("the path Git registers");
        blocked.push(folder);
    }
    let points: Vec<&Path> = blocked.iter().map(PathBuf::as_path).collect();
    record_mount_points(&world, &points);
    let output: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let printed: String = everything(&output);
    assert_eq!(output.status.code(), Some(0), "{printed}");
    assert!(printed.contains("lean run: 10 checkouts"), "{printed}");
    assert!(printed.contains("retirement frozen by 9 "), "{printed}");
    let rows: Vec<&str> = printed
        .lines()
        .filter(|line| {
            return line.contains("blocked by remembered mount") || line.contains("more folder");
        })
        .collect();
    assert_eq!(rows.len(), 9, "{printed}");
    for (line, folder) in rows.iter().zip(&blocked).take(8) {
        assert_eq!(
            *line,
            format!("  1 pin check blocked by remembered mount {folder:?}"),
            "{printed}"
        );
    }
    assert_eq!(rows[8], "  1 more folder entry omitted", "{printed}");
}

/// The toolchain and tree passes use the same pin observations.
/// Unrelated mechanisms do not need that report.
#[test]
fn report_a_shared_pin_hold_once_and_only_for_mechanisms_that_check_pins() {
    let world: World = make_mount_world();
    let lost: PathBuf = world.root().join("missing");
    record_mount_points_of_an_exported_pool(&world, &[&lost]);
    add_keyed_tree(&world, &lost.join("crate"));
    for (only, expected) in [("trees", 0), ("toolchains,trees", 1), ("records", 0)] {
        let output: Output = run(
            &world,
            &world.repository,
            &["lean", "run", "--dry-run", "--only", only],
        );
        let printed: String = everything(&output);
        assert_eq!(output.status.code(), Some(0), "{printed}");
        let count: usize = printed
            .lines()
            .filter(|line| return line.contains(&format!("blocked by remembered mount {lost:?}")))
            .count();
        assert_eq!(count, expected, "{only} {printed}");
    }
}

/// The line count of the record,
/// and the folders it names.
fn recorded_mount_points(world: &World) -> Vec<String> {
    let text: String =
        std::fs::read_to_string(the_mount_record(world)).expect("the record a pass wrote");
    return text
        .lines()
        .filter_map(|line| {
            // What: a line is `mount <path>`, so the folder is the whole of what stands after the prefix.
            // Why: the record keeps the shape 0.1.5-alpha.29 reads, and a fixture that read a second out of it would
            // stop holding the writer to that shape.
            return line.strip_prefix("mount ").map(|point| {
                return point.to_owned();
            });
        })
        .collect();
}

/// Medium 1 of the second-pass read of `0.1.5-alpha.27`:
/// the build base's dataset is not mounted,
/// something has recreated the folder the pass asks about,
/// and the nightly that only a ledger on that dataset pins was retired with no line about the base.
/// The record names the base,
/// and the state with no record is the control that shows the fixture can still retire.
#[test]
fn a_build_base_a_pass_saw_mounted_retires_no_nightly_while_it_holds_a_recreated_folder() {
    let world: World = make_mount_world();
    add_installed_nightly(&world);
    // What: the workspace that only the ledger names lies on the dataset that is away, so it and its pin file are not there.
    // Why: with the workspace there, its own `rust-toolchain.toml` is read and the nightly is kept for it whatever the base says.
    let workspace: PathBuf = world
        .root()
        .join("datasets")
        .join("test-scratch")
        .join("a-run")
        .join("crate");
    let tree: PathBuf = add_keyed_tree(&world, &workspace);
    assert!(
        base_of(&world).join("toolchain").is_dir(),
        "the fixture's base holds the folder the guard asks about, as a build leaves it"
    );
    let without: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains,trees"],
    );
    let unreported: String = everything(&without);
    assert_eq!(without.status.code(), Some(0), "{unreported}");
    assert!(
        unreported.contains("would retire 1"),
        "with no record the base is judged by what was written into it, which is the state the read measured: {unreported}"
    );
    record_mount_points_of_an_exported_pool(&world, &[&base_of(&world)]);
    let recorded: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains,trees"],
    );
    let keeping: String = everything(&recorded);
    assert_eq!(recorded.status.code(), Some(0), "{keeping}");
    assert!(
        keeping.contains("would retire 0"),
        "no nightly is retired while the base a pass saw mounted is not mounted: {keeping}"
    );
    assert!(
        keeping.contains(&format!("{}", base_of(&world).display())),
        "the line names the base whose file system is not mounted: {keeping}"
    );
    assert!(
        keeping.contains("retirement frozen by"),
        "the line that counts the nightlies says the retirement is frozen rather than that there was nothing to retire: {keeping}"
    );
    // What: the tree in the recreated folder is judged by its own evidence, which is what the read of `0.1.5-alpha.26` recorded as sound.
    // Why: removing what a build wrote into a bare mount point removes the copy the outage made, and not anything of the file system that is
    // away; only the nightly the ledger pins is what this arm is about.
    assert!(tree.exists(), "the tree is still there after the dry run");
}

/// Medium 3 of the second-pass read of `0.1.5-alpha.27`:
/// nothing held the call that keeps the mount points this pass read,
/// so deleting it left every test green while no pass wrote the record again.
/// The two arms are that call and the one that prints the notes of a record the pass could not read.
#[test]
fn a_pass_keeps_the_mount_points_it_reads_and_prints_the_note_of_a_record_it_could_not_read() {
    let world: World = make_mount_world();
    add_installed_nightly(&world);
    pin_the_nightly(&world.repository);
    let before: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let written: String = everything(&before);
    assert_eq!(before.status.code(), Some(0), "{written}");
    let points: Vec<String> = recorded_mount_points(&world);
    assert!(
        points.iter().any(|point| {
            return point == "/";
        }),
        "the pass keeps the mount points it read from the table, and / is one of them: {points:?}"
    );
    assert!(
        points.len() > 1,
        "the record holds the table's own mount points rather than one line: {points:?}"
    );
    for point in &points {
        assert!(
            Path::new(point).is_dir(),
            "a line of the record names a folder that is there: {point}"
        );
    }
    // What: the record is there and cannot be read, so the pass prints the note that says which file it was and what the pass did without it.
    // Why: a file that could not be read is a silence, and a silence reads as though the pass had looked.
    std::fs::set_permissions(
        the_mount_record(&world),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("a record that denies the way");
    // What: whether this account reads the mode-000 mount record anyway occupies this control.
    // Why: a run as root does, and the pass then reads the record instead of printing the note (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(theMountRecord(world))) skipOrFail('this account may read a file of mode 0o000...')
    // ```
    if std::fs::read(the_mount_record(&world)).is_ok() {
        std::fs::set_permissions(
            the_mount_record(&world),
            std::fs::Permissions::from_mode(0o600),
        )
        .expect("the record a person can read again");
        // What: the test's name is the name the runner gave its thread.
        // Why: the task leaves a test out of its run by that name.
        let test: String = std::thread::current()
            .name()
            .map(str::to_string)
            .unwrap_or_else(|| {
                return "a_pass_keeps_the_mount_points_it_reads_and_prints_the_note_of_a_record_it_could_not_read"
                    .to_string();
            });
        panic!(
            "cargo-shadow tests: not run [{test}]: this account may read a file of mode 0o000, as a test run as root does, so the record cannot be shown unreadable"
        );
    }
    let unreadable: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let printed: String = everything(&unreadable);
    std::fs::set_permissions(
        the_mount_record(&world),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("the record a person can read again");
    assert_eq!(unreadable.status.code(), Some(0), "{printed}");
    // What: the note says what is at the name, the mode that refuses this user the read, and what a person does about it.
    // Why: the clause this control pinned before (`run the pass again where that file can be read`) sent a person to read the
    // record somewhere else, and a record of this account inside this account's state directory is read nowhere else: the
    // repair is the file's mode or its removal.
    assert!(
        printed.contains("mount record:")
            && printed.contains("lean-mount-points")
            && printed.contains("this user may not read")
            && printed.contains("make it readable by you"),
        "the pass prints the note of the record it could not read, with what a person does about the mode: {printed}"
    );
    assert!(
        !printed.contains("run the pass again where that file can be read"),
        "the note does not send a person to a place this record is read in: {printed}"
    );
}

/// The note about a record of mount points that is a link,
/// and the remedy it names,
/// carried out.
/// The record is read as a regular file and never through a link,
/// so a file a person can read is refused for what it is:
/// the line says so,
/// says what a person does about it,
/// and does not send them to read that file again.
/// The remedy is then the state a pass reads:
/// the text the link leads to is made the file at the record's name,
/// the link goes,
/// and the pass after that reads the record and writes nothing.
#[test]
fn the_note_of_a_record_that_is_a_link_names_the_remedy_and_the_pass_after_it() {
    let world: World = make_mount_world();
    add_installed_nightly(&world);
    pin_the_nightly(&world.repository);
    // What: the first pass reads the mount table and writes the record, so the file under test is one this tool wrote.
    // Why: a link at the name of a record no pass wrote would be the state of a first pass, and the issue is about the record
    // a pass keeps.
    let before: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let written: String = everything(&before);
    assert_eq!(before.status.code(), Some(0), "{written}");
    let record: PathBuf = the_mount_record(&world);
    let text: String = std::fs::read_to_string(&record).expect("the record a pass wrote");
    assert!(
        text.ends_with("# end of the record: every line above it was written by one pass\n"),
        "the record the pass wrote is a whole record: {text}"
    );
    // What: `elsewhere` is a file of the user's beside the state directory, holding the record's own text.
    // Why: a person who keeps a record outside the state directory links to it, and that file is one the pass can read and
    // refuses for the link rather than for the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elsewhere = join(world.root(), 'a-record-of-the-users'); writeFileSync(elsewhere, text); unlinkSync(record)
    // ```
    let elsewhere: PathBuf = world.root().join("a-record-of-the-users");
    std::fs::write(&elsewhere, &text).expect("a copy of the record beside the state directory");
    std::fs::remove_file(&record).expect("the record goes, so the link can take its name");
    // What: a symbolic link at the record's name that leads to that file.
    // Why: it is the state the issue reports, and the pass has to be told about it by a file system rather than by a fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(elsewhere, record)
    // ```
    std::os::unix::fs::symlink(&elsewhere, &record).expect("a link at the record's name");
    // What: `linked` is the pass that meets the link, and `printed` everything it said.
    // Why: the note is the only place a person learns that the record was not read, and its words are the issue's subject.
    let linked: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let printed: String = everything(&linked);
    assert_eq!(linked.status.code(), Some(0), "{printed}");
    assert!(
        printed.contains("mount record:")
            && printed.contains("lean-mount-points")
            && printed.contains("is a symbolic link")
            && printed.contains("never through a link"),
        "the note names the record, what is at its name, and that this tool reads no record through a link: {printed}"
    );
    assert!(
        printed.contains("the file the link leads to may be one you can read")
            && printed.contains("copy its text into a file at the name and take the link away"),
        "the note says a person can read the file the link leads to and what to do with it: {printed}"
    );
    assert!(
        !printed.contains("run the pass again where that file can be read"),
        "the note does not send a person to read a file that can be read and is refused for what it is: {printed}"
    );
    assert_eq!(
        std::fs::read_to_string(&elsewhere).expect("the file the link leads to"),
        text,
        "the file the link leads to is left exactly as it was"
    );
    assert!(
        std::fs::symlink_metadata(&record)
            .expect("the entry at the record's name")
            .file_type()
            .is_symlink(),
        "no pass writes through a link at the record's name"
    );
    // What: the remedy the note gives, carried out: the text the link leads to becomes the file at the record's name, and the
    // link goes.
    // Why: the note claims what a pass does then, and a claim about a pass is held by running one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlinkSync(record); writeFileSync(record, text); unlinkSync(elsewhere)
    // ```
    std::fs::remove_file(&record).expect("the link goes");
    std::fs::write(&record, &text).expect("the text the link led to, as the file at the name");
    std::fs::remove_file(&elsewhere)
        .expect("the file beside the state directory goes with the link");
    let after_remedy: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let read: String = everything(&after_remedy);
    assert_eq!(after_remedy.status.code(), Some(0), "{read}");
    assert!(
        !read.contains("mount record:"),
        "the pass after the remedy reads the record and says nothing about it: {read}"
    );
    assert_eq!(
        std::fs::read_to_string(&record).expect("the record the remedy left"),
        text,
        "the record is read and no pass rewrites it, so the file a person put there is the file that is there"
    );
}

//endregion

//region A path under another spelling, and a clock set forward

/// Eight days:
/// past the seven-day idle bar of a tree,
/// and two days short of the step the clock's own state is built with.
const EIGHT_DAYS: u64 = 8 * 86_400;

/// Two days and a minute:
/// the step the wall clock takes forward in the clock's state,
/// which is longer than the shortest bar of the tool.
const TWO_DAYS_AND_A_MINUTE: u64 = 2 * 86_400 + 60;

/// The record the last pass leaves about the two clocks it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordTheClock = (world: World, wallMovedBy: number, uptimeMovedBy: number): void => { const wall = Math.floor(Date.now() / 1000); const uptime = Math.floor(Number(readFileSync('/proc/uptime', 'utf8').split(' ')[0])); writeFileSync(join(world.stateDirectory(), 'lean-clock'), `cargo-shadow lean clock 1\nwall ${wall - wallMovedBy}\nuptime ${uptime - uptimeMovedBy}\nskew 0\n`); };
/// ```
fn record_the_clock(
    world: &World,
    wall_moved_by: u64,
    uptime_moved_by: u64,
) {
    // What: `wall` is the clock this machine reports now, in whole seconds, which is what a pass reads when it runs next.
    // Why: the record is the second a pass read before this one, so the fixture states it as now less the time that passed.
    let wall: i64 = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock after the epoch")
            .as_secs(),
    )
    .expect("a second the record can hold");
    // What: `uptime` is this machine's own boot clock, read from the file the pass reads.
    // Why: the state the fixture builds is one in which the wall clock moved and the boot clock did not, so the fixture has to
    // state the boot clock this machine actually reports.
    let text: String =
        std::fs::read_to_string("/proc/uptime").expect("this machine's own boot clock");
    let first: &str = text.split_whitespace().next().expect("a first field");
    let uptime: i64 = first.parse::<f64>().expect("seconds of uptime").trunc() as i64;
    std::fs::create_dir_all(world.state_directory()).expect("the state directory");
    std::fs::write(
        world.state_directory().join("lean-clock"),
        format!(
            "cargo-shadow lean clock 1\nwall {}\nuptime {}\nskew 0\n",
            wall - i64::try_from(wall_moved_by).expect("a step a record can hold"),
            uptime - i64::try_from(uptime_moved_by).expect("a move a record can hold")
        ),
    )
    .expect("the record of the two clocks");
}

/// Writes the record a pass reads so that this pass weighs ages eight days after the fixture was written.
/// Why:
/// a build folder's age counts its status-change time,
/// which no call dates back,
/// so the pass's clock is stated ahead instead:
/// a record whose counted step is eight days *behind*,
/// which the pass carries on as it finds it.
/// No pass writes such a record;
/// it is this control's injected clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const putThePassClockAhead = (world: World, wallMovedBy: number): void => { recordTheClock(world, wallMovedBy, 60); replaceSkew(world, -EIGHT_DAYS) }
/// ```
fn put_the_pass_clock_ahead(
    world: &World,
    wall_moved_by: u64,
) {
    record_the_clock(world, wall_moved_by, 60);
    let record: PathBuf = world.state_directory().join("lean-clock");
    let text: String = std::fs::read_to_string(&record).expect("the record just written");
    std::fs::write(
        &record,
        text.replace("skew 0\n", &format!("skew -{EIGHT_DAYS}\n")),
    )
    .expect("the record with the step");
}

/// The wall clock set forward:
/// between two passes of a minute the wall clock moved eight days,
/// so every folder reads eight days older than it is while one day is its bar.
/// The first arm is the ordinary pass and shows the same fixture removing.
#[test]
fn a_wall_clock_set_forward_keeps_a_folder_only_the_step_made_old() {
    let world: World = make_mount_world();
    add_installed_nightly(&world);
    pin_the_nightly(&world.repository);
    let workspace: PathBuf = world.root().join("datasets").join("a-run").join("crate");
    // The workspace stands, so its folder goes by its age alone: a folder of a gone workspace goes at any age.
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::write(workspace.join("Cargo.toml"), "[workspace]\n").expect("manifest");
    let tree: PathBuf = add_keyed_tree(&world, &workspace);
    age_everything(&tree, EIGHT_DAYS);
    // What: a minute of ordinary time moved both of this machine's clocks, which is the pass before every ordinary pass.
    // Why: this arm is the account the state never happens on: the folder is eight days old and goes, and nothing is said about
    // a clock.
    put_the_pass_clock_ahead(&world, 60);
    let ordinary: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--only", "trees"],
    );
    let removed: String = everything(&ordinary);
    assert_eq!(ordinary.status.code(), Some(0), "{removed}");
    assert!(
        removed.contains("removed 1 ("),
        "a folder not built for eight days goes while the two clocks agree: {removed}"
    );
    assert!(
        !removed.contains("moved forward"),
        "an ordinary pass reports no step of the wall clock: {removed}"
    );
    assert!(!tree.exists(), "the folder is gone after the real pass");
    // What: the same folder, and a wall clock eight days and a minute forward of the second the last pass read while the boot
    // clock moved the minute.
    // Why: this is the state: the eight days are mostly the step, so the folder is inside its one-day bar on the clock its files
    // were written on.
    let stepped_tree: PathBuf = add_keyed_tree(&world, &workspace);
    age_everything(&stepped_tree, EIGHT_DAYS);
    put_the_pass_clock_ahead(&world, EIGHT_DAYS);
    let stepped: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--only", "trees"],
    );
    let keeping: String = everything(&stepped);
    assert_eq!(stepped.status.code(), Some(0), "{keeping}");
    assert!(
        keeping.contains("removed 0 ("),
        "a folder only the step made old is kept: {keeping}"
    );
    assert!(
        keeping.contains("the clock:") && keeping.contains("moved forward 8.0 days"),
        "one line says the wall clock moved forward and by how much: {keeping}"
    );
    assert!(
        stepped_tree.exists(),
        "the folder is still there after the real pass"
    );
}

/// High 1 of the second-pass read of `0.1.5-alpha.29`:
/// the retirement of a dated nightly weighed its seven-day grace against the raw wall clock
/// while every other age of the pass was weighed against the clock its files were written on.
/// The state is a nightly nothing pins,
/// changed two days before the step on the clock its files were written on,
/// and a wall clock set eight days forward since the pass before:
/// the nightly is ten days old by the clock the machine now reports and two by the one it was written on.
/// The first arm is the ordinary pass and shows the same fixture retiring the nightly.
#[test]
fn a_wall_clock_set_forward_keeps_a_nightly_only_the_step_pushed_out_of_its_grace() {
    // What: a world with no build base named in its Cargo configuration, so no pin file or ledger of a base is read.
    // Why: a base folder that is not there freezes every retirement, and this control is about the clock alone.
    let world: World = make_world();
    let nightly: PathBuf = add_installed_nightly(&world);
    // What: the nightly changed ten days before this moment, which is two days before the step the record below counts.
    // Why: a grace of seven days keeps it on the clock its files were written on, and the step alone puts it outside it.
    age_everything(&nightly, TEN_DAYS);
    // What: no clock record and no pin file: the pass compares nothing, trusts the wall clock, and retires what is ten days old.
    // Why: this arm is the control of the other, and it is the account the state never happens on.
    let ordinary: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let retiring: String = everything(&ordinary);
    assert_eq!(ordinary.status.code(), Some(0), "{retiring}");
    assert!(
        retiring.contains("would retire 1"),
        "a nightly ten days old goes while the two clocks agree: {retiring}"
    );
    // What: the wall clock moved eight days forward while the boot clock moved the minute, so the pass weighs the nightly against
    // the clock it was written on and reads two days.
    // Why: this is the state, and a nightly retired on the step alone costs one toolchain download and every rebuild of its trees.
    record_the_clock(&world, EIGHT_DAYS, 60);
    let stepped: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let keeping: String = everything(&stepped);
    assert_eq!(stepped.status.code(), Some(0), "{keeping}");
    assert!(
        keeping.contains("would retire 0"),
        "a nightly only the step pushed out of its grace is kept: {keeping}"
    );
    assert!(
        keeping.contains("within the grace period"),
        "the line says the nightly is kept by its grace: {keeping}"
    );
    assert!(
        !started(&world).contains("toolchain uninstall"),
        "no uninstall was started: {}",
        started(&world)
    );
    assert!(nightly.is_dir(), "the nightly is still installed");
}

/// High 4 of the second-pass read of `0.1.5-alpha.29`:
/// a clock record that could not be read was taken for a first pass,
/// which dropped the step it counted and removed on the wall clock.
/// The mount record's rule is the other one:
/// a record that cannot be read keeps every absence open.
/// The first arm has no record at all,
/// which is the ordinary first pass,
/// and shows the same fixture removing.
/// The last arm removes the file the line names and runs the pass again,
/// which is the remedy the line gives;
/// that remedy has a control of its own below,
/// because a run of it here would take the tree the arms after it need.
#[test]
fn a_clock_record_that_cannot_be_read_keeps_every_tree_and_says_so() {
    let world: World = make_mount_world();
    add_installed_nightly(&world);
    pin_the_nightly(&world.repository);
    let workspace: PathBuf = world.root().join("datasets").join("a-run").join("crate");
    let tree: PathBuf = add_keyed_tree(&world, &workspace);
    age_everything(&tree, EIGHT_DAYS);
    // What: a record that reads, which puts the pass's clock eight days after the fixture was written.
    // Why: this arm shows that the fixture still removes.
    put_the_pass_clock_ahead(&world, 60);
    let first: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--only", "trees"],
    );
    let removed: String = everything(&first);
    assert_eq!(first.status.code(), Some(0), "{removed}");
    assert!(
        removed.contains("removed 1 ("),
        "with a record that reads, a tree eight days idle goes: {removed}"
    );
    assert!(!tree.exists(), "the tree is gone after the real pass");
    // What: a folder where the pass keeps its clock record, so the name is there and cannot be read.
    // Why: this is the state: the record holds a step a pass counted and cannot be read now, and a pass that reads its own silence
    // as a first pass removes what the step made look old.
    let kept_tree: PathBuf = add_keyed_tree(&world, &workspace);
    age_everything(&kept_tree, EIGHT_DAYS);
    let clock_record: PathBuf = world.state_directory().join("lean-clock");
    std::fs::remove_file(&clock_record).expect("the record the first pass wrote");
    std::fs::create_dir_all(&clock_record).expect("a folder at the record's name");
    let unreadable: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--only", "trees"],
    );
    let keeping: String = everything(&unreadable);
    assert_eq!(unreadable.status.code(), Some(0), "{keeping}");
    assert!(
        keeping.contains("build folders: nothing is judged and nothing is removed"),
        "the trees pass says it judged nothing rather than that it found nothing to remove: {keeping}"
    );
    assert!(
        !keeping.contains("removed 1 (") && !keeping.contains("would remove 1"),
        "nothing is removed by an age the pass cannot weigh: {keeping}"
    );
    assert!(
        keeping.contains("could not be read") && keeping.contains("lean-clock"),
        "one line names the record the pass could not read: {keeping}"
    );
    // What: the line's remedy, in the words the line uses: check the machine's date, then remove the file, and the next pass trusts
    // the clock the machine reports.
    // Why: a record cut short holds nothing to read, so the line this control replaced sent a person to a repair no pass can carry
    // out, and the remedy a person can carry out has to be the one printed.
    assert!(
        keeping.contains("check the machine's date")
            && keeping.contains("then remove that file")
            && keeping.contains("trusts the clock the machine reports"),
        "the line says what a person does: {keeping}"
    );
    assert!(
        !keeping.contains("read that file") && !keeping.contains("where it can be read"),
        "the line does not point at a file there is nothing to read in: {keeping}"
    );
    assert!(
        kept_tree.exists(),
        "the tree is still there after a pass that could not tell the clock"
    );
    // What: a file at the record's name that is not this record: cut short by a power loss, or written by another version.
    // Why: a record the pass cannot parse is the same state as one it cannot open, and the direction of a guess is removal.
    std::fs::remove_dir(&clock_record).expect("the folder goes");
    std::fs::write(&clock_record, "cargo-shadow lean clock 1\nwall 1\n")
        .expect("a record cut short");
    let cut: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--only", "trees"],
    );
    let half: String = everything(&cut);
    assert_eq!(cut.status.code(), Some(0), "{half}");
    assert!(
        half.contains("build folders: nothing is judged and nothing is removed"),
        "nothing is removed on a record that could not be parsed: {half}"
    );
    assert!(
        !half.contains("removed 1 (") && !half.contains("would remove 1"),
        "nothing is removed on a record that could not be parsed: {half}"
    );
    assert!(
        half.contains("could not be read") && half.contains("lean-clock"),
        "one line names the record that could not be read: {half}"
    );
    assert!(
        half.contains("build folders"),
        "the summary still says what the build-folder step did: {half}"
    );
    assert_eq!(
        std::fs::read_to_string(&clock_record).expect("the record"),
        "cargo-shadow lean clock 1\nwall 1\n",
        "the record the pass could not read is left as it was, so the file the line names is the file a person removes"
    );
    assert!(kept_tree.exists(), "the tree is still there");
    // What: a whole run, which takes all five mechanisms, with the same record at the name it cannot be read at.
    // Why: every mechanism weighs an age, so every one of their lines has to say it judged nothing; a mechanism that printed its own
    // counts here would read as one that looked and found nothing to remove.
    let whole: Output = run(&world, &world.repository, &["lean", "run", "--dry-run"]);
    let silence: String = everything(&whole);
    assert_eq!(whole.status.code(), Some(0), "{silence}");
    assert!(
        silence.contains("could not be read") && silence.contains("lean-clock"),
        "one line names the record the whole run could not read: {silence}"
    );
    for mechanism in [
        "run records",
        "toolchains",
        "podman",
        "build folders",
        "units",
    ] {
        assert!(
            silence.contains(&format!(
                "{mechanism}: nothing is judged and nothing is removed"
            )),
            "the {mechanism} mechanism says it judged nothing, and the line is there to read: {silence}"
        );
    }
    assert!(
        !silence.contains("would remove 1") && !silence.contains("would retire 1"),
        "no mechanism would remove or retire anything on an age it cannot weigh: {silence}"
    );
    assert!(
        kept_tree.exists(),
        "the tree is still there after the whole run"
    );
}

/// The records command of High 4's state:
/// `lean records` sweeps a directory by age on its own,
/// without the run's five mechanisms,
/// so a clock record that cannot be read has to keep its records there too.
/// The first arm shows the same directory swept while the record is one a pass wrote.
#[test]
fn a_clock_record_that_cannot_be_read_keeps_the_run_records_the_command_would_sweep() {
    let world: World = make_world();
    // What: a record of a minute of ordinary time, which is what the pass before any ordinary pass leaves.
    // Why: a record of made-up seconds reads as a step of the wall clock, and this arm needs the two clocks to agree.
    record_the_clock(&world, 60, 60);
    let verification: PathBuf = world.root().join("verification");
    // What: one record of a producer, thirty days idle, which is past the fourteen-day retention.
    // Why: this is the arm that shows the command sweeping at all.
    let record: PathBuf = add_run_record(&verification, "clippy-37qD2W", THIRTY_DAYS);
    let swept: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "records",
            verification.to_str().expect("a path of this fixture"),
        ],
    );
    let removed: String = everything(&swept);
    assert_eq!(swept.status.code(), Some(0), "{removed}");
    assert!(
        removed.contains("run records:") && removed.contains("removed 1"),
        "the command sweeps a record past the retention while the clock record is readable: {removed}"
    );
    assert!(!record.exists(), "the record is gone after the sweep");
    // What: the same record again, and a folder at the clock record's name, so the pass cannot read the record of the two clocks.
    // Why: a step that record holds cannot be told from ordinary time, so the age of every record here is unknown and the command
    // keeps them all.
    let kept: PathBuf = add_run_record(&verification, "clippy-8ZmQ1p", THIRTY_DAYS);
    let clock_record: PathBuf = world.state_directory().join("lean-clock");
    std::fs::remove_file(&clock_record).expect("the record goes");
    std::fs::create_dir_all(&clock_record).expect("a folder at the record's name");
    let withheld: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "records",
            verification.to_str().expect("a path of this fixture"),
        ],
    );
    let keeping: String = everything(&withheld);
    assert_eq!(withheld.status.code(), Some(0), "{keeping}");
    assert!(
        keeping.contains("could not be read") && keeping.contains("lean-clock"),
        "one line names the record the command could not read: {keeping}"
    );
    assert!(
        keeping.contains("run records: nothing is judged and nothing is removed"),
        "the command says it judged nothing rather than that it found nothing to remove: {keeping}"
    );
    assert!(
        kept.exists(),
        "the record is still there after a pass that could not tell the clock"
    );
}

/// The line an unreadable clock record prints,
/// and the remedy it names.
/// A record cut short holds nothing a person can read,
/// so the line says to check the machine's date and then remove the file,
/// and says the next pass trusts the clock the machine reports.
/// This control holds that line's words against the real binary and then carries the remedy out:
/// a run record thirty days old is past the fourteen-day retention,
/// the pass withholds it while the clock record cannot be read,
/// and the pass after the file is removed sweeps it.
#[test]
fn the_line_an_unreadable_clock_record_prints_names_the_remedy_and_the_pass_after_it() {
    let world: World = make_world();
    // What: a record of a minute of ordinary time first, so the fixture's state directory holds a record a pass wrote.
    // Why: the record under test is written over that one, and the fixture's own clock stays the one this machine reports.
    record_the_clock(&world, 60, 60);
    let verification: PathBuf = world.root().join("verification");
    // What: one record of a producer thirty days idle, which is past the fourteen days the command keeps records for.
    // Why: it is what the pass after the remedy removes, so the claim that the next pass trusts the clock is held by a removal.
    let record: PathBuf = add_run_record(&verification, "clippy-2Vt7Kd", THIRTY_DAYS);
    let clock_record: PathBuf = world.state_directory().join("lean-clock");
    std::fs::write(&clock_record, "cargo-shadow lean clock 1\nwall 1\n")
        .expect("a record cut short");
    let withheld: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "records",
            verification.to_str().expect("a path of this fixture"),
        ],
    );
    let line: String = everything(&withheld);
    assert_eq!(withheld.status.code(), Some(0), "{line}");
    assert!(
        line.contains("could not be read") && line.contains("lean-clock"),
        "one line names the record the command could not read: {line}"
    );
    // What: the two things the line has to say, in its own words: what a person does, and what the next pass does.
    // Why: the line this control replaced sent a person to read a file that holds nothing to repair and to run the pass again
    // where it can be read, which no pass does.
    assert!(
        line.contains("check the machine's date")
            && line.contains("then remove that file")
            && line.contains("trusts the clock the machine reports"),
        "the line says to check the date, remove the file, and what the next pass trusts: {line}"
    );
    assert!(
        !line.contains("read that file") && !line.contains("where it can be read"),
        "the line does not point at a file there is nothing to read in: {line}"
    );
    assert!(
        record.exists(),
        "the record is withheld while the clock record cannot be read"
    );
    assert_eq!(
        std::fs::read_to_string(&clock_record).expect("the record"),
        "cargo-shadow lean clock 1\nwall 1\n",
        "the file the line names is the file that is there after the pass"
    );
    // What: the remedy the line gives, carried out: the file is removed and the same command runs again.
    // Why: the line claims what the next pass does, and a claim about a command is held by running that command.
    std::fs::remove_file(&clock_record).expect("the file the line names is removed");
    let after_remedy: Output = run(
        &world,
        &world.repository,
        &[
            "lean",
            "records",
            verification.to_str().expect("a path of this fixture"),
        ],
    );
    let swept: String = everything(&after_remedy);
    assert_eq!(after_remedy.status.code(), Some(0), "{swept}");
    assert!(
        !swept.contains("could not be read"),
        "the pass after the remedy reads no unreadable record: {swept}"
    );
    assert!(
        swept.contains("run records:") && swept.contains("removed 1"),
        "the pass after the remedy trusts the clock the machine reports and sweeps the record past its retention: {swept}"
    );
    assert!(
        !record.exists(),
        "the record is gone after the pass that trusts the clock"
    );
}

/// A run record of a producing task:
/// a directory of its own with one log file,
/// dated `age_seconds` back.
fn add_run_record(
    directory: &Path,
    name: &str,
    age_seconds: u64,
) -> PathBuf {
    let path: PathBuf = directory.join(name);
    std::fs::create_dir_all(&path).expect("the record's own folder");
    std::fs::write(path.join("log"), b"5").expect("the record's log");
    age_everything(&path, age_seconds);
    return path;
}

//region A build base whose own folder went with its dataset

/// A build base whose own folder went with its dataset,
/// one of the five states the second-pass read of `0.1.5-alpha.28` names:
/// nothing names the base,
/// its ledgers are out of reach rather than empty,
/// and the nightly a pin file under it names was retired with no line about the base.
/// The first arm has the base,
/// its ledger and the pin file,
/// and shows the same fixture keeping the nightly.
#[test]
fn a_build_base_whose_own_folder_is_not_there_retires_no_nightly_and_the_line_names_it() {
    let world: World = make_mount_world();
    let installed: PathBuf = add_installed_nightly(&world);
    let workspace: PathBuf = base_of(&world).join("a").join("ws");
    std::fs::create_dir_all(&workspace).expect("the workspace on the dataset");
    pin_the_nightly(&workspace);
    let tree: PathBuf = add_keyed_tree(&world, &workspace);
    age_everything(&tree, TEN_DAYS);
    // What: the base, its ledger and the pin file the ledger leads to are all there, so the pin is read and the nightly is kept.
    // Why: this is the arm that shows the fixture's pin reaches the nightly at all.
    let with_base: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let keeping: String = everything(&with_base);
    assert_eq!(with_base.status.code(), Some(0), "{keeping}");
    assert!(
        keeping.contains("would retire 0"),
        "the pin file of the workspace the ledger names keeps the nightly: {keeping}"
    );
    // What: the base's own folder goes, which is the state: its dataset is away and the mount point went with it.
    // Why: the pin file is out of reach and not absent, and a nightly retired on that reading is one download and every rebuild of
    // its trees.
    std::fs::remove_dir_all(base_of(&world)).expect("the base's own folder goes with its dataset");
    let without: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let frozen: String = everything(&without);
    assert_eq!(without.status.code(), Some(0), "{frozen}");
    assert!(
        frozen.contains("would retire 0"),
        "no nightly is retired while the base's own folder is not there: {frozen}"
    );
    assert!(
        frozen.contains(&format!("{}", base_of(&world).display()))
            && frozen.contains("not there at all"),
        "the line names the base and the state: {frozen}"
    );
    assert!(
        !started(&world).contains("toolchain uninstall"),
        "no uninstall was started: {}",
        started(&world)
    );
    assert!(installed.is_dir(), "the nightly is still installed");
}

//endregion

//region The clock the Podman pass judges an image's age by

/// The id of the image nothing uses,
/// twelve characters,
/// which is what `podman images` prints and what the inspect answer is cut to.
const AN_OLD_IMAGE: &str = "aaaaaaaaaaaa";

/// The id of the newest image of the same repository,
/// which the judgement keeps as the repository's current one in either arm.
const THE_NEWEST_IMAGE: &str = "bbbbbbbbbbbb";

/// Writes a stand-in `podman` that answers the four calls the pass makes,
/// and the log it appends to.
/// Why:
/// The pass is the real `run_podman`,
/// which starts the `podman` its search path names,
/// and this fixture's search path begins with the folder this program is written in.
/// It is a stand-in built from the shapes `parse_images`,
/// `parse_volumes` and `RealPodman::image_id_of` read,
/// so no claim about this machine's Podman rests on it.
fn a_podman_that_lists_two_images(
    world: &World,
    old_created: i64,
    new_created: i64,
) {
    let images: String = format!(
        "[{{\"Id\":\"{AN_OLD_IMAGE}\",\"Names\":[\"localhost/fixture:old\"],\"Created\":{old_created}}},\
         {{\"Id\":\"{THE_NEWEST_IMAGE}\",\"Names\":[\"localhost/fixture:new\"],\"Created\":{new_created}}}]"
    );
    let program: PathBuf = world.fakes.join("podman");
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\n\
             printf '%s\\n' \"$*\" >> \"{log}\"\n\
             case \"$1\" in\n\
             images) printf '%s\\n' '{images}' ;;\n\
             ps) printf '%s\\n' '[]' ;;\n\
             volume) printf '%s\\n' '[]' ;;\n\
             image) case \"$5\" in localhost/fixture:old) printf '%s\\n' 'sha256:{AN_OLD_IMAGE}' ;; *) printf '%s\\n' 'sha256:{THE_NEWEST_IMAGE}' ;; esac ;;\n\
             *) exit 0 ;;\n\
             esac\n",
            log = world.log.display()
        ),
    )
    .expect("write the stand-in podman");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
}

/// What:
/// `fn the_podman_pass_weighs_an_image_on_the_corrected_clock_and_not_the_wall_clock()` is the control of the clock the Podman pass
/// reads:
/// one image nothing uses and one tag of its repository that is newer,
/// so the age alone decides the older one,
/// with the wall clock set forward two days.
/// Why:
/// The eight-day-old image is six days old to the corrected clock and inside the seven-day grace,
/// and eight days old to the wall clock,
/// so a pass that read `now_seconds()` instead of `pass_now()` at `lean_run_steps.rs:374` would say it would remove it.
/// Nothing in the suite set a step for this pass,
/// which is M-2 of the second-pass read of `0.1.5-alpha.29`.
#[test]
fn the_podman_pass_weighs_an_image_on_the_corrected_clock_and_not_the_wall_clock() {
    let world: World = make_world();
    let wall: i64 = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock after the epoch")
            .as_secs(),
    )
    .expect("a second the fixture can hold");
    a_podman_that_lists_two_images(
        &world,
        wall - i64::try_from(EIGHT_DAYS).expect("an age in seconds"),
        wall - 60,
    );
    // What: the first arm is a minute of ordinary time, which moved both of this machine's clocks and no step.
    // Why: the image is eight days old and past the seven-day grace, so this arm shows the fixture removing and the pass reading
    // the clock it was given.
    record_the_clock(&world, 60, 60);
    let ordinary: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "podman"],
    );
    let removing: String = everything(&ordinary);
    assert_eq!(ordinary.status.code(), Some(0), "{removing}");
    assert!(
        started(&world).contains("images --all --format json"),
        "the pass never listed the images this control wrote: {removing} {}",
        started(&world)
    );
    assert!(
        removing.contains("podman: would remove 1 images"),
        "an image eight days old is past the seven-day grace while the two clocks agree: {removing}"
    );
    // What: the second arm is the same images with the wall clock set two days and a minute forward of the last pass's second.
    // Why: the image is six days old to the corrected clock and inside the grace, and eight days old to the wall clock, so a pass
    // that read the wall clock itself would still say it would remove it.
    record_the_clock(&world, TWO_DAYS_AND_A_MINUTE, 60);
    let stepped: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "podman"],
    );
    let keeping: String = everything(&stepped);
    assert_eq!(stepped.status.code(), Some(0), "{keeping}");
    assert!(
        keeping.contains("podman: would remove 0 images"),
        "an image six days old to the corrected clock was judged against the wall clock: {keeping}"
    );
}

/// Writes a stand-in `podman` in which removing one image takes its parent with it.
/// Why:
/// `podman rmi` removes the untagged parents of the image it removes,
/// so a later question of the same pass is about an image that no longer exists.
/// The words and exit statuses are what `podman` 6.2.1 answered on 2026-12-23 for a made-up id:
/// `image inspect` says `image not known` with status 125,
/// `image exists` ends with status 1.
/// The storage failure of the fourth image is made up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPodmanWhereARemovalTakesTheParent(world: World, created: number): void
/// ```
fn a_podman_where_a_removal_takes_the_parent(
    world: &World,
    created: i64,
) {
    let mut rows: Vec<String> = Vec::new();
    for id in ["cccccccccccc", "dddddddddddd", "eeeeeeeeeeee"] {
        rows.push(format!(
            "{{\"Id\":\"{id}\",\"Names\":null,\"Created\":{created}}}"
        ));
    }
    let images: String = format!("[{}]", rows.join(","));
    let program: PathBuf = world.fakes.join("podman");
    // What: the file `taken` is made by the removal of the child and is what makes the parent gone afterwards.
    // Why: each call of the stand-in is its own process, so what one removed has to be on disk for the next to see it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (command === 'rmi' && id === child) writeFileSync(taken, '');
    // ```
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\n\
             printf '%s\\n' \"$*\" >> \"{log}\"\n\
             gone() {{ [ \"$1\" = dddddddddddd ] && [ -e \"{taken}\" ]; }}\n\
             case \"$1 $2\" in\n\
             'images '*) printf '%s\\n' '{images}' ;;\n\
             'ps '*|'volume '*) printf '%s\\n' '[]' ;;\n\
             'rmi cccccccccccc') : > \"{taken}\" ;;\n\
             'image exists') if gone \"$3\"; then exit 1; fi ;;\n\
             'image inspect') if [ \"$4\" = '{{{{json .RepoTags}}}}' ]; then printf '[]\\n'; exit 0; fi\n\
             if gone \"$5\"; then echo \"Error: $5: image not known\" >&2; exit 125; fi\n\
             if [ \"$5\" = eeeeeeeeeeee ]; then echo 'Error: a made-up storage failure' >&2; exit 125; fi\n\
             printf 'sha256:%s\\n' \"$5\" ;;\n\
             *) exit 99 ;;\n\
             esac\n",
            log = world.log.display(),
            taken = world.root().join("taken").display()
        ),
    )
    .expect("write the stand-in podman");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
}

/// What:
/// `fn an_image_that_is_gone_is_counted_and_never_reported_as_kept()` is the control of an image a removal of the same pass took.
/// Why:
/// A real pass of 2026-12-23 printed 89 lines saying it kept images that did not exist.
#[test]
fn an_image_that_is_gone_is_counted_and_never_reported_as_kept() {
    let world: World = make_world();
    let wall: i64 = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock after the epoch")
            .as_secs(),
    )
    .expect("a second the fixture can hold");
    a_podman_where_a_removal_takes_the_parent(
        &world,
        wall - i64::try_from(EIGHT_DAYS).expect("an age in seconds"),
    );
    record_the_clock(&world, 60, 60);
    let output: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--only", "podman"],
    );
    let said: String = everything(&output);
    assert!(
        !said.contains("dddddddddddd"),
        "the pass spoke of an image that was gone: {said}"
    );
    // What: the other failure of the same question is the control that a real failure still keeps and says why.
    // Why: a pass that dropped every failed question would pass the check above.
    assert!(
        said.contains("keeping image eeeeeeeeeeee: the reference eeeeeeeeeeee could not be asked again: Error: a made-up storage failure"),
        "{said}"
    );
    assert!(
        said.contains("podman: removed 1 images, 0 working containers, 0 stopped containers and 0 volumes; 1 images were gone when this run came to them; kept 1 images"),
        "{said}"
    );
    assert!(
        said.contains("kept 1 images, 0 working containers, 0 other containers and 0 volumes; podman listed 3 images;"),
        "{said}"
    );
}

//endregion

//region A build folder goes and its workspace's pin stays

use cargo_shadow::lean_remembered_workspaces::REMEMBERED_FOLDER;

/// A world with an installed nightly that one workspace,
/// which is no checkout of the repository,
/// pins,
/// and that workspace's keyed build folder,
/// with the pass clock eight days ahead so the folder is past its one-day bar.
fn a_world_whose_only_pin_is_behind_a_build_folder() -> (World, PathBuf, PathBuf, PathBuf) {
    let world: World = make_mount_world();
    let nightly: PathBuf = add_installed_nightly(&world);
    let workspace: PathBuf = world.root().join("elsewhere").join("a-clone");
    pin_the_nightly(&workspace);
    let tree: PathBuf = add_keyed_tree(&world, &workspace);
    put_the_pass_clock_ahead(&world, 60);
    return (world, nightly, workspace, tree);
}

/// The text of every record of a remembered workspace in the fixture's state directory.
fn remembered_workspaces(world: &World) -> Vec<String> {
    let folder: PathBuf = world.state_directory().join(REMEMBERED_FOLDER);
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found: Vec<String> = Vec::new();
    for entry in entries {
        found.push(std::fs::read_to_string(entry.expect("an entry").path()).expect("a record"));
    }
    return found;
}

/// One run of the named steps that removes for real.
fn run_the_steps(
    world: &World,
    steps: &str,
) -> String {
    let output: Output = run(world, &world.repository, &["lean", "run", "--only", steps]);
    let printed: String = everything(&output);
    assert_eq!(output.status.code(), Some(0), "{printed}");
    return printed;
}

/// The folder step and the toolchain step in one run:
/// the folder and its ledger are set aside before the pins are read,
/// and the nightly the workspace pins stays.
/// A dry run before it writes no record.
#[test]
fn a_nightly_stays_when_the_folder_of_the_workspace_that_pins_it_goes_in_the_same_run() {
    let (world, nightly, workspace, tree) = a_world_whose_only_pin_is_behind_a_build_folder();
    let dry: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "trees,toolchains"],
    );
    assert_eq!(dry.status.code(), Some(0), "{}", everything(&dry));
    assert_eq!(remembered_workspaces(&world), Vec::<String>::new());
    let printed: String = run_the_steps(&world, "trees,toolchains");
    assert!(!tree.exists(), "the folder goes: {printed}");
    assert!(
        !started(&world).contains("toolchain uninstall"),
        "the pinned nightly is not uninstalled: {printed}"
    );
    assert!(nightly.is_dir());
    assert_eq!(
        remembered_workspaces(&world),
        vec![workspace.display().to_string()]
    );
}

/// The folder step in one run and the toolchain step in a later one:
/// the ledger is gone by then,
/// and the nightly still stays.
/// The workspace then goes,
/// and the run after forgets it and retires the nightly,
/// which is the control that shows the fixture's nightly goes when nothing pins it.
#[test]
fn a_nightly_stays_after_the_folder_went_in_an_earlier_run_until_the_workspace_is_gone() {
    let (world, nightly, workspace, tree) = a_world_whose_only_pin_is_behind_a_build_folder();
    let first: String = run_the_steps(&world, "trees");
    assert!(!tree.exists(), "the folder goes: {first}");
    let later: String = run_the_steps(&world, "trees,toolchains");
    assert!(
        !started(&world).contains("toolchain uninstall"),
        "the pinned nightly is not uninstalled: {later}"
    );
    assert!(nightly.is_dir());
    std::fs::remove_dir_all(&workspace).expect("the workspace goes");
    std::fs::write(world.root().join("elsewhere").join("kept"), b"").expect("a neighbour");
    // Before the entry is forgotten, a run that only reads pins takes nothing from a workspace that is gone,
    // not even from a pin file above where it stood.
    pin_the_nightly(&world.root().join("elsewhere"));
    let reading: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "toolchains"],
    );
    let read: String = everything(&reading);
    assert!(read.contains("would retire 1"), "{read}");
    std::fs::remove_file(world.root().join("elsewhere").join("rust-toolchain.toml"))
        .expect("the pin above goes");
    let last: String = run_the_steps(&world, "trees,toolchains");
    assert_eq!(
        remembered_workspaces(&world),
        Vec::<String>::new(),
        "{last}"
    );
    assert!(
        started(&world).contains("toolchain uninstall"),
        "a nightly nothing pins is retired: {last}"
    );
}

/// A remembered workspace that is not there,
/// in a folder that holds nothing,
/// may be on a file system that is not mounted:
/// it is not forgotten,
/// and no nightly is retired.
#[test]
fn a_remembered_workspace_that_may_be_on_a_drive_that_is_not_there_is_not_forgotten() {
    let (world, nightly, workspace, _tree) = a_world_whose_only_pin_is_behind_a_build_folder();
    run_the_steps(&world, "trees");
    std::fs::remove_dir_all(&workspace).expect("the drive's content goes");
    let printed: String = run_the_steps(&world, "trees,toolchains");
    assert_eq!(
        remembered_workspaces(&world),
        vec![workspace.display().to_string()],
        "{printed}"
    );
    assert!(
        !started(&world).contains("toolchain uninstall"),
        "no nightly is retired: {printed}"
    );
    assert!(nightly.is_dir());
}

/// The lines of one run that tell of workspaces nobody could write down.
fn lines_about_the_unremembered(printed: &str) -> Vec<&str> {
    return printed
        .lines()
        .filter(|line| return line.contains("could not be remembered"))
        .collect();
}

/// A workspace whose path cannot be written down does not keep its build folder:
/// the folder goes,
/// one line counts the workspaces for the whole step,
/// and the list that cannot be read keeps every nightly.
#[test]
fn a_build_folder_goes_although_its_workspace_cannot_be_written_down() {
    let (world, nightly, _workspace, tree) = a_world_whose_only_pin_is_behind_a_build_folder();
    let other: PathBuf = add_keyed_tree(&world, &world.root().join("elsewhere").join("another"));
    std::fs::create_dir_all(world.root().join("elsewhere").join("another")).expect("it is there");
    std::fs::write(world.state_directory().join(REMEMBERED_FOLDER), b"")
        .expect("a file where the records go");
    let printed: String = run_the_steps(&world, "trees,toolchains");
    assert!(
        !tree.exists() && !other.exists(),
        "the folders go: {printed}"
    );
    let lines: Vec<&str> = lines_about_the_unremembered(&printed);
    assert_eq!(lines.len(), 1, "{printed}");
    assert!(
        lines[0].contains("2 whose record could not be written"),
        "{printed}"
    );
    assert!(
        !started(&world).contains("toolchain uninstall"),
        "{printed}"
    );
    assert!(nightly.is_dir());
}

/// A ledger that is there and cannot be read hides which workspace to remember,
/// and keeps its folder no more than any other:
/// the folder goes and one line says so.
#[test]
fn a_build_folder_whose_ledger_cannot_be_read_goes() {
    let (world, _nightly, _workspace, tree) = a_world_whose_only_pin_is_behind_a_build_folder();
    std::fs::write(tree.join(".cargo-shadow-workspace"), b"").expect("an empty ledger");
    age_everything(&tree, TEN_DAYS);
    let printed: String = run_the_steps(&world, "trees");
    assert!(!tree.exists(), "the folder goes: {printed}");
    let lines: Vec<&str> = lines_about_the_unremembered(&printed);
    assert_eq!(lines.len(), 1, "{printed}");
    assert!(
        lines[0].contains("1 whose ledger could not be read"),
        "{printed}"
    );
}

/// The drive is full while the records are written:
/// the run is started with a file size limit of nothing,
/// and with the signal for passing it ignored,
/// so every write of bytes into any file fails as it does on a full drive,
/// while names can still be made,
/// renamed and removed.
/// The folders go all the same.
#[test]
fn the_build_folders_go_while_the_drive_is_full_and_no_record_can_be_written() {
    let (world, _nightly, _workspace, tree) = a_world_whose_only_pin_is_behind_a_build_folder();
    let other: PathBuf = add_keyed_tree(&world, &world.root().join("elsewhere").join("another"));
    std::fs::create_dir_all(world.root().join("elsewhere").join("another")).expect("it is there");
    let output: Output = Command::new("sh")
        .args(["-c", "trap '' XFSZ; ulimit -f 0; exec \"$0\" \"$@\""])
        .arg(built_executable())
        .args(["lean", "run", "--only", "trees"])
        .current_dir(&world.repository)
        .env("CARGO_HOME", &world.cargo_home)
        .env("HOME", world.root())
        .env("RUSTUP_HOME", &world.rustup_home)
        .env("XDG_STATE_HOME", &world.state_home)
        .output()
        .expect("start the binary under the limit");
    let printed: String = everything(&output);
    assert_eq!(output.status.code(), Some(0), "{printed}");
    assert!(
        !tree.exists() && !other.exists(),
        "the folders go: {printed}"
    );
    let lines: Vec<&str> = lines_about_the_unremembered(&printed);
    assert_eq!(lines.len(), 1, "{printed}");
    assert!(
        lines[0].contains("2 whose record could not be written")
            && lines[0].contains("File too large"),
        "{printed}"
    );
    assert_eq!(remembered_workspaces(&world), Vec::<String>::new());
}

//endregion

//region One run forgets a dead mount point and judges without it (issue 7267)

/// A world with an installed nightly,
/// a record naming a mount point that is gone for good
/// (nothing declares it and its folder holds files of its own),
/// and a remembered workspace below that mount point which is not there.
/// While the line stands,
/// the workspace may be on a drive that is away,
/// so its pin files cannot be read and every dated nightly stays.
fn a_world_whose_only_hold_is_behind_a_dead_mount_point() -> (World, PathBuf, PathBuf) {
    let world: World = make_mount_world();
    add_installed_nightly(&world);
    // A build base that holds nothing would freeze retirement for a reason of its own.
    std::fs::create_dir_all(base_of(&world)).expect("the build base");
    std::fs::write(base_of(&world).join("a-neighbour"), b"").expect("the base holds something");
    let drive: PathBuf = world.root().join("an-old-drive");
    std::fs::create_dir_all(&drive).expect("the folder the drive left");
    std::fs::write(drive.join("a-file-of-its-own"), b"x").expect("a file of its own");
    record_mount_points(&world, &[&drive]);
    let workspace: PathBuf = drive.join("a-clone");
    let list: PathBuf = world.state_directory().join(REMEMBERED_FOLDER);
    std::fs::create_dir_all(&list).expect("the list of remembered workspaces");
    std::fs::write(list.join("entry"), workspace.display().to_string()).expect("an entry");
    return (world, drive, workspace);
}

/// One run is enough:
/// the line goes,
/// the workspace below it is forgotten,
/// and the nightly only that workspace held is retired.
#[test]
fn one_run_forgets_a_dead_mount_point_its_workspace_and_the_nightly_it_held() {
    let (world, drive, _workspace) = a_world_whose_only_hold_is_behind_a_dead_mount_point();
    let printed: String = run_the_steps(&world, "trees,toolchains");
    assert!(
        printed.contains(&format!("mount record: forgot {drive:?}")),
        "{printed}"
    );
    assert!(
        !recorded_mount_points(&world).contains(&drive.display().to_string()),
        "{printed}"
    );
    assert_eq!(
        remembered_workspaces(&world),
        Vec::<String>::new(),
        "{printed}"
    );
    assert!(
        started(&world).contains(&format!(
            "rustup toolchain uninstall {THE_INSTALLED_NIGHTLY}"
        )),
        "the nightly is retired in the same run: {printed}"
    );
    assert!(!printed.contains("next pass"), "{printed}");
}

/// A dry run answers what that real run does,
/// says that it judged without the line,
/// and leaves the line,
/// the workspace's entry and the nightly where they are.
#[test]
fn a_dry_run_judges_as_if_the_dead_mount_point_were_forgotten_and_changes_nothing_of_it() {
    let (world, drive, workspace) = a_world_whose_only_hold_is_behind_a_dead_mount_point();
    let output: Output = run(
        &world,
        &world.repository,
        &["lean", "run", "--dry-run", "--only", "trees,toolchains"],
    );
    let printed: String = everything(&output);
    assert_eq!(output.status.code(), Some(0), "{printed}");
    assert!(
        printed.contains(&format!("mount record: would forget {drive:?}"))
            && printed.contains("this dry run judges as if it were forgotten"),
        "{printed}"
    );
    assert!(printed.contains("would retire 1"), "{printed}");
    assert!(
        recorded_mount_points(&world).contains(&drive.display().to_string()),
        "{printed}"
    );
    assert_eq!(
        remembered_workspaces(&world),
        vec![workspace.display().to_string()]
    );
    assert!(
        !started(&world).contains("toolchain uninstall"),
        "{printed}"
    );
}

/// A worktree on a mount of its own,
/// registered and remembered,
/// whose pin is the only thing that names the installed nightly.
/// The mount is real:
/// the run is started in a user and mount namespace of its own,
/// with a `tmpfs` at the worktree's folder.
struct MountedWorktree {
    world: World,
    worktree: PathBuf,
    registration: PathBuf,
}

/// Builds that world.
/// A host that gives this account no user namespace cannot mount anything,
/// and the test says so.
fn a_world_with_a_worktree_on_its_own_mount(test: &str) -> MountedWorktree {
    let probe: Output = Command::new("unshare")
        .args(["--user", "--map-root-user", "--mount", "true"])
        .output()
        .expect("start unshare");
    assert!(
        probe.status.success(),
        "cargo-shadow tests: not run [{test}]: this host gives no user and mount namespace ({})",
        everything(&probe).trim()
    );
    let world: World = make_mount_world();
    add_installed_nightly(&world);
    std::fs::create_dir_all(base_of(&world)).expect("the build base");
    std::fs::write(base_of(&world).join("a-neighbour"), b"").expect("the base holds something");
    let worktree: PathBuf = world.repository.join(".claude/worktrees/one");
    std::fs::create_dir_all(&worktree).expect("the worktree's folder");
    // An empty folder of worktrees would be a hold of its own, since nothing tells it from a mount point with nothing mounted.
    std::fs::write(world.repository.join(".claude/worktrees/a-neighbour"), b"")
        .expect("the folder of worktrees holds something");
    let registration: PathBuf = world.repository.join(".git/worktrees/one");
    std::fs::create_dir_all(&registration).expect("a worktree registration");
    std::fs::write(
        registration.join("gitdir"),
        format!("{}/.git\n", worktree.display()),
    )
    .expect("the path Git registers");
    let list: PathBuf = world.state_directory().join(REMEMBERED_FOLDER);
    std::fs::create_dir_all(&list).expect("the list of remembered workspaces");
    std::fs::write(list.join("entry"), worktree.display().to_string()).expect("an entry");
    return MountedWorktree {
        world,
        worktree,
        registration,
    };
}

/// One real run in the namespace,
/// with the worktree mounted and its pin file written before the run starts.
fn run_with_the_worktree_mounted(mounted: &MountedWorktree) -> String {
    let path: String = format!(
        "{}:{}",
        mounted.world.fakes.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let start: String = format!(
        "mount -t tmpfs fixture \"$1\" && printf '[toolchain]\\nchannel = \"{THE_NIGHTLY}\"\\n' > \"$1/rust-toolchain.toml\" && shift && exec \"$@\""
    );
    let output: Output = Command::new("unshare")
        .args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
        ])
        .args(["sh", "-c", &start, "sh"])
        .arg(&mounted.worktree)
        .arg(built_executable())
        .args(["lean", "run", "--only", "trees,podman,toolchains"])
        .current_dir(&mounted.world.repository)
        .env("PATH", path)
        .env("CARGO_HOME", &mounted.world.cargo_home)
        .env("HOME", mounted.world.root())
        .env("RUSTUP_HOME", &mounted.world.rustup_home)
        .env("XDG_STATE_HOME", &mounted.world.state_home)
        .env_remove("RUSTUP_TOOLCHAIN")
        .output()
        .expect("start the binary in a namespace");
    let printed: String = everything(&output);
    assert_eq!(output.status.code(), Some(0), "{printed}");
    return printed;
}

/// The control of the test that removes the worktree during the run:
/// while the worktree stays,
/// its pin keeps the nightly.
#[test]
fn a_worktree_that_stays_mounted_through_a_run_keeps_the_nightly_it_pins() {
    let mounted: MountedWorktree = a_world_with_a_worktree_on_its_own_mount(
        "a_worktree_that_stays_mounted_through_a_run_keeps_the_nightly_it_pins",
    );
    let exported: PathBuf = mounted.world.root().join("on-an-exported-pool");
    record_mount_points_of_an_exported_pool(&mounted.world, &[&exported]);
    let printed: String = run_with_the_worktree_mounted(&mounted);
    // The mounts are read twice in this run, and a line that still holds the second time is not printed again.
    assert_eq!(
        printed
            .matches("kept 1 mount points that are not mounted")
            .count(),
        1,
        "{printed}"
    );
    assert!(printed.contains("retired 0"), "{printed}");
    assert!(printed.contains("a pin file of a checkout"), "{printed}");
    assert!(
        !started(&mounted.world).contains("toolchain uninstall"),
        "{printed}"
    );
}

/// The worktree is unmounted and removed after the run began and before the nightlies are judged:
/// the fake `podman` does it,
/// and the Podman step comes before the toolchain step.
/// The line is forgotten when the judging begins,
/// so the nightly goes in this run.
#[test]
fn a_worktree_removed_during_a_run_no_longer_holds_its_nightly_in_that_run() {
    let mounted: MountedWorktree = a_world_with_a_worktree_on_its_own_mount(
        "a_worktree_removed_during_a_run_no_longer_holds_its_nightly_in_that_run",
    );
    let folder: std::path::Display<'_> = mounted.worktree.display();
    std::fs::write(
        mounted.world.fakes.join("podman"),
        format!(
            "#!/bin/sh\nif umount '{folder}' 2>/dev/null; then rmdir '{folder}' && rm -r '{}'; echo removed-the-worktree >> '{}'; fi\nexit 0\n",
            mounted.registration.display(),
            mounted.world.log.display()
        ),
    )
    .expect("a podman that removes the worktree");
    let printed: String = run_with_the_worktree_mounted(&mounted);
    assert!(
        started(&mounted.world).contains("removed-the-worktree"),
        "{printed}"
    );
    assert!(
        printed.contains(&format!("mount record: forgot {:?}", mounted.worktree)),
        "{printed}"
    );
    assert!(
        !printed.contains("mount lost during this pass"),
        "{printed}"
    );
    assert!(
        started(&mounted.world).contains(&format!(
            "rustup toolchain uninstall {THE_INSTALLED_NIGHTLY}"
        )),
        "the nightly is retired in the same run: {printed}"
    );
}

//endregion

//region A removed worktree keeps only what it was read to pin (issues 7267 and 7268)

/// A second installed nightly,
/// past the grace period,
/// which nothing pins.
const ANOTHER_NIGHTLY: &str = "nightly-2026-09-01-x86_64-unknown-linux-gnu";

/// The last worktree of a repository is read by one real run and removed while the next one runs:
/// the fake `podman` unmounts and removes it,
/// before the nightlies are judged.
/// The folder of worktrees is then empty,
/// which looks like a mount point with nothing mounted,
/// so the worktree cannot be read.
/// Its remembered pin stands in for it:
/// the nightly it pinned stays and the other goes,
/// in that same run.
/// The mount point the worktree was on is forgotten in that run too.
#[test]
fn a_worktree_read_before_and_removed_during_a_run_keeps_only_the_nightly_it_pinned() {
    let mounted: MountedWorktree = a_world_with_a_worktree_on_its_own_mount(
        "a_worktree_read_before_and_removed_during_a_run_keeps_only_the_nightly_it_pinned",
    );
    // This worktree is the last one: nothing else is in the folder of worktrees.
    std::fs::remove_file(
        mounted
            .world
            .repository
            .join(".claude/worktrees/a-neighbour"),
    )
    .expect("the neighbour goes");
    let first: String = run_with_the_worktree_mounted(&mounted);
    assert!(first.contains("retired 0"), "{first}");
    let other: PathBuf = mounted
        .world
        .rustup_home
        .join("toolchains")
        .join(ANOTHER_NIGHTLY);
    std::fs::create_dir_all(other.join("bin")).expect("another installed toolchain");
    std::fs::write(other.join("bin").join("rustc"), b"").expect("a program of it");
    age_everything(&other, THIRTY_DAYS);
    let folder: std::path::Display<'_> = mounted.worktree.display();
    std::fs::write(
        mounted.world.fakes.join("podman"),
        format!(
            "#!/bin/sh\nif umount '{folder}' 2>/dev/null; then rmdir '{folder}' && rm -r '{}'; echo removed-the-worktree >> '{}'; fi\nexit 0\n",
            mounted.registration.display(),
            mounted.world.log.display()
        ),
    )
    .expect("a podman that removes the worktree");
    let printed: String = run_with_the_worktree_mounted(&mounted);
    assert!(
        started(&mounted.world).contains("removed-the-worktree"),
        "{printed}"
    );
    assert!(
        printed.contains(&format!("mount record: forgot {:?}", mounted.worktree)),
        "{printed}"
    );
    assert!(
        started(&mounted.world).contains(&format!("rustup toolchain uninstall {ANOTHER_NIGHTLY}")),
        "the nightly nothing pins is retired: {printed}"
    );
    assert!(
        !started(&mounted.world).contains(&format!(
            "rustup toolchain uninstall {THE_INSTALLED_NIGHTLY}"
        )),
        "the nightly the removed worktree pinned stays: {printed}"
    );
}

//endregion
