//! Reconciles the live target with temperatures,
//! CPUFreq and release records.

/// What Imports the path and synchronization types used by one service process.
/// Why Sample the sensors and apply ceilings in order,
/// with a pause between passes.
/// TypeScript pseudocode
/// ```ts
/// type Applied = Map<string, number>;
/// ```
use std::{
    collections::{
        BTreeMap,
        BTreeSet,
    },
    io,
    path::PathBuf,
    thread,
    time::{
        Duration,
        Instant,
    },
};

/// Per-processor busy detection from `/proc/stat`.
use crate::cpu_activity::{
    CpuTimes,
    busy_cpus,
    read_cpu_times,
};
/// The pure feedback calculation and its tuning values.
use crate::feedback::{
    Law,
    Pass,
};
/// Linux policy scan,
/// updates and release.
use crate::policy::{
    limit_all,
    release_all,
    survey,
};
/// Sensor resolution and sample aggregation.
use crate::sensor::{
    Sensor,
    find_inputs,
    read_highest,
};
/// Runtime target and Celsius-unit conversion.
use crate::target::{
    MILLIDEGREES,
    Target,
    read_target,
};

/// Directories used by the service,
/// which can also refer to a disposable test fixture.
pub struct Paths {
    /// Root-only directory for target and release records.
    pub runtime: PathBuf,
    /// Linux hwmon device directory.
    pub hwmon: PathBuf,
    /// Linux CPUFreq policy directory.
    pub cpufreq: PathBuf,
    /// Linux file with per-processor time counters.
    pub proc_stat: PathBuf,
}

/// What What one pass reports,
/// keeping the lines it produced when the pass then failed.
/// Why A target change must reach the journal even on a pass whose sensor or policy write failed,
/// so the lines travel beside the error and not inside it.
/// TypeScript pseudocode
/// ```ts
/// type Outcome = { lines: string[]; error?: Error };
/// ```
pub struct Outcome {
    /// Lines this pass adds to the journal,
    /// in the order they happened.
    pub lines: Vec<String>,
    /// The failure that ended the pass before it finished,
    /// if any.
    pub error: Option<io::Error>,
}

/// What A watcher owns the values it carries between one temperature sample and the next.
/// Why A stale sensor or a failed policy write can be retried without restarting the process.
/// TypeScript pseudocode
/// ```ts
/// type Watcher = { paths: Paths; headroom: number; law: Law; ceiling?: number;
///   previousSample?: number; selectors: Sensor[]; inputs: string[];
///   requested: Map<string, number>; target?: Target; regulating: boolean };
/// ```
pub struct Watcher {
    /// Configured Linux and runtime directories.
    paths: Paths,
    /// Headroom under the target in millidegrees Celsius.
    headroom: i32,
    /// Tuning values and period of the passive cooling law.
    law: Law,
    /// Ceiling the previous pass left in kilohertz,
    /// or none while every policy is released.
    ceiling: Option<u64>,
    /// Reading of the previous pass in millidegrees,
    /// or none after a gap or `off`.
    previous_sample: Option<i32>,
    /// Per-processor counters read on the previous pass,
    /// or none before the first pass and after `off`.
    previous_cpu_times: Option<CpuTimes>,
    /// Running frequency the previous pass read in kilohertz,
    /// or none when no processor was busy then and after `off`.
    previous_running: Option<u64>,
    /// User-selected driver and channel pairs.
    selectors: Vec<Sensor>,
    /// Cached real sysfs paths,
    /// cleared when a sensor fails.
    inputs: Vec<PathBuf>,
    /// Last successful request per policy.
    requested: BTreeMap<PathBuf, u64>,
    /// Target the previous pass observed,
    /// or none before the first pass.
    target: Option<Target>,
    /// Whether the previous pass held the policies under a ceiling.
    regulating: bool,
}

