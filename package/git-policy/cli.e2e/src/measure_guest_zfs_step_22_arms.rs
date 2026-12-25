//! What:
//!  The guest-side steps the step 22 measurement driver runs in one guest:
//!  the crate build,
//!  the two pools,
//!  the measurement arm and the holder scan.
//! Why:
//!  Each arm starts one detached guest script under its captured bound and
//!  reads its own log back through the backend's chosen readers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/e2e/step-22-arms/{crate-build,measurement-arm,holder-scan-arm}.ts
//! await buildInGuest({ chosen, home });
//! await layThePools({ chosen, home });
//! const pulled = await measureStep22({ chosen, home });
//! await measureTheHolderScan({ chosen, home });
//! ```

/// What:
///  `GuestFacts` carries the guest name and log folder the shared snapshot push takes.
/// Why:
///  The snapshot push helper names its guest and logs with that shared record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;

/// What:
///  The shared bounds used by the build script and the script helpers.
/// Why:
///  The swap size and command timeouts are captured values owned by the shared guest bounds module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;

/// What:
///  The shared backend record and script helper projections.
/// Why:
///  The session reads the backend's hostname and the shared snapshot push names its backend words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;

/// What:
///  The shared runner seam and host snapshot push.
/// Why:
///  The session runs every guest command through one injectable runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
/// What:
///  `ProgramRunner` is the injectable runner that starts one program with an argument array and answers how it ended.
///  Its sibling in the same module is the production implementation over the shared program supervisor.
/// Why:
///  `Step22GuestSession` below is generic over it,
///  so a test runs the whole arm set without starting `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-program-runner';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// What:
///  The arm log helpers that require every marker and reject a SKIP line.
/// Why:
///  A green exit status alone must not report an arm that did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, requireMarkers } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};

/// What:
///  The chosen guest record and refusal type shared by every guest step.
/// Why:
///  The arms name one guest and report one refusal shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  every arm function in this module answers this failure type,
///  and the marker and SKIP checks refuse through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  The shared preparation state that remembers the guests whose folder was already made.
/// Why:
///  A backend without a mounted share makes its folder once per guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// What:
///  The measured constants and markers for the step 22 arms.
/// Why:
///  The scripts and marker checks use the exact captured values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armLog, expectedMarkers } from './measurement-fixture.ts';
/// ```
use crate::measure_guest_zfs_step_22_constants::{
    ARM_LOG,
    ARM_STEP_LOG,
    ARM_TIMEOUT_MILLISECONDS,
    BUILD_LOG,
    CHECKOUT,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    EXPECTED_MARKERS,
    FINISH_MARGIN_MILLISECONDS,
    FIXTURE_ROOT,
    GUEST_VARIABLE,
    HOLDER_SCAN_LOG,
    HOLDER_SCAN_MEASUREMENT,
    HOLDER_SCAN_STEP_LOG,
    LONG_FINISH_MARGIN_MILLISECONDS,
    OPEN_ZFS_PATH,
    OPEN_ZFS_PATH_WITH_CARGO,
    OPEN_ZFS_SBIN,
    POOL,
    POOL_LOG,
    POOL_TIMEOUT_MILLISECONDS,
    SCAN_CHECKOUT,
    SCAN_POOL,
    SCAN_POOL_VARIABLE,
};

/// What:
///  The detached step runner that starts and reads each guest script.
/// Why:
///  Every arm is one detached script with its own log and bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep, readersOfOneRun } from './detached-step.ts';
/// ```
use crate::measure_guest_zfs_step_22_detached_step::{
    detached_step,
    readers_of_one_run,
};

