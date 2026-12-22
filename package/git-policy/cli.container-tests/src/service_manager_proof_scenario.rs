//! What:
//!  One arm of the reload proof's scenario:
//!  the machine,
//!  its preparation,
//!  the planted reload and the six commits and callers it runs.
//! Why:
//!  The arm owns the report a proof prints and judges,
//!  and the TypeScript
//!  `newArm` pairs preparation with the measured steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const arm = newArm({ machine, name }); await arm.prepare({ wrapper, installed }); const report = await arm.run({ probeDeadline });
//! ```

use crate::service_manager_proof_constants::{
    CONTAINER_RUNTIME_DIRECTORY,
    EARLIER_NOTES_FOLDER,
    EARLIER_RECORD_FILE,
    EARLIER_RELEASE,
    RELEASE_FIRST_PATH,
    RELEASE_SEED_PATH,
    RELEASE_SECOND_PATH,
    WORKTREE_FIRST_PATH,
    WORKTREE_SECOND_PATH,
};
use crate::service_manager_proof_context::ProofContext;
use crate::service_manager_proof_desktop::start_desktop;
use crate::service_manager_proof_error::ServiceManagerProofError;
use crate::service_manager_proof_machine_types::Machine;
use crate::service_manager_proof_planted_reload::{
    PlantedReload,
    planted_reload,
};
use crate::service_manager_proof_scenario_steps::{
    ArmSteps,
    Step,
    callers_step,
    commit,
    commit_steps,
    record_step,
};
use crate::service_manager_proof_unit_text::earlier_service_text;
use crate::service_manager_proof_worktrees::make_worktrees;

/// What:
///  `ArmReport` is what one arm did,
///  which is what the judgement reads.
/// Why:
///  The proof prints and judges reloads,
///  steps,
///  failures,
///  deaths and the
///  planted reload's own result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ArmReport = { readonly name: string; readonly reloads: string[]; readonly steps: string[]; readonly failures: string[]; readonly deaths: string[]; readonly planted: PlantedReload };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArmReport {
    /// The arm's name,
    /// which its report leads with.
    pub name: String,
    /// Every reload the manager ran after the planted one during the arm.
    pub reloads: Vec<String>,
    /// One line per step,
    /// in order.
    pub steps: Vec<String>,
    /// The commits that did not land.
    pub failures: Vec<String>,
    /// Steps after which the desktop service and target were gone.
    pub deaths: Vec<String>,
    /// What the fixture's own planted reload did.
    pub planted: PlantedReload,
}

/// What:
///  `Arm` holds one arm's machine,
///  name and report it is filling.
/// Why:
///  The script steps and the planted reload append to the same report lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arm = { prepare(input): Promise<void>; run(input): Promise<ArmReport> };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Arm {
    /// One line per step,
    /// the commit failures and the desktop deaths.
    pub state: ArmSteps,
    /// The arm's name,
    /// which its report leads with.
    pub name: String,
    /// How many reloads ran before the release's measured steps began.
    pub counted_from: usize,
    /// The reload records after the planted one.
    pub reloads: Vec<String>,
}

impl Arm {
    /// What:
    ///  `prepare` runs the arm's preparation steps on its machine.
    /// Why:
    ///  The TypeScript `Arm.prepare` closures wrap the same preparation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm.prepare({ wrapper, installed });
    /// ```
    pub fn prepare(
        &mut self,
        context: &mut ProofContext,
        wrapper: &str,
        installed: &str,
    ) -> Result<(), ServiceManagerProofError> {
        return prepare_arm(context, self, wrapper, installed);
    }

    /// What:
    ///  `run` runs the arm's planted reload and measured scenario steps.
    /// Why:
    ///  The TypeScript `Arm.run` closure wraps the same measured steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm.run({ probeDeadline });
    /// ```
    pub fn run(
        &mut self,
        context: &mut ProofContext,
        probe_deadline: &str,
    ) -> Result<ArmReport, ServiceManagerProofError> {
        return run_arm(context, self, probe_deadline);
    }
}

/// What:
///  `new_arm` builds one arm around its machine and name.
/// Why:
///  The proof names its arm `this worktree`,
///  and tests can use any name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// newArm({ machine, name });
/// ```
pub fn new_arm(machine: Machine, name: &str) -> Arm {
    return Arm {
        state: ArmSteps {
            machine,
            steps: Vec::new(),
            failures: Vec::new(),
            deaths: Vec::new(),
        },
        name: name.to_owned(),
        counted_from: 0,
        reloads: Vec::new(),
    };
}