/// Owns the configured paths,
/// the selected sensors and the last request per policy.
/// TypeScript pseudocode
/// ```ts
/// // The class whose methods below build and step the controller.
/// ```
impl Watcher {
    /// Set up one controller.
    /// Nothing is applied until the first target asks for it.
    pub fn new(
        paths: Paths,
        selectors: Vec<Sensor>,
        headroom_degrees: u16,
        law: Law,
    ) -> Self {
        // What
        // `Self` names the struct of this method, `Vec::new` starts a list and
        // `BTreeMap::new` starts a map. `i32::from` widens an unsigned short losslessly.
        // Why
        // Build the state without reading sensors until the target becomes active.
        // TypeScript pseudocode
        // return { paths, selectors, inputs: [], requested: new Map(), headroom,
        //   law, ceiling: undefined, previousSample: undefined,
        //   target: undefined, regulating: false };
        return Self {
            paths,
            headroom: i32::from(headroom_degrees) * MILLIDEGREES,
            law,
            ceiling: None,
            previous_sample: None,
            previous_cpu_times: None,
            previous_running: None,
            selectors,
            inputs: Vec::new(),
            requested: BTreeMap::new(),
            target: None,
            regulating: false,
        };
    }

    /// Resolve the inputs when needed,
    /// and discard the cache after a read error.
    fn temperature(&mut self) -> io::Result<i32> {
        if self.inputs.is_empty() {
            // What
            // The borrowed paths and selectors stay available for the following sample.
            // `?` passes an error back to the control pass.
            // Why
            // Hwmon device indexes can change while the service is running.
            // TypeScript pseudocode
            // this.inputs = findInputs(this.paths.hwmon, this.selectors);
            self.inputs = find_inputs(&self.paths.hwmon, &self.selectors)?;
        }
        // Borrow the discovered sensor paths for a single sample.
        let sample = read_highest(&self.inputs);
        if sample.is_err() {
            // Rediscover the hwmon paths next time the controller samples.
            self.inputs.clear();
        }
        return sample;
    }

    /// Release the journaled caps and forget the pass state.
    fn release(&mut self) -> io::Result<()> {
        self.requested.clear();
        // Read the same durable journal that the systemd stop action uses.
        return release_all(&self.paths.cpufreq, &self.paths.runtime);
    }

    /// Record a change between holding and releasing the policies,
    /// so the journal shows what the service is doing.
    fn record_mode(
        &mut self,
        regulating: bool,
        lines: &mut Vec<String>,
    ) {
        if regulating == self.regulating {
            // An unchanged mode would repeat on every pass.
            return;
        }
        lines.push(match regulating {
            true => "CPU temperature control holds the CPUFreq ceilings".to_owned(),
            false => "CPU temperature control released the CPUFreq ceilings".to_owned(),
        });
        self.regulating = regulating;
    }

    /// Run one pass with the configured period and keep every line it reported,
    /// even when the pass then failed.
    #[cfg(test)]
    pub fn step(&mut self) -> Outcome {
        return self.step_with_elapsed(None);
    }

    /// Run one pass with measured elapsed time and keep every line it reported,
    /// even when the pass then failed.
    pub fn step_with_elapsed(
        &mut self,
        elapsed_ms: Option<u64>,
    ) -> Outcome {
        let mut lines = Vec::new();
        // Keep the reported transitions of a failing pass.
        let error = self.pass(&mut lines, elapsed_ms).err();
        return Outcome {
            lines,
            error,
        };
    }