/// What:
///  The hostname rule including the virtual provider's record.
/// Why:
///  The arm scripts export the guest hostname the backend made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(chosen.name);
/// ```
use crate::measure_guest_zfs_step_22_environment::backend_hostname_of;
/// Import the shell words that set a guest build's jobs and codegen units.
/// What:
///     `guest_build_words()` computes the job count and codegen units from the guest's own processors and memory;
///     its sibling fixed `CARGO_BUILD_JOBS=1` kept a large guest on one processor.
/// Why:
///     the crate build script prefixes those words to its compiler command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBuildWords } from './guest-build-shell-words.ts';
/// ```
use crate::guest_build_shell_words::guest_build_words;

/// What:
///  `PathBuf` owns the provider record folder and snapshot source root.
/// Why:
///  The session holds both paths for the lifetime of a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { resolve } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///  The script that unpacks the pushed snapshot and builds the native test target inside the guest.
///  The returned `String` owns the joined script text.
/// Why:
///  The detached build step writes this exact shell script to its step file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', 'test -f /mnt/shared/subject.tar.gz', ...].join('\n');
/// ```
pub fn crate_build_script() -> String {
    // Collect the script's lines in their captured order.
    // Why: The step file embeds the whole script as one quoted shell word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from("test -f /mnt/shared/subject.tar.gz"),
        String::from("cp /mnt/shared/subject.tar.gz /root/subject.tar.gz"),
        format!("mkdir --parents {CRATE_DIRECTORY}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIRECTORY}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        String::from("df --human-readable / /mnt/shared"),
        String::from("free"),
        format!(
            "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
        ),
        String::from("free"),
        format!(
            "{} cargo build --release --test native_binary --locked > /root/step22-build.log 2>&1",
            guest_build_words()
        ),
        String::from("tail --lines=3 /root/step22-build.log"),
    ];
    return lines.join("\n");
}

/// What:
///  The script that creates the two file-backed pools step 22 measures in.
///  The returned `String` owns the joined script text.
/// Why:
///  The pool step writes this exact shell script to its step file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', `export PATH=${openZfsPath}`, ...].join('\n');
/// ```
pub fn pool_script() -> String {
    // Collect the pool script's lines in their captured order.
    // Why: Both pools are created only when the guest does not hold them yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("mkdir --parents {FIXTURE_ROOT}"),
        format!("mkdir --parents {CHECKOUT}"),
        format!(
            "if ! zpool list -H -o name {POOL} > /dev/null 2>&1; then truncate --size 2G {FIXTURE_ROOT}/pool.img; zpool create -f -O mountpoint=none {POOL} {FIXTURE_ROOT}/pool.img; fi"
        ),
        format!(
            "if ! zpool list -H -o name {SCAN_POOL} > /dev/null 2>&1; then truncate --size 512M {FIXTURE_ROOT}/scan-pool.img; zpool create -f -O mountpoint=none {SCAN_POOL} {FIXTURE_ROOT}/scan-pool.img; fi"
        ),
        format!("zpool list -H -o name,size {POOL}"),
        format!("zpool list -H -o name,size {SCAN_POOL}"),
    ];
    return lines.join("\n");
}

/// What:
///  The script that runs the step 22 measurement test target in the guest.
///  `hostname` is borrowed and the returned `String` owns the joined script.
/// Why:
///  The measurement step writes this exact shell script to its step file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', `export PATH=${openZfsPathWithCargo}`, `export ${guestVariable}=${backend.hostnameOf(chosen.name)}`, ...].join('\n');
/// ```
pub fn measurement_script(hostname: &str) -> String {
    // Collect the measurement script's lines in their captured order.
    // Why: The script exports every path the arm test reads and runs nextest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH_WITH_CARGO}"),
        format!("export {GUEST_VARIABLE}={hostname}"),
        format!("export CLI_GIT_ZFS_STEP22_POOL={POOL}"),
        format!("export CLI_GIT_ZFS_STEP22_SBIN={OPEN_ZFS_SBIN}"),
        format!("export CLI_GIT_ZFS_STEP22_ROOT={CHECKOUT}"),
        format!("export CLI_GIT_ZFS_STEP22_WORKLOAD={CRATE_DIRECTORY}/package/git-policy/cli/src"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        format!(
            "if cargo nextest run --release --locked --test native_binary --no-capture --status-level all --filterset \"test(the_step_22_guest_measurements)\" > /root/{ARM_LOG} 2>&1; then status=0; else status=$?; fi"
        ),
        format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG} || true"),
        format!("tail --lines=120 /root/{ARM_LOG}"),
        String::from("test \"$status\" = 0"),
    ];
    return lines.join("\n");
}

