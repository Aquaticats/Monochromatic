//! Exercises the CLI and one running controller using a disposable sysfs tree.

/// Parsing the real command arguments exercises Clap's generated grammar.
use clap::Parser;
/// Standard fixture filesystem operations.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};
/// A fixture owns its directory and removes it when the test ends.
use tempfile::TempDir;

/// The shipped law,
/// its tuning defaults and the interval a ceiling is kept in.
use crate::feedback::{
    DEFAULT_ERROR_GAIN,
    DEFAULT_HEADROOM_DEGREES,
    DEFAULT_PERIOD_MS,
    DEFAULT_RATE_GAIN,
    FrequencyRange,
    Law,
    MILLISECONDS_PER_SECOND,
    Pass,
};
/// Exercise the actual post-stop cleanup entry point's policy code.
use crate::policy::release_all;
/// Publish and read real runtime requests.
use crate::target::{
    MILLIDEGREES,
    Target,
    read_target,
};
/// Parse the same command the user runs.
use crate::{
    Cli,
    Service,
    run,
};
/// Parse explicit sensor identities and construct the same watcher as the service.
use crate::{
    sensor::parse_sensor,
    service::{
        Paths,
        Watcher,
    },
};

/// Fixture values in the units exposed by Linux.
const FLOOR: u64 = 2_000_000;
/// The highest trip point the fixture's policy names,
/// in kilohertz.
const MAXIMUM: u64 = 6_000_000;
/// The wanted temperature the fixture's target file holds,
/// in millidegrees Celsius.
const TARGET: i32 = 80_000;
/// How far under the target the fixture's watcher aims,
/// in degrees Celsius.
const HEADROOM: u16 = 3;
/// The temperature the fixture's watcher aims at,
/// in millidegrees Celsius.
const AIM: i32 = TARGET - HEADROOM as i32 * MILLIDEGREES;

/// The law the package ships,
/// with the period and gains an operator gets without arguments.
fn law() -> Law {
    return Law {
        period_ms: DEFAULT_PERIOD_MS,
        error_gain: DEFAULT_ERROR_GAIN,
        rate_gain: DEFAULT_RATE_GAIN,
    };
}

/// Kilohertz the error term moves the ceiling per degree of distance from the aim,
/// at the shipped period.
fn per_degree() -> u64 {
    // The law applies a per-second gain over one period and reads millidegrees.
    return DEFAULT_ERROR_GAIN * DEFAULT_PERIOD_MS / MILLISECONDS_PER_SECOND;
}

/// Kilohertz one degree of error crosses,
/// so a single pass reaches the fixture's floor from its maximum.
fn steep_law() -> Law {
    // Apply the whole range over one degree of error in one period.
    let error_gain = (MAXIMUM - FLOOR) * MILLISECONDS_PER_SECOND / DEFAULT_PERIOD_MS;
    return Law {
        period_ms: DEFAULT_PERIOD_MS,
        error_gain,
        rate_gain: DEFAULT_RATE_GAIN,
    };
}

/// One pass at the fixture's interval with the reading and the aim in millidegrees.
fn pass_at(
    previous_ceiling: u64,
    previous_sample: Option<i32>,
    sample: i32,
    aim: i32,
    running: Option<u64>,
) -> Pass {
    return Pass {
        previous_ceiling,
        previous_sample,
        sample,
        aim,
        running,
        range: FrequencyRange {
            floor: FLOOR,
            maximum: MAXIMUM,
        },
    };
}

/// Own the tree supplying the watcher and stage CPUFreq attributes in it.
struct Fixture {
    /// Private directory for every write in this test.
    directory: TempDir,
    /// Hwmon chip selected by driver and label.
    chip: PathBuf,
}