    /// Reconcile the live target with the sensors,
    /// the policies and the ceiling.
    fn pass(
        &mut self,
        lines: &mut Vec<String>,
        elapsed_ms: Option<u64>,
    ) -> io::Result<()> {
        // What
        // `match` opens the active target or selects the off branch. An I/O failure exits this pass.
        // Why
        // Read the target even if a sensor has failed, so off can always request release.
        // TypeScript pseudocode
        // const target = readTarget(this.paths.runtime);
        let target = read_target(&self.paths.runtime)?;
        // What
        // `match` reports the target the first time it is seen and every change after that.
        // Why
        // A service start is not a target change, so the journal must not claim one.
        match self.target {
            Some(previous) if previous == target => {}
            Some(previous) => {
                // A target change is the one thing the journal cannot show from ceilings alone.
                lines.push(format!(
                    "CPU temperature target changed from {} to {}",
                    describe_target(previous),
                    describe_target(target)
                ));
            }
            None => {
                lines.push(format!(
                    "CPU temperature target is {}",
                    describe_target(target)
                ));
            }
        }
        self.target = Some(target);
        let degrees = match target {
            Target::Celsius(value) => value,
            Target::Off => {
                // Off forgets the pass state and releases every journaled cap.
                self.ceiling = None;
                self.previous_sample = None;
                self.previous_cpu_times = None;
                self.previous_running = None;
                self.release()?;
                self.record_mode(false, lines);
                return Ok(());
            }
        };
        // Read the current processor counters and compare them with the previous pass.
        let current_cpu_times = read_cpu_times(&self.paths.proc_stat)?;
        let busy = match &self.previous_cpu_times {
            Some(previous) => busy_cpus(previous, &current_cpu_times),
            None => BTreeSet::new(),
        };
        self.previous_cpu_times = Some(current_cpu_times);
        // Read every policy once: its bounds, its busy-processor frequency and its errors.
        let policies = survey(&self.paths.cpufreq, &busy)?;
        // What
        // `match` on the pair gives a frequency only when both passes read one,
        // and then the higher of the two.
        // Why
        // A core that has just woken reports a low frequency for one pass. A cut
        // that started there held every core near 3 GHz while the reading stood
        // ten degrees under the aim.
        // TypeScript pseudocode
        // const running = before !== undefined && now !== undefined ? Math.max(before, now) : undefined;
        let running = match (self.previous_running, policies.running) {
            (Some(before), Some(now)) => Some(before.max(now)),
            _ => None,
        };
        self.previous_running = policies.running;
        // What
        // Branch on the sample result to control behavior on temperature read failure.
        // Why
        // With an active target and no usable temperature, request every available floor.
        // TypeScript pseudocode
        // try { sample = temperature(); } catch (error) { applyFloors(); throw error; }
        let sample = match self.temperature() {
            Ok(value) => value,
            Err(error) => {
                // A gap in the readings makes the rate term meaningless, while
                // the ceiling from before the gap stays where the law resumes.
                self.previous_sample = None;
                // Attempt every policy even if the selected sensor has disappeared.
                let applied = limit_all(
                    &policies,
                    &self.paths.runtime,
                    policies.range.floor,
                    &mut self.requested,
                );
                self.record_mode(true, lines);
                applied?;
                // Let the service log the missing sensor and retry at the next sample.
                return Err(error);
            }
        };
        // Aim under the number by the configured headroom.
        let aim = i32::from(degrees) * MILLIDEGREES - self.headroom;
        // What
        // The first pass of an episode starts from the released ceiling, which is
        // the highest hardware maximum any policy reports.
        // Why
        // `--margin` now says how far under the number to aim, so the law needs
        // only this pass and the previous one to settle there.
        // TypeScript pseudocode
        // const ceiling = law.nextCeiling({ previousCeiling: this.ceiling ?? policies.range.maximum, ... });
        let ceiling = self.law.next_ceiling(Pass {
            previous_ceiling: self.ceiling.unwrap_or(policies.range.maximum),
            previous_sample: self.previous_sample,
            sample,
            aim,
            running,
            range: policies.range,
            elapsed_ms,
        });
        if ceiling >= policies.range.maximum {
            // The law asks for everything the hardware has, so release the policies.
            // Keep this reading for the rate term while the policies stay released.
            self.ceiling = None;
            self.previous_sample = Some(sample);
            let released = self.release();
            if let Err(error) = released {
                // Surface both release and survey failures from the release branch.
                let mut errors = policies.errors.clone();
                errors.push(error.to_string());
                return Err(io::Error::other(errors.join("\n")));
            }
            self.record_mode(false, lines);
            if !policies.errors.is_empty() {
                // Surface survey failures as the holding branch does.
                return Err(io::Error::other(policies.errors.join("\n")));
            }
            return Ok(());
        }
        // What
        // Keep the pass state even when one policy refused its write.
        // Why
        // The next pass must continue from this ceiling and compare with this
        // reading, instead of starting again from the released maximum; the
        // policy that failed is retried on that pass.
        let applied = limit_all(&policies, &self.paths.runtime, ceiling, &mut self.requested);
        self.ceiling = Some(ceiling);
        self.previous_sample = Some(sample);
        self.record_mode(true, lines);
        // Preserve all policy-specific write failures for the service log.
        applied?;
        if ceiling <= policies.range.floor && sample > i32::from(degrees) * MILLIDEGREES {
            // The setting stays active and keeps sampling at every policy's floor.
            return Err(io::Error::other(format!(
                "CPU temperature stays above the {degrees} °C target at the CPUFreq floors, so setMaxCpuTemp needs a higher target"
            )));
        }
        // This pass successfully updated the controller.
        return Ok(());
    }
}