/// What:
///  The script that runs the holder-scan test target in the guest.
///  `hostname` is borrowed and the returned `String` owns the joined script.
/// Why:
///  The holder-scan step writes this exact shell script to its step file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', `export PATH=${openZfsPath}`, 'mkdir --parents /root/holder-scan-checkout', ...].join('\n');
/// ```
pub fn holder_scan_script(hostname: &str) -> String {
    // Collect the holder-scan script's lines in their captured order.
    // Why: The scan runs against its own checkout and pool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("mkdir --parents {SCAN_CHECKOUT}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!("export CLI_GIT_ZFS_SCAN_GUEST={hostname}"),
        format!("export {SCAN_POOL_VARIABLE}={SCAN_POOL}"),
        format!("export CLI_GIT_ZFS_SCAN_SBIN={OPEN_ZFS_SBIN}"),
        format!("export CLI_GIT_ZFS_SCAN_CHECKOUT={SCAN_CHECKOUT}"),
        format!(
            "if cargo nextest run --release --locked --test native_binary --no-capture --status-level all --filterset \"test(zfs_holder_scan_guest)\" > /root/{HOLDER_SCAN_LOG} 2>&1; then status=0; else status=$?; fi"
        ),
        format!("cp /root/{HOLDER_SCAN_LOG} /mnt/shared/{HOLDER_SCAN_LOG} || true"),
        format!("tail --lines=40 /root/{HOLDER_SCAN_LOG}"),
        String::from("test \"$status\" = 0"),
    ];
    return lines.join("\n");
}

/// What:
///  One resolved guest run's backend,
///  home,
///  record folder,
///  snapshot source root and prepared-guest state.
///  All path fields own `PathBuf` or `String` because the session outlives the call that built it.
/// Why:
///  The four measurement arms share those facts across their detached steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The driver holds backend, home and the checkout root.
/// ```
pub struct Step22GuestSession {
    /// The backend this run drives for hostnames and outer commands.
    pub backend: GuestBackend,
    /// The home the host's side of a mounted guest share is read under.
    pub guest_home: String,
    /// The folder holding the virtual provider's records.
    pub provider_records_directory: PathBuf,
    /// The package root whose crates the snapshot push copies.
    pub package_root: PathBuf,
    /// The guests whose shared folder preparation already started.
    pub prepared: PreparedGuests,
}

/// What:
///  This `impl` block gives `Step22GuestSession` its constructor,
///  which stores the backend,
///  the guest home,
///  the provider records folder and the package root,
///  and starts an empty prepared-folder record,
///  plus its guest-hostname lookup.
/// Why:
///  the driver resolves the backend and home once before any step runs,
///  and each arm then reuses that one session instead of resolving them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Step22GuestSession(backend, guestHome, providerRecordsDirectory, packageRoot)
/// ```
impl Step22GuestSession {
    /// What:
    ///  Build one session from its resolved facts.
    ///  All arguments are owned records so the session keeps them for every arm.
    /// Why:
    ///  The driver resolves the backend and home once before any step runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const session = { backend, home, prepared: new Set() };
    /// ```
    pub fn new(
        backend: GuestBackend,
        guest_home: String,
        provider_records_directory: PathBuf,
        package_root: PathBuf,
    ) -> Self {
        return Self {
            backend,
            guest_home,
            provider_records_directory,
            package_root,
            prepared: PreparedGuests::new(),
        };
    }

