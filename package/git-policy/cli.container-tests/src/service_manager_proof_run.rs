//! What:
//!  The reload proof's arm runner,
//!  retry rule,
//!  printed report and verdict.
//! Why:
//!  The runnable reload proof starts one arm on a disposable machine,
//!  retries only container-runtime transport failures on a fresh machine,
//!  prints what the arm saw and fails when any proof condition is unmet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const measured = await runArmAgain(...); printReport({ report: measured }); ... throw new NativeVerificationError(`THE PROOF FAILED: ...`);
//! ```

/// What:
///  `ProofContext` is the effectful handle one arm runs through,
///  and `is_transport_failure` says whether a refusal was a container-runtime transport failure.
///  Their sibling retrying every failure would repeat a real proof failure three times.
/// Why:
///  the run starts an arm on the context and retries only the failures that function accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!isTransportFailure(error)) throw error;
/// ```
use crate::service_manager_proof_context::{
    ProofContext,
    is_transport_failure,
};
/// What:
///  `reload_duration` reduces a manager reload line to its duration tail.
///  Its sibling printing the whole manager sentence would break the report's column shape.
/// Why:
///  the printed report lists each reload's duration beside the arm it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const duration = reloadDuration(line);
/// ```
use crate::service_manager_proof_desktop::reload_duration;
/// What:
///  `ServiceManagerProofError` is the refusal an arm returns and the type of the run's own failure.
///  Its sibling a plain `String` would lose the class name the captured outcomes compare.
/// Why:
///  both starting an arm and judging its report fail through this one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `start_machine` starts and provisions a disposable proof container.
///  Its sibling starting the container inside the retry loop would leak the machine a refused start left.
/// Why:
///  every attempt of one arm starts its own machine with this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const machine = await startMachine({ image, units });
/// ```
use crate::service_manager_proof_machine::start_machine;
/// What:
///  `ReloadProofOptions` carries what the reload proof command line asked for:
///  image,
///  installed wrapper,
///  unit count and probe deadline.
///  Its sibling positional arguments would let two settings swap places unnoticed.
/// Why:
///  the run reads each setting by name from the one record the option reader returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReloadProofOptions = { readonly image: string; readonly installedWrapper: string; readonly units: number; readonly probeDeadline: string };
/// ```
use crate::service_manager_proof_options::ReloadProofOptions;
/// What:
///  `Arm` is one scenario arm with its machine,
///  `ArmReport` is what it did and `new_arm` starts one on a prepared machine.
///  Their sibling a loose tuple would not tie the report to the arm that produced it.
/// Why:
///  the run creates an arm,
///  prepares it and judges the `ArmReport` it returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = newArm({ machine, name }); const report = await arm.run({ probeDeadline });
/// ```
use crate::service_manager_proof_scenario::{
    Arm,
    ArmReport,
    new_arm,
};

/// How many times one arm is started before a runtime failure ends the run.
const ARM_ATTEMPTS: u64 = 3;

/// The leading description every run's arm uses.
const ARM_NAME: &str = "this worktree";

/// What:
///  `ArmRun` carries the options for one arm's start.
/// Why:
///  One typed record keeps the retry and start calls readable.
#[derive(Clone, Debug)]
struct ArmRun {
    /// The arm's name.
    name: String,
    /// The gate image the machine starts from.
    image: String,
    /// The executable of the release under test.
    wrapper: String,
    /// The executable of the release installed from `main`.
    installed: String,
    /// How long the desktop stand-in's start may take.
    probe_deadline: String,
    /// How many transient units the machine holds.
    units: f64,
}

/// What:
///  `run_arm` starts one fresh machine and runs its prepared scenario.
/// Why:
///  A retry repeats only steps on a machine made for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runArm({ name, image, wrapper, installed, probeDeadline, units }) { const running = await startMachine({ image, units }); const arm = newArm({ machine: running.machine, name }); await arm.prepare({ wrapper, installed }); return arm.run({ probeDeadline }); }
/// ```
fn run_arm(
    context: &mut ProofContext,
    request: &ArmRun,
) -> Result<ArmReport, ServiceManagerProofError> {
    let machine = start_machine(context, request.image.as_str(), request.units)?;
    let mut arm: Arm = new_arm(machine, request.name.as_str());
    arm.prepare(
        context,
        request.wrapper.as_str(),
        request.installed.as_str(),
    )?;
    return arm.run(context, request.probe_deadline.as_str());
}

/// What:
///  `run_arm_again` retries an arm only when the container runtime refused a session.
/// Why:
///  A loaded podman may lose a session in a container holding thousands of units;
///  that reports the host,
///  not the wrapper,
///  so the arm starts fresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runArmAgain({ attempt, attempts, ... }) { try { return await runArm(...); } catch (error) { if (!isTransportFailure(error.message) || attempt + 1 >= attempts) throw error; console.error(`arm ${name}: the container runtime failed, so this arm starts again on a fresh machine (${attempt + 1} of ${attempts - 1})`); return runArmAgain({ ... attempt: attempt + 1 }); } }
/// ```
fn run_arm_again(
    context: &mut ProofContext,
    attempts: u64,
    request: &ArmRun,
) -> Result<ArmReport, ServiceManagerProofError> {
    let mut attempt: u64 = 0;
    loop {
        match run_arm(context, request) {
            Ok(report) => return Ok(report),
            Err(error) => {
                let can_retry: bool =
                    is_transport_failure(error.message()) && attempt + 1 < attempts;
                if !can_retry {
                    return Err(error);
                }
                context.error(
                    format!(
                        "arm {}: the container runtime failed, so this arm starts again on a fresh machine ({} of {})",
                        request.name,
                        attempt + 1,
                        attempts - 1
                    )
                    .as_str(),
                );
                attempt += 1;
            }
        }
    }
}