/// What:
///  `prepare_arm` puts both releases in the machine,
///  makes worktrees,
///  seeds them through the installed release and writes the earlier unit text.
/// Why:
///  The machine then carries both the installed provisioning and a service
///  text no release under test wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepareArm({ state, wrapper, installed }) { ... }
/// ```
pub fn prepare_arm(
    context: &mut ProofContext,
    arm: &mut Arm,
    wrapper: &str,
    installed: &str,
) -> Result<(), ServiceManagerProofError> {
    let machine: Machine = arm.state.machine.clone();
    let copy_first: Vec<String> = vec![
        String::from("podman"),
        String::from("cp"),
        wrapper.to_owned(),
        format!("{}:{RELEASE_FIRST_PATH}/git", machine.container),
    ];
    context.run(copy_first.as_slice())?;
    context.inside(
        &machine,
        format!(
            "cp {RELEASE_FIRST_PATH}/git {RELEASE_SECOND_PATH}/git && chmod +x {RELEASE_FIRST_PATH}/git {RELEASE_SECOND_PATH}/git"
        )
        .as_str(),
    )?;
    make_worktrees(context, &machine)?;
    let copy_seed: Vec<String> = vec![
        String::from("podman"),
        String::from("cp"),
        installed.to_owned(),
        format!("{}:{RELEASE_SEED_PATH}/git", machine.container),
    ];
    context.run(copy_seed.as_slice())?;
    context.inside(
        &machine,
        format!("chmod +x {RELEASE_SEED_PATH}/git").as_str(),
    )?;
    let seeded = commit(context, &machine, RELEASE_SEED_PATH, WORKTREE_FIRST_PATH, "seed")?;
    arm.state.steps.push(format!(
        "the machine was provisioned by the release at {installed}, which made one commit: {}",
        seeded.output
    ));
    let installed_left: String = context.inside(
        &machine,
        format!(
            "grep --max-count=1 \"^ExecStart=\" {CONTAINER_RUNTIME_DIRECTORY}/systemd/user/monochromatic-git-policy-cli@.service 2>/dev/null || echo none"
        )
        .as_str(),
    )?;
    arm.state
        .steps
        .push(format!("the template the installation left: {installed_left}"));
    let earlier: &str = earlier_service_text();
    let write_lines: [String; 5] = [
        format!(
            "cat > {CONTAINER_RUNTIME_DIRECTORY}/systemd/user/monochromatic-git-policy-cli@.service <<'EOF'"
        ),
        earlier.to_owned(),
        String::from("EOF"),
        format!(
            "mkdir --parents {CONTAINER_RUNTIME_DIRECTORY}/systemd/user/{EARLIER_NOTES_FOLDER}"
        ),
        format!(
            "printf '%s\\n' 'the record of the texts {EARLIER_RELEASE} left' > {CONTAINER_RUNTIME_DIRECTORY}/systemd/user/{EARLIER_NOTES_FOLDER}/{EARLIER_RECORD_FILE}"
        ),
    ];
    context.inside(&machine, write_lines.join("\n").as_str())?;
    let earlier_left: String = context.inside(
        &machine,
        format!(
            "grep --max-count=1 \"^ExecStart=\" {CONTAINER_RUNTIME_DIRECTORY}/systemd/user/monochromatic-git-policy-cli@.service"
        )
        .as_str(),
    )?;
    arm.state.steps.push(format!(
        "the fixture wrote {EARLIER_RELEASE}'s service unit text, which the manager reads at the planted reload below, as a machine that installed that release carries it: {earlier_left}"
    ));
    return Ok(());
}

/// What:
///  `run_arm` starts the desktop,
///  plants one reload,
///  restarts the desktop and
///  runs the scenario steps,
///  counting reloads after the plant.
/// Why:
///  These are the measured steps whose zero reload count the proof judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runArm({ state, probeDeadline }) { ... }
/// ```
pub fn run_arm(
    context: &mut ProofContext,
    arm: &mut Arm,
    probe_deadline: &str,
) -> Result<ArmReport, ServiceManagerProofError> {
    let machine: Machine = arm.state.machine.clone();
    start_desktop(context, &machine, probe_deadline)?;
    record_step(
        context,
        &mut arm.state,
        "the machine the installed release provisioned, with the stand-in up",
    )?;
    let before_the_plant: usize = crate::service_manager_proof_desktop::reloads(context, &machine)?
        .len();
    let planted: PlantedReload =
        planted_reload(context, &machine, &mut arm.state.steps, before_the_plant)?;
    start_desktop(context, &machine, probe_deadline)?;
    record_step(
        context,
        &mut arm.state,
        "the stand-in the fixture started again",
    )?;
    arm.counted_from = crate::service_manager_proof_desktop::reloads(context, &machine)?.len();
    let steps: [Step; 6] = [
        Step {
            label: String::from("the first commit of release A"),
            release: String::from(RELEASE_FIRST_PATH),
            worktree: String::from(WORKTREE_FIRST_PATH),
            change: String::from("a1"),
        },
        Step {
            label: String::from("an upgrade to release B"),
            release: String::from(RELEASE_SECOND_PATH),
            worktree: String::from(WORKTREE_FIRST_PATH),
            change: String::from("b1"),
        },
        Step {
            label: String::from("a downgrade to release A"),
            release: String::from(RELEASE_FIRST_PATH),
            worktree: String::from(WORKTREE_FIRST_PATH),
            change: String::from("a2"),
        },
        Step {
            label: String::from("release B again"),
            release: String::from(RELEASE_SECOND_PATH),
            worktree: String::from(WORKTREE_FIRST_PATH),
            change: String::from("b2"),
        },
        Step {
            label: String::from("release A in a second worktree"),
            release: String::from(RELEASE_FIRST_PATH),
            worktree: String::from(WORKTREE_SECOND_PATH),
            change: String::from("a3"),
        },
        Step {
            label: String::from("release B in the second worktree"),
            release: String::from(RELEASE_SECOND_PATH),
            worktree: String::from(WORKTREE_SECOND_PATH),
            change: String::from("b3"),
        },
    ];
    commit_steps(context, &mut arm.state, steps.as_slice())?;
    callers_step(context, &mut arm.state)?;
    let asked: Vec<String> = crate::service_manager_proof_desktop::reloads(context, &machine)?;
    let after_plant: i64 = asked.len() as i64 - arm.counted_from as i64;
    arm.state.steps.push(format!(
        "the manager was asked to re-read its units {after_plant} time(s) after the fixture's planted reload, {} in this machine's whole life",
        asked.len()
    ));
    arm.reloads = if arm.counted_from < asked.len() {
        asked[arm.counted_from..].to_vec()
    } else {
        Vec::new()
    };
    return Ok(ArmReport {
        name: arm.name.clone(),
        reloads: arm.reloads.clone(),
        steps: arm.state.steps.clone(),
        failures: arm.state.failures.clone(),
        deaths: arm.state.deaths.clone(),
        planted,
    });
}