/// Builds the fixture's policy and its hwmon chip once,
/// and holds the private directory both live in.
/// TypeScript pseudocode
/// ```ts
/// // The class whose constructor below stages the fixture.
/// ```
impl Fixture {
    /// Create one policy and one hwmon chip with two temperature inputs.
    fn new() -> Self {
        // What
        // `expect` throws a test failure if the operation fails, adding the provided message.
        // Why
        // Failed fixture setup should report which step failed instead of reaching sysfs.
        // TypeScript pseudocode
        // const directory = createDisposableDirectoryOrThrow(join(packageRoot, "target"));
        let build = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
        // Individual fixtures are isolated under the existing build directory.
        fs::create_dir_all(&build).expect("create fixture build directory");
        // Pass the build directory to tempfile so no test state reaches the global temporary directory.
        let directory = TempDir::new_in(build).expect("create private CPU temperature fixture");
        // Build paths inside the disposable directory.
        let chip = directory.path().join("hwmon/hwmon4");
        // Stage names and sensor values using the same attribute spellings as Linux.
        fs::create_dir_all(&chip).expect("create hwmon chip");
        fs::write(chip.join("name"), "demo-chip\n").expect("write chip name");
        fs::write(chip.join("temp1_label"), "Package id 0\n").expect("write package label");
        fs::write(chip.join("temp2_label"), "Chiplet 1\n").expect("write chiplet label");
        // Store both paths after taking an owned copy of the chip's path.
        let result = Self {
            directory,
            chip,
        };
        // Use an explicitly lower sample for the package, so selection of the hotter chiplet matters.
        result.sample(TARGET);
        result.policy("policy0");
        return result;
    }

    /// Locate the target file and journal expected by the CLI.
    fn runtime(&self) -> &Path {
        // Return the fixture's owned root as a borrowed path.
        return self.directory.path();
    }

    /// Stage a fresh CPUFreq policy with its own attributes.
    fn policy(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.policy_with_floor(name, FLOOR);
    }

    /// Stage a CPUFreq policy whose floor is its own,
    /// as a mixed-core host reports.
    fn policy_with_floor(
        &self,
        name: &str,
        floor: u64,
    ) -> PathBuf {
        // Add a CPUFreq policy without changing any existing one.
        let path = self.runtime().join("cpufreq").join(name);
        // Create the directory tree for the named policy.
        fs::create_dir_all(&path).expect("create CPUFreq policy");
        // Populate the fixture's Linux frequency attributes.
        fs::write(path.join("cpuinfo_max_freq"), MAXIMUM.to_string())
            .expect("write hardware maximum");
        fs::write(path.join("scaling_min_freq"), floor.to_string()).expect("write frequency floor");
        fs::write(path.join("scaling_max_freq"), MAXIMUM.to_string())
            .expect("write initial ceiling");
        // A released policy runs at its own maximum until the fixture lowers it.
        fs::write(path.join("scaling_cur_freq"), MAXIMUM.to_string())
            .expect("write running frequency");
        return path;
    }

    /// Set one policy's running frequency,
    /// which the law reads before a cut.
    fn running(
        &self,
        name: &str,
        value: u64,
    ) {
        fs::write(
            self.runtime()
                .join("cpufreq")
                .join(name)
                .join("scaling_cur_freq"),
            value.to_string(),
        )
        .expect("write running frequency");
    }

    /// Report a hardware average frequency for one policy,
    /// which the law prefers over the frequency the policy requests.
    fn average(
        &self,
        name: &str,
        value: u64,
    ) {
        fs::write(
            self.runtime()
                .join("cpufreq")
                .join(name)
                .join("cpuinfo_avg_freq"),
            value.to_string(),
        )
        .expect("write average frequency");
    }

    /// Set the hotter chiplet reading in millidegrees.
    fn sample(
        &self,
        value: i32,
    ) {
        // Give the package a valid lower reading, making the source of the cap observable.
        fs::write(
            self.chip.join("temp1_input"),
            (value - i32::from(HEADROOM) * MILLIDEGREES).to_string(),
        )
        .expect("write package sample");
        // Write the value the control loop should use.
        fs::write(self.chip.join("temp2_input"), value.to_string()).expect("write chiplet sample");
    }