    /// What:
    ///  The hostname this run's guest answers on.
    ///  `name` is borrowed and the answer owns its hostname word.
    /// Why:
    ///  The measurement and holder-scan scripts export the guest hostname.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// backend.hostnameOf(chosen.name);
    /// ```
    pub fn hostname_of(
        &self,
        name: &str,
    ) -> String {
        return backend_hostname_of(
            &self.backend,
            name,
            self.provider_records_directory.as_path(),
        );
    }

    /// What:
    ///  Start one detached guest script,
    ///  wait for its status line and pull its log.
    ///  `runner` is mutable shared state and the borrowed text arguments name the script and its log;
    ///  timeouts are milliseconds.
    /// Why:
    ///  Every arm is one detached script with its own log,
    ///  bound and finish bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await detachedStep({ chosen, home, script, log, timeoutMilliseconds, finishTimeoutMilliseconds });
    /// ```
    pub fn detached_step<Runner: ProgramRunner>(
        &mut self,
        runner: &mut Runner,
        chosen: &GuestChosen,
        script: &str,
        log: &str,
        timeout_milliseconds: i64,
        finish_timeout_milliseconds: i64,
    ) -> Result<String, GuestScriptRefusal> {
        return detached_step(
            runner,
            &mut self.prepared,
            &self.backend,
            self.provider_records_directory.as_path(),
            self.guest_home.as_str(),
            chosen,
            script,
            log,
            timeout_milliseconds,
            finish_timeout_milliseconds,
        );
    }

    /// What:
    ///  Push the wrapper snapshot into the guest and build the native test target there.
    ///  `runner` is mutable shared state and `chosen` names the guest and logs.
    /// Why:
    ///  Every later arm expects the built test target to exist in the guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await buildInGuest({ chosen, home });
    /// ```
    pub fn build_in_guest<Runner: ProgramRunner>(
        &mut self,
        runner: &mut Runner,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Name the guest and log folder for the shared snapshot push.
        // Why: That helper takes the smaller guest facts record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { name: chosen.name, logDir: chosen.logDir };
        // ```
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        // Copy the wrapper snapshot into the log folder,
        // pack it and push it into the guest.
        // Why: The guest build unpacks the archive from the shared folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await pushWorktreeSnapshot({ chosen });
        // ```
        push_worktree_snapshot(runner, &self.backend, &facts, self.package_root.as_path())?;
        // Run the detached guest build under its captured bounds.
        // Why: The build runs for minutes and reports through its own log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await detachedStep({ chosen, home, script, log: 'guest-crate-build.log', timeoutMilliseconds: crateBuildTimeoutMilliseconds, finishTimeoutMilliseconds: crateBuildTimeoutMilliseconds + longFinishMarginMilliseconds });
        // ```
        let _build_log: String = self.detached_step(
            runner,
            chosen,
            crate_build_script().as_str(),
            BUILD_LOG,
            CRATE_BUILD_TIMEOUT_MILLISECONDS,
            CRATE_BUILD_TIMEOUT_MILLISECONDS + LONG_FINISH_MARGIN_MILLISECONDS,
        )?;
        return Ok(());
    }

    /// What:
    ///  Lay the two file-backed pools inside the guest.
    ///  `runner` is mutable shared state and `chosen` names the guest and logs.
    /// Why:
    ///  The measurement and holder-scan arms measure datasets in those pools.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await layThePools({ chosen, home });
    /// ```
    pub fn lay_the_pools<Runner: ProgramRunner>(
        &mut self,
        runner: &mut Runner,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Run the detached pool script under its captured bounds.
        // Why: Each pool is created only when the guest does not already hold it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await detachedStep({ chosen, home, script, log: 'guest-pool.log', timeoutMilliseconds: poolTimeoutMilliseconds, finishTimeoutMilliseconds: poolTimeoutMilliseconds + finishMarginMilliseconds });
        // ```
        let _pool_log: String = self.detached_step(
            runner,
            chosen,
            pool_script().as_str(),
            POOL_LOG,
            POOL_TIMEOUT_MILLISECONDS,
            POOL_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
        )?;
        return Ok(());
    }