/// What:
///  `print_report` prints every step,
///  reload,
///  failure and desktop death of one arm.
/// Why:
///  A failed run still says what the arm saw,
///  which separates an empty fixture from one that proves the defect gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`\narm ${report.name}:`); for (const step of report.steps) console.log(`  ${step}`); for (const line of report.reloads) console.log(`  ${reloadDuration({ line })}`); console.log(`  commits that did not land: ${report.failures.length === 0 ? 'none' : report.failures.join('; ')}`); console.log(`  the desktop stand-in ended: ${report.deaths.length === 0 ? 'never' : report.deaths.join('; ')}`);
/// ```
pub fn print_report(
    context: &mut ProofContext,
    report: &ArmReport,
) {
    context.line(format!("\narm {}:", report.name).as_str());
    for step in &report.steps {
        context.line(format!("  {step}").as_str());
    }
    for line in &report.reloads {
        context.line(format!("  {}", reload_duration(line)).as_str());
    }
    let failures: String = if report.failures.is_empty() {
        String::from("none")
    } else {
        report.failures.join("; ")
    };
    context.line(format!("  commits that did not land: {failures}").as_str());
    let deaths: String = if report.deaths.is_empty() {
        String::from("never")
    } else {
        report.deaths.join("; ")
    };
    context.line(format!("  the desktop stand-in ended: {deaths}").as_str());
}

/// What:
///  `run_proof_inner` runs the arm and judges its report.
/// Why:
///  Every failure condition is appended in the TypeScript's fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main_() { ... const problems = []; ... if (problems.length > 0) throw new NativeVerificationError(`THE PROOF FAILED: ${problems.join('; ')}`); console.log('THE PROOF PASSED: ...'); }
/// ```
fn run_proof_inner(
    context: &mut ProofContext,
    options: &ReloadProofOptions,
    candidate: &str,
) -> Result<(), ServiceManagerProofError> {
    let request: ArmRun = ArmRun {
        name: String::from(ARM_NAME),
        image: options.image.clone(),
        wrapper: candidate.to_owned(),
        installed: options.installed_wrapper.clone(),
        probe_deadline: options.probe_deadline.clone(),
        units: options.units,
    };
    let measured: ArmReport = run_arm_again(context, ARM_ATTEMPTS, &request)?;
    print_report(context, &measured);
    context.line(
        format!(
            "\nthe release built from this worktree asked for {} manager-wide reload(s) after the fixture's own planted reload",
            measured.reloads.len()
        )
        .as_str(),
    );
    let mut problems: Vec<String> = Vec::new();
    if !measured.failures.is_empty() {
        problems.push(format!(
            "the release from this worktree failed its own steps: {}",
            measured.failures.join("; ")
        ));
    }
    if !measured.deaths.is_empty() {
        problems.push(format!(
            "the release from this worktree ended the unrelated desktop: {}",
            measured.deaths.join("; ")
        ));
    }
    if !measured.reloads.is_empty() {
        problems.push(format!(
            "the release from this worktree asked the manager to re-read its units {} time(s)",
            measured.reloads.len()
        ));
    }
    let planted = &measured.planted;
    if planted.recorded != 1 {
        problems.push(format!(
            "the fixture's own planted reload was recorded {} time(s) by the manager, so this fixture would prove nothing about a manager reading every unit",
            planted.recorded
        ));
    }
    if !planted.ended_the_desktop {
        problems.push(String::from(
            "the fixture's own planted reload did not end the unrelated desktop, so this fixture does not reproduce the harm",
        ));
    }
    if !problems.is_empty() {
        return Err(ServiceManagerProofError::new(format!(
            "THE PROOF FAILED: {}",
            problems.join("; ")
        )));
    }
    context.line(
        "THE PROOF PASSED: the fixture's own planted reload ended the desktop stand-in, the stand-in the fixture started again stayed up, and the release built from this worktree asked the manager for no manager-wide read of its units",
    );
    return Ok(());
}

/// What:
///  `run_proof` runs the measured arm,
///  removes every container and returns the verdict.
/// Why:
///  The removal runs whether the verdict passed or the run threw,
///  matching the TypeScript `await using` cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main_() { const removal = { async [Symbol.asyncDispose]() { await removeKeptMachines(); } }; ... }
/// ```
pub fn run_proof(
    context: &mut ProofContext,
    options: &ReloadProofOptions,
    candidate: &str,
) -> Result<(), ServiceManagerProofError> {
    let result: Result<(), ServiceManagerProofError> = run_proof_inner(context, options, candidate);
    let cleanup: Result<(), ServiceManagerProofError> = context.remove_kept_machines();
    return match result {
        Err(error) => Err(error),
        Ok(()) => cleanup,
    };
}