    /// Submit a request through the command-line parser and dispatcher.
    fn request(
        &self,
        value: &str,
    ) {
        // Format the existing disposable runtime directory as an argument.
        let runtime = self.runtime().to_str().expect("UTF-8 fixture path");
        // Use the same syntax as the user's command.
        let cli = Cli::try_parse_from(["setMaxCpuTemp", "--runtime-dir", runtime, value])
            .expect("parse live target command");
        // Write the real target protocol into the fixture.
        run(cli).expect("publish live target");
    }

    /// Read a policy's currently requested ceiling.
    fn ceiling(
        &self,
        name: &str,
    ) -> u64 {
        // Use the fixture path exclusively and parse the written value.
        let path = self
            .runtime()
            .join("cpufreq")
            .join(name)
            .join("scaling_max_freq");
        let text = fs::read_to_string(path).expect("read test frequency ceiling");
        return text.trim().parse().expect("numeric test frequency ceiling");
    }

    /// Create the real watcher with both channel selectors.
    fn watcher(&self) -> Watcher {
        return self.watcher_with(HEADROOM, law());
    }

    /// Create a watcher with the headroom and law a test needs.
    fn watcher_with(
        &self,
        headroom: u16,
        law: Law,
    ) -> Watcher {
        // Borrow configured text while constructing the owned selectors.
        let package = parse_sensor("demo-chip:Package id 0").expect("parse label selector");
        let chiplet = parse_sensor("demo-chip:temp2_input").expect("parse raw input selector");
        // All three runtime paths point inside the same fixture.
        let paths = Paths {
            runtime: self.runtime().to_path_buf(),
            hwmon: self.runtime().join("hwmon"),
            cpufreq: self.runtime().join("cpufreq"),
        };
        // Transfer ownership of the configuration to the watcher.
        return Watcher::new(paths, vec![package, chiplet], headroom, law);
    }
}

/// A reading under the aim raises the ceiling by the error term.
#[test]
fn raises_the_ceiling_while_under_the_aim() {
    let ceiling = MAXIMUM / 2;
    let sample = AIM - 3 * MILLIDEGREES;
    let next = law().next_ceiling(pass_at(ceiling, Some(sample), sample, AIM, None));
    assert_eq!(next, ceiling + per_degree() * 3);
}

/// A reading over the aim cuts the ceiling by the error term.
#[test]
fn cuts_the_ceiling_while_over_the_aim() {
    let ceiling = MAXIMUM / 2;
    let sample = AIM + 3 * MILLIDEGREES;
    let next = law().next_ceiling(pass_at(ceiling, Some(sample), sample, AIM, None));
    assert_eq!(next, ceiling - per_degree() * 3);
}

/// At the aim the rate term alone decides the direction,
/// and a pass without a previous reading has none.
#[test]
fn follows_the_rate_term_at_the_aim() {
    let ceiling = MAXIMUM / 2;
    // The reading fell one degree, so the ceiling may rise.
    let cooled = law().next_ceiling(pass_at(ceiling, Some(AIM + MILLIDEGREES), AIM, AIM, None));
    assert_eq!(cooled, ceiling + DEFAULT_RATE_GAIN);
    // The reading rose one degree, so the ceiling must come down.
    let heated = law().next_ceiling(pass_at(ceiling, Some(AIM - MILLIDEGREES), AIM, AIM, None));
    assert_eq!(heated, ceiling - DEFAULT_RATE_GAIN);
    // The first pass of an episode has no previous reading to compare.
    let first = law().next_ceiling(pass_at(ceiling, None, AIM, AIM, None));
    assert_eq!(first, ceiling);
}

/// A hot reading stops at the floor.
#[test]
fn clamps_the_ceiling_at_the_floor() {
    // Two degrees of error cross the whole range under the steep law.
    let sample = AIM + 2 * MILLIDEGREES;
    let next = steep_law().next_ceiling(pass_at(MAXIMUM, Some(sample), sample, AIM, None));
    assert_eq!(next, FLOOR);
}