    /// What:
    ///  Run step 22's measurement arm in the guest,
    ///  pull its log and require every marker with no SKIP line.
    ///  `runner` is mutable shared state and `chosen` names the guest and logs;
    ///  the answer owns the pulled log.
    /// Why:
    ///  A green exit status alone must not report an arm that did not run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await measureStep22({ chosen, home });
    /// ```
    pub fn measure_step22<Runner: ProgramRunner>(
        &mut self,
        runner: &mut Runner,
        chosen: &GuestChosen,
    ) -> Result<String, GuestScriptRefusal> {
        // Compute the guest hostname the arm script exports.
        // Why: The test target refuses a hostname that does not match this guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hostname = backend.hostnameOf(chosen.name);
        // ```
        let hostname: String = self.hostname_of(chosen.name.as_str());
        // Run the detached measurement script under its captured bounds.
        // Why: The measurement arm writes its own arm log and status line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await detachedStep({ chosen, home, script, log: 'guest-arm.log', timeoutMilliseconds: armTimeoutMilliseconds, finishTimeoutMilliseconds: armTimeoutMilliseconds + longFinishMarginMilliseconds });
        // ```
        let _arm_step_log: String = self.detached_step(
            runner,
            chosen,
            measurement_script(hostname.as_str()).as_str(),
            ARM_STEP_LOG,
            ARM_TIMEOUT_MILLISECONDS,
            ARM_TIMEOUT_MILLISECONDS + LONG_FINISH_MARGIN_MILLISECONDS,
        )?;
        // Choose this backend's log readers for the arm's own log.
        // Why: The arm log is copied into the guest's shared folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const readers = readersOfOneRun({ home, backend });
        // ```
        let readers = readers_of_one_run(self.guest_home.as_str(), &self.backend);
        // Pull the arm log into the run's log folder.
        // Why: The run keeps it as evidence and reads its markers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pulled = await readers.pull({ chosen, file: armLog, log: `host-pull-${armLog}` });
        // ```
        let pull_log: String = format!("host-pull-{ARM_LOG}");
        let pulled: String = readers.pull(runner, chosen, ARM_LOG, pull_log.as_str())?;
        // Copy the expected markers into the owned list the helper takes.
        // Why: The shared marker helper compares strings and preserves order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const markers = [...expectedMarkers];
        // ```
        let markers: Vec<String> = EXPECTED_MARKERS
            .iter()
            .map(|marker| return (*marker).to_owned())
            .collect();
        // Require every marker in the pulled log.
        // Why: A missing marker means the guest ran the arm without performing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // requireMarkers({ text: pulled, markers, subject: 'the pulled arm log', because: 'the guest ran the arm without performing it' });
        // ```
        require_markers(
            pulled.as_str(),
            markers.as_slice(),
            "the pulled arm log",
            "the guest ran the arm without performing it",
        )?;
        // Refuse a log that holds a SKIP line.
        // Why: A test binary that skipped exits zero without measuring anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (holdsLineStartingWith({ text: pulled, word: 'SKIP' })) throw new Error('the pulled arm log holds a SKIP line, so the arm did not run');
        // ```
        if holds_line_starting_with(pulled.as_str(), "SKIP") {
            return Err(GuestScriptRefusal::plain(String::from(
                "the pulled arm log holds a SKIP line, so the arm did not run",
            )));
        }
        return Ok(pulled);
    }