/// Name a target as the command wrote it.
fn describe_target(target: Target) -> String {
    return match target {
        Target::Off => "off".to_owned(),
        Target::Celsius(degrees) => format!("{degrees} °C"),
    };
}

/// Run under systemd,
/// which calls release after this process exits.
pub fn run(
    mut watcher: Watcher,
    interval: Duration,
) {
    // What
    // `None` starts an optional last diagnostic with no saved value.
    // Why
    // Polling continues on errors without logging the same failure on every sample.
    // TypeScript pseudocode
    // let previousError: string | undefined;
    let mut previous_error = None;
    // What
    // `None` records that no pass has started yet, so the first pass uses the
    // configured period.
    // Why
    // A service pass takes time on top of its sleep, and the error gain is per
    // second, so each later pass scales by the real time that elapsed.
    // TypeScript pseudocode
    // let previousStart: Date | undefined;
    let mut previous_start: Option<Instant> = None;
    // The only long-running loop. The configured interval puts a pause after each pass.
    loop {
        let started = Instant::now();
        // What
        // `match` measures the elapsed time from the previous pass start or
        // leaves the first pass without a measured interval.
        // Why
        // The law falls back to its configured period on the first pass and
        // uses the monotonic clock afterwards.
        // TypeScript pseudocode
        // const elapsed = previousStart === undefined ? undefined : started - previousStart;
        let elapsed_ms = match previous_start {
            Some(previous) => {
                let elapsed = started.duration_since(previous);
                Some(u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
            }
            None => None,
        };
        previous_start = Some(started);
        // What
        // Match either a successful step or its owned I/O error.
        // Why
        // Keep the running service available for retries and target changes.
        // TypeScript pseudocode
        // try { watcher.stepWithElapsed(elapsed); onSuccess(); } catch (error) { onError(error); }
        let outcome = watcher.step_with_elapsed(elapsed_ms);
        // Report every target and mode change before the failure of the same pass.
        for line in outcome.lines {
            // Send service diagnostics to the systemd journal via stderr.
            eprintln!("{line}");
        }
        match outcome.error {
            None => {
                if previous_error.take().is_some() {
                    // Report when a failing sensor or policy becomes usable again.
                    eprintln!("CPU temperature control recovered");
                }
            }
            Some(error) => {
                // Retain the text so it can be compared with the next pass.
                let message = error.to_string();
                // Compare by borrowed text and keep ownership for a changed message.
                if previous_error.as_deref() != Some(message.as_str()) {
                    // Send service diagnostics to the systemd journal via stderr.
                    eprintln!("CPU temperature control: {message}");
                    previous_error = Some(message);
                }
            }
        }
        // Block only this service thread between passes.
        thread::sleep(interval);
    }
}