/// A cold reading stops at the hardware maximum.
#[test]
fn clamps_the_ceiling_at_the_hardware_maximum() {
    // Two degrees of error cross the whole range under the steep law.
    let sample = AIM - 2 * MILLIDEGREES;
    let next = steep_law().next_ceiling(pass_at(FLOOR, Some(sample), sample, AIM, None));
    assert_eq!(next, MAXIMUM);
}

/// A cut starts from the frequency the cores run at while the ceiling is over it.
#[test]
fn starts_a_cut_from_the_running_frequency() {
    // The cores run half a gigahertz under the released ceiling.
    let running = MAXIMUM - 500_000;
    let sample = AIM + 3 * MILLIDEGREES;
    let next = law().next_ceiling(pass_at(MAXIMUM, Some(sample), sample, AIM, Some(running)));
    assert_eq!(next, running - per_degree() * 3);
}

/// A cut keeps the ceiling as its base while the running frequency is not under it.
#[test]
fn cuts_from_the_ceiling_under_the_running_frequency() {
    let ceiling = MAXIMUM / 2;
    let sample = AIM + 3 * MILLIDEGREES;
    let next = law().next_ceiling(pass_at(ceiling, Some(sample), sample, AIM, Some(MAXIMUM)));
    assert_eq!(next, ceiling - per_degree() * 3);
    // A policy running exactly at its ceiling leaves nothing to start a cut from.
    let at_ceiling = law().next_ceiling(pass_at(ceiling, Some(sample), sample, AIM, Some(ceiling)));
    assert_eq!(at_ceiling, ceiling - per_degree() * 3);
}

/// A reading at the floor leaves the ceiling as the cut's starting point,
/// so one idle moment cannot cross the whole range.
#[test]
fn ignores_a_running_frequency_at_the_floor() {
    let sample = AIM + 3 * MILLIDEGREES;
    let next = law().next_ceiling(pass_at(MAXIMUM, Some(sample), sample, AIM, Some(FLOOR)));
    assert_eq!(next, MAXIMUM - per_degree() * 3);
}

/// The same reading at the number cuts only when there is headroom.
#[test]
fn cuts_at_the_number_only_with_headroom() {
    // What
    // Both fixtures read exactly the target; only the headroom differs.
    // Why
    // The owner chose an aim under the number, so the size of that gap is what
    // decides whether a reading on the number leaves the ceiling alone.
    let without = Fixture::new();
    without.request("80");
    let mut plain = without.watcher_with(0, law());
    let outcome = plain.step();
    assert!(outcome.error.is_none(), "{:?}", outcome.lines);
    // With no distance from the aim and no previous reading, nothing moves.
    assert_eq!(without.ceiling("policy0"), MAXIMUM);

    let aimed = Fixture::new();
    aimed.request("80");
    let mut below = aimed.watcher_with(HEADROOM, law());
    below.step();
    // The same reading is three degrees over the aim, so the ceiling comes down.
    assert_eq!(
        aimed.ceiling("policy0"),
        MAXIMUM - per_degree() * u64::from(HEADROOM)
    );
}

/// A target change moves the ceiling and off releases it.
#[test]
fn changes_target_and_releases_live() {
    let fixture = Fixture::new();
    // Add a second policy so a one-policy implementation would fail this test.
    fixture.policy("policy1");
    let mut watcher = fixture.watcher();
    fixture.request("80");
    // Feed the same hot sample at the new target and inspect both ceiling writes.
    let first = watcher.step();
    assert!(first.error.is_none(), "{:?}", first.lines);
    let cooled = fixture.ceiling("policy0");
    assert!(cooled < MAXIMUM);
    assert_eq!(fixture.ceiling("policy1"), cooled);
    fixture.request("85");
    // Raising the target restores the degrees the first cut took.
    let raised = watcher.step();
    assert!(raised.error.is_none(), "{:?}", raised.lines);
    assert_eq!(
        fixture.ceiling("policy0"),
        cooled + per_degree() * (85 - 80 - u64::from(HEADROOM))
    );
    fixture.request("off");
    // The off token restores every journaled request in one pass.
    watcher.step();
    assert_eq!(fixture.ceiling("policy0"), MAXIMUM);
    assert_eq!(fixture.ceiling("policy1"), MAXIMUM);
}