    /// What:
    ///  Run the holder-scan arm in the guest,
    ///  pull its log and require the timing line.
    ///  `runner` is mutable shared state and `chosen` names the guest and logs;
    ///  the answer owns the pulled log.
    /// Why:
    ///  The unmount deadline's measurement is the scan's own timing line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await measureTheHolderScan({ chosen, home });
    /// ```
    pub fn measure_holder_scan<Runner: ProgramRunner>(
        &mut self,
        runner: &mut Runner,
        chosen: &GuestChosen,
    ) -> Result<String, GuestScriptRefusal> {
        // Compute the guest hostname the holder-scan script exports.
        // Why: The holder-scan test refuses a hostname that does not match this guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hostname = backend.hostnameOf(chosen.name);
        // ```
        let hostname: String = self.hostname_of(chosen.name.as_str());
        // Run the detached holder-scan script under its captured bounds.
        // Why: The holder-scan arm writes its own arm log and status line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await detachedStep({ chosen, home, script, log: 'guest-holder-scan.log', timeoutMilliseconds: armTimeoutMilliseconds, finishTimeoutMilliseconds: armTimeoutMilliseconds + finishMarginMilliseconds });
        // ```
        let _scan_step_log: String = self.detached_step(
            runner,
            chosen,
            holder_scan_script(hostname.as_str()).as_str(),
            HOLDER_SCAN_STEP_LOG,
            ARM_TIMEOUT_MILLISECONDS,
            ARM_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
        )?;
        // Choose this backend's log readers for the holder-scan arm log.
        // Why: The arm log is copied into the guest's shared folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const readers = readersOfOneRun({ home, backend });
        // ```
        let readers = readers_of_one_run(self.guest_home.as_str(), &self.backend);
        // Pull the holder-scan arm log into the run's log folder.
        // Why: The run keeps it as evidence and reads its timing line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pulled = await readers.pull({ chosen, file: holderScanLog, log: `host-pull-${holderScanLog}` });
        // ```
        let pull_log: String = format!("host-pull-{HOLDER_SCAN_LOG}");
        let pulled: String = readers.pull(runner, chosen, HOLDER_SCAN_LOG, pull_log.as_str())?;
        // Refuse a log that lacks the measurement timing line.
        // Why: A run that only returned never timed the scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!pulled.includes(holderScanMeasurement)) throw new Error('the pulled holder-scan log lacks its timing line; the arm ran without timing the scan');
        // ```
        if !pulled.contains(HOLDER_SCAN_MEASUREMENT) {
            return Err(GuestScriptRefusal::plain(String::from(
                "the pulled holder-scan log lacks its timing line; the arm ran without timing the scan",
            )));
        }
        return Ok(pulled);
    }

    /// What:
    ///  Run the build,
    ///  the pools,
    ///  the measurement arm and the holder scan,
    ///  in that order.
    ///  `runner` is mutable shared state and `chosen` names the guest and logs.
    /// Why:
    ///  This is the driver's `run` step with its captured command ordering.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await buildInGuest({ chosen, home });
    /// await layThePools({ chosen, home });
    /// await measureStep22({ chosen, home });
    /// await measureTheHolderScan({ chosen, home });
    /// ```
    pub fn run_arms<Runner: ProgramRunner>(
        &mut self,
        runner: &mut Runner,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Build the test target first.
        // Why: The measurement and holder-scan arms run that built target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await buildInGuest({ chosen, home });
        // ```
        self.build_in_guest(runner, chosen)?;
        // Lay the two pools second.
        // Why: Both arms need their file-backed pools before running.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await layThePools({ chosen, home });
        // ```
        self.lay_the_pools(runner, chosen)?;
        // Run the measurement arm third.
        // Why: Its log is the driver's main evidence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await measureStep22({ chosen, home });
        // ```
        let _measurement: String = self.measure_step22(runner, chosen)?;
        // Run the holder scan last.
        // Why: The unmount deadline needs the scan's own timing line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await measureTheHolderScan({ chosen, home });
        // ```
        let _holder_scan: String = self.measure_holder_scan(runner, chosen)?;
        return Ok(());
    }
}