/// A new CPUFreq policy receives the ceiling in force.
#[test]
fn caps_a_policy_that_comes_online() {
    let fixture = Fixture::new();
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let first = watcher.step();
    assert!(first.error.is_none(), "{:?}", first.lines);
    // The policy appears while the controller is already below its maximum.
    fixture.policy("policy1");
    let joined = watcher.step();
    assert!(joined.error.is_none(), "{:?}", joined.lines);
    assert_eq!(fixture.ceiling("policy1"), fixture.ceiling("policy0"));
}

/// A missing selected input holds every floor and is re-resolved on recovery.
#[test]
fn holds_the_floor_after_sensor_loss() {
    let fixture = Fixture::new();
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let first = watcher.step();
    assert!(first.error.is_none(), "{:?}", first.lines);
    // Simulate a device returning at a different index, with its original identity.
    let new_chip = fixture.runtime().join("hwmon/hwmon9");
    fs::rename(&fixture.chip, &new_chip).expect("re-enumerate chip");
    let lost = watcher.step();
    assert!(lost.error.is_some());
    assert_eq!(fixture.ceiling("policy0"), FLOOR);
    // A cool reading at the new path allows the controller to raise the ceiling.
    fs::write(new_chip.join("temp2_input"), "50000").expect("write cool chiplet sample");
    fs::write(new_chip.join("temp1_input"), "50000").expect("write cool package sample");
    let recovered = watcher.step();
    assert!(recovered.error.is_none(), "{:?}", recovered.error);
    assert!(fixture.ceiling("policy0") > FLOOR);
}

/// Other policies still receive and release caps when one writer fails.
#[test]
fn retries_failed_policy_release_after_service_exit() {
    let fixture = Fixture::new();
    // Make the second ceiling absent to exercise a failing sysfs write.
    let second = fixture.policy("policy1");
    let second_ceiling = second.join("scaling_max_freq");
    fs::remove_file(&second_ceiling).expect("remove one test ceiling");
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let partial = watcher.step();
    assert!(partial.error.is_some());
    assert!(fixture.ceiling("policy0") < MAXIMUM);
    // Call the same release logic as ExecStopPost without using the watcher's in-memory state.
    let cpufreq = fixture.runtime().join("cpufreq");
    assert!(release_all(&cpufreq, fixture.runtime()).is_err());
    assert_eq!(fixture.ceiling("policy0"), MAXIMUM);
    // Restore access and verify the journal retries only the still-pending policy.
    fs::write(second_ceiling, FLOOR.to_string()).expect("make the failed ceiling writable again");
    release_all(&cpufreq, fixture.runtime()).expect("retry remaining release");
    assert_eq!(fixture.ceiling("policy1"), MAXIMUM);
}

/// A cut starts under the frequency the cores run at,
/// as the measurement asked,
/// through the policy's reported frequency when no average is reported.
#[test]
fn cuts_below_the_running_frequency() {
    let fixture = Fixture::new();
    // The cores run half a gigahertz under the released ceiling, as the research record measured.
    let running = MAXIMUM - 500_000;
    fixture.running("policy0", running);
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let outcome = watcher.step();
    assert!(outcome.error.is_none(), "{:?}", outcome.lines);
    // The request lands under the measured frequency, so it constrains at once.
    assert_eq!(fixture.ceiling("policy0"), running - per_degree() * 3);
}

/// The ceiling keeps advancing while one policy refuses its write.
#[test]
fn advances_the_ceiling_while_one_policy_fails() {
    let fixture = Fixture::new();
    // Make the second ceiling absent to keep its write failing on both passes.
    let second = fixture.policy("policy1");
    fs::remove_file(second.join("scaling_max_freq")).expect("remove one test ceiling");
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let first = watcher.step();
    assert!(first.error.is_some());
    assert!(
        first
            .lines
            .iter()
            .any(|line| return line.contains("holds the CPUFreq ceilings")),
        "{:?}",
        first.lines
    );
    // The policy that failed must not send the next pass back to the released ceiling.
    let second_pass = watcher.step();
    assert!(second_pass.error.is_some());
    assert_eq!(fixture.ceiling("policy0"), MAXIMUM - per_degree() * 6);
}

/// A reading at a policy's own floor never starts a cut,
/// even while it is the highest one visible.
#[test]
fn ignores_a_reading_at_a_policy_own_floor() {
    let fixture = Fixture::new();
    // The second policy's floor sits over the first policy's floor.
    let raised = FLOOR + 500_000;
    fixture.policy_with_floor("policy1", raised);
    // Both policies rest at their own floors, which is where idle cores sit.
    fixture.running("policy0", FLOOR);
    fixture.running("policy1", raised);
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let outcome = watcher.step();
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    // The released ceiling stays the base instead of the raised floor.
    assert_eq!(fixture.ceiling("policy1"), MAXIMUM - per_degree() * 3);
}

/// A cut starts from the hardware's average frequency when a policy reports one.
#[test]
fn starts_a_cut_from_the_hardware_average() {
    let fixture = Fixture::new();
    // The average sits under the frequency the policy requests.
    let average = MAXIMUM - 400_000;
    fixture.average("policy0", average);
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let outcome = watcher.step();
    assert!(outcome.error.is_none(), "{:?}", outcome.lines);
    // The average, not the requested frequency, is where the cut starts.
    assert_eq!(fixture.ceiling("policy0"), average - per_degree() * 3);
}

/// A reading that stays over the target at the floor is reported and keeps the floor,
/// while a reading under the target is not.
#[test]
fn reports_readings_over_the_target_at_the_floor() {
    let fixture = Fixture::new();
    let mut watcher = fixture.watcher_with(HEADROOM, steep_law());
    fixture.request("80");
    // One degree over the target is all the steep law needs to cross the whole range.
    fixture.sample(TARGET + MILLIDEGREES);
    let outcome = watcher.step();
    let message = outcome
        .error
        .expect("report the target at the floors")
        .to_string();
    assert!(message.contains("at the CPUFreq floors"), "{message}");
    assert_eq!(fixture.ceiling("policy0"), FLOOR);

    // The aim sits under the target, and holding it is not a violation of the number.
    let under = Fixture::new();
    let mut aimed = under.watcher_with(HEADROOM, steep_law());
    under.request("80");
    under.sample(TARGET);
    let held = aimed.step();
    assert!(held.error.is_none(), "{:?}", held.error);
    assert_eq!(under.ceiling("policy0"), FLOOR);
}

/// A cold reading asks for more than the hardware has,
/// so the policies are released.
#[test]
fn releases_when_the_law_reaches_the_hardware_maximum() {
    let fixture = Fixture::new();
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let first = watcher.step();
    assert!(first.error.is_none(), "{:?}", first.lines);
    assert!(fixture.ceiling("policy0") < MAXIMUM);
    // A reading far under the aim restores the whole range in one pass.
    fixture.sample(AIM - 20 * MILLIDEGREES);
    let outcome = watcher.step();
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert_eq!(fixture.ceiling("policy0"), MAXIMUM);
}

/// Each target change is logged,
/// and an unchanged target is not.
#[test]
fn logs_the_target_change() {
    let fixture = Fixture::new();
    let mut watcher = fixture.watcher();
    // The first pass names the target it finds instead of claiming a change.
    fixture.request("80");
    let started = watcher.step();
    assert!(
        started
            .lines
            .iter()
            .any(|line| return line.contains("target is 80 °C")),
        "{:?}",
        started.lines
    );
    fixture.request("82");
    let raised = watcher.step();
    assert!(
        raised
            .lines
            .iter()
            .any(|line| return line.contains("changed from 80 °C to 82 °C")),
        "{:?}",
        raised.lines
    );
    let unchanged = watcher.step();
    assert!(unchanged.lines.is_empty(), "{:?}", unchanged.lines);
    fixture.request("off");
    let released = watcher.step();
    assert!(
        released
            .lines
            .iter()
            .any(|line| return line.contains("changed from 82 °C to off")),
        "{:?}",
        released.lines
    );
}

/// Each change between holding and releasing the policies is logged once.
#[test]
fn logs_each_change_between_regulating_and_released() {
    let fixture = Fixture::new();
    let mut watcher = fixture.watcher();
    fixture.request("80");
    let held = watcher.step();
    assert!(
        held.lines
            .iter()
            .any(|line| return line.contains("holds the CPUFreq ceilings")),
        "{:?}",
        held.lines
    );
    fixture.request("off");
    let released = watcher.step();
    assert!(
        released
            .lines
            .iter()
            .any(|line| return line.contains("released the CPUFreq ceilings")),
        "{:?}",
        released.lines
    );
    fixture.request("80");
    let again = watcher.step();
    assert!(
        again
            .lines
            .iter()
            .any(|line| return line.contains("holds the CPUFreq ceilings")),
        "{:?}",
        again.lines
    );
}

/// The service ships the owner's period and a headroom that can be zero.
#[test]
fn ships_the_measured_defaults() {
    let cli = Cli::try_parse_from(["setMaxCpuTemp", "watch", "--sensors", "chip:Sensor"])
        .expect("parse the service's watch command");
    let Some(Service::Watch {
        poll_ms,
        margin,
        error_gain,
        rate_gain,
        ..
    }) = cli.service
    else {
        panic!("the watch command selects the watch entry point");
    };
    assert_eq!(poll_ms, DEFAULT_PERIOD_MS);
    assert_eq!(margin, DEFAULT_HEADROOM_DEGREES);
    assert_eq!(error_gain, DEFAULT_ERROR_GAIN);
    assert_eq!(rate_gain, DEFAULT_RATE_GAIN);
    // The owner named a period between one hundred and two hundred fifty milliseconds.
    assert!((100..=250).contains(&poll_ms));
    // Headroom can be zero, which aims at the number itself.
    assert!(
        Cli::try_parse_from([
            "setMaxCpuTemp",
            "watch",
            "--sensors",
            "chip:Sensor",
            "--margin",
            "0",
        ])
        .is_ok()
    );
}

/// Clap rejects malformed targets and accepts the arguments used by the service unit.
#[test]
fn validates_command_line_and_service_configuration() {
    for invalid in ["0", "-1", "80.5", "65536", "disable"] {
        assert!(Cli::try_parse_from(["setMaxCpuTemp", invalid]).is_err());
    }
    assert!(Cli::try_parse_from(["setMaxCpuTemp"]).is_err());
    assert!(Cli::try_parse_from(["setMaxCpuTemp", "watch", "--sensors", "missing-label"]).is_err());
    assert!(
        Cli::try_parse_from([
            "setMaxCpuTemp",
            "watch",
            "--sensors",
            "chip:Sensor",
            "--poll-ms",
            "0"
        ])
        .is_err()
    );
    for invalid in ["--margin", "--error-gain", "--rate-gain"] {
        assert!(
            Cli::try_parse_from([
                "setMaxCpuTemp",
                "watch",
                "--sensors",
                "chip:Sensor",
                invalid,
                "-1",
            ])
            .is_err(),
            "{invalid} must reject a negative value"
        );
    }
    assert!(
        Cli::try_parse_from([
            "setMaxCpuTemp",
            "watch",
            "--sensors",
            "chip:Package id 0,chip:temp2_input",
            "--error-gain",
            "40000",
            "--rate-gain",
            "10000",
        ])
        .is_ok()
    );
    assert!(Cli::try_parse_from(["setMaxCpuTemp", "release"]).is_ok());
    let fixture = Fixture::new();
    // The global runtime directory can precede the service action.
    let runtime = fixture.runtime().to_str().expect("UTF-8 test runtime");
    let release = Cli::try_parse_from(["setMaxCpuTemp", "--runtime-dir", runtime, "release"])
        .expect("parse release with explicit runtime directory");
    run(release).expect("release from the fixture's empty journal");
    assert_eq!(
        read_target(fixture.runtime()).expect("default target"),
        Target::Off
    );
}
