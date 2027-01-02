//! What:
//!  The scenario's commit,
//!  desktop-reading and parallel-caller steps.
//! Why:
//!  The reload proof runs one commit after another through both releases and worktrees,
//!  reads the desktop after each,
//!  and runs four callers at once;
//!  these steps own the scripts and report lines that record each outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! commit({ machine, release, worktree, change }); recordStep({ state, label }); callersStep({ state }); commitSteps({ state, steps, index });
//! ```

/// What:
///  `parse_javascript_number` reads a number by JavaScript's rules.
///  Its sibling `str::parse` would accept and refuse different spellings.
/// Why:
///  the status a refused commit printed is read into its number the way the proof's TypeScript form read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = Number(text);
/// ```
use git_policy_rented_try::rented_options_javascript_text::parse_javascript_number;
/// What:
///  `RELEASE_FIRST_PATH` and `RELEASE_SECOND_PATH` are the folders the two releases under test sit in,
///  and `WORKTREE_FIRST_PATH` and `WORKTREE_SECOND_PATH` are the two worktrees of the scratch repository.
///  Their sibling typing them here would drift from the scripts that spell them.
/// Why:
///  each commit step names one of those releases and one of those worktrees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releaseFirstPath = '/opt/release-a'; const worktreeFirstPath = '/work/one';
/// ```
use crate::service_manager_proof_constants::{
    RELEASE_FIRST_PATH,
    RELEASE_SECOND_PATH,
    WORKTREE_FIRST_PATH,
    WORKTREE_SECOND_PATH,
};
/// What:
///  `ProofContext` is the effectful handle each step runs its commands through.
///  Its sibling module globals would share one machine list between proof runs.
/// Why:
///  a commit,
///  desktop read or caller start goes through the context's injected command seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await context.inside({ machine, script });
/// ```
use crate::service_manager_proof_context::ProofContext;
/// What:
///  `describe` prints a desktop state,
///  `desktop` asks the machine for the stand-in's current state,
///  and `is_alive` says whether both units are active and a bus owner exists.
///  Their sibling reading the scripts here would repeat the desktop stand-in's own checks.
/// Why:
///  each step records the desktop state in its report line and a dead stand-in in the deaths list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `${label}: ${describe({ state: read })}`; if (!isAlive(read)) state.deaths.push(line);
/// ```
use crate::service_manager_proof_desktop::{
    describe,
    desktop,
    is_alive,
};
/// What:
///  `ServiceManagerProofError` is the refusal a step returns when its command cannot run.
///  Its sibling a plain `String` would lose the class name the captured outcomes compare.
/// Why:
///  the steps return it through `?` at every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `Machine` names the one disposable container a step runs in.
///  Its sibling a bare container string would lose the unit count the proof holds.
/// Why:
///  the `ArmSteps` each step receives carries the machine its commands name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { readonly container: string; readonly units: number };
/// ```
use crate::service_manager_proof_machine_types::Machine;
/// What:
///  `starter` builds the background command line that makes one commit in one worktree with one release.
///  Its sibling writing that line inline would repeat it at the four-caller step.
/// Why:
///  the several-callers step runs four of those lines at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = starter({ release, worktree, change });
/// ```
use crate::service_manager_proof_worktrees::starter;

/// How many lines of a refused step's answer a report quotes.
const REPORTED_TAIL_LINES: usize = 6;

/// What:
///  `ArmSteps` is the machine and the report lists one scenario arm fills.
/// Why:
///  The step functions read the machine and append to steps,
///  failures and deaths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ArmSteps = { readonly machine: Machine; readonly steps: string[]; readonly failures: string[]; readonly deaths: string[] };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ArmSteps {
    /// The machine this arm owns,
    /// which its steps name.
    pub machine: Machine,
    /// One line per step,
    /// in the order they ran.
    pub steps: Vec<String>,
    /// The commits that did not land.
    pub failures: Vec<String>,
    /// The steps after which the desktop service and target were gone.
    pub deaths: Vec<String>,
}

/// What:
///  `Step` names one commit through one release in one worktree.
/// Why:
///  The scenario runs six of these in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Step = { readonly label: string; readonly release: string; readonly worktree: string; readonly change: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step {
    /// The step's name,
    /// which its report line leads with.
    pub label: String,
    /// The release directory holding `git`.
    pub release: String,
    /// The worktree the commit is made in.
    pub worktree: String,
    /// The text the commit adds to `a.txt`.
    pub change: String,
}

/// What:
///  `CommitAnswer` says whether one commit landed and quotes its last lines.
/// Why:
///  A refused commit is recorded as a failure rather than thrown away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitAnswer = { readonly landed: boolean; readonly output: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitAnswer {
    /// Whether the status the script wrote was zero.
    pub landed: bool,
    /// The last lines of the answer joined with ` | `.
    pub output: String,
}

/// What:
///  `commit` runs one commit through one release's wrapper and reads its status.
/// Why:
///  The status line keeps a refused commit readable without throwing away the steps that follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await askedOrNothing({ machine, script: [`printf 'base\\n${change}\\n' > ${worktree}/a.txt`, `cd ${worktree}`, 'set +e', `${release}/git add a.txt`, `${release}/git commit --message '${change}' -- a.txt`, 'echo "status=$?"'].join('\n') }); const tail = answer.split('\n').slice(-6).join(' | '); return { landed: Math.trunc(Number(answer.slice(answer.lastIndexOf('status=') + 'status='.length))) === 0, output: tail };
/// ```
pub fn commit(
    context: &mut ProofContext,
    machine: &Machine,
    release: &str,
    worktree: &str,
    change: &str,
) -> Result<CommitAnswer, ServiceManagerProofError> {
    let lines: [String; 6] = [
        format!("printf 'base\\n{change}\\n' > {worktree}/a.txt"),
        format!("cd {worktree}"),
        String::from("set +e"),
        format!("{release}/git add a.txt"),
        format!("{release}/git commit --message '{change}' -- a.txt"),
        String::from("echo \"status=$?\""),
    ];
    let script: String = lines.join("\n");
    let answer: String = context.asked_or_nothing(machine, script.as_str());
    let parts: Vec<&str> = answer.split('\n').collect();
    let start: usize = parts.len().saturating_sub(REPORTED_TAIL_LINES);
    let tail: String = parts[start..].join(" | ");
    let start_at: usize = match answer.rfind("status=") {
        Some(at) => at + "status=".len(),
        None => 6,
    };
    let sliced: &str = if start_at < answer.len() {
        &answer[start_at..]
    } else {
        ""
    };
    let number: f64 = parse_javascript_number(sliced).unwrap_or(f64::NAN);
    let landed: bool = number.trunc() == 0.0;
    return Ok(CommitAnswer {
        landed,
        output: tail,
    });
}

/// What:
///  `record_step` reads the desktop stand-in and records its state for one label.
/// Why:
///  Every step's reading says whether the unrelated desktop survived it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = await desktop({ machine: state.machine }); const line = `${label}: ${describe({ state: read })}`; state.steps.push(line); if (!isAlive(read)) state.deaths.push(line);
/// ```
pub fn record_step(
    context: &mut ProofContext,
    state: &mut ArmSteps,
    label: &str,
) -> Result<(), ServiceManagerProofError> {
    let read = desktop(context, &state.machine)?;
    let line: String = format!("{label}: {}", describe(&read));
    state.steps.push(line.clone());
    if !is_alive(&read) {
        state.deaths.push(line);
    }
    return Ok(());
}

/// What:
///  `attempt_commit` runs one step,
///  records a failed commit and reads the desktop.
/// Why:
///  Both the commit failure and the desktop reading are report entries of the step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await commit({ machine: state.machine, release: step.release, worktree: step.worktree, change: step.change }); if (!result.landed) state.failures.push(`${step.label}: the commit did not land: ${result.output}`); await recordStep({ state, label: step.label });
/// ```
pub fn attempt_commit(
    context: &mut ProofContext,
    state: &mut ArmSteps,
    step: &Step,
) -> Result<(), ServiceManagerProofError> {
    let result: CommitAnswer = commit(
        context,
        &state.machine,
        step.release.as_str(),
        step.worktree.as_str(),
        step.change.as_str(),
    )?;
    if !result.landed {
        state.failures.push(format!(
            "{}: the commit did not land: {}",
            step.label, result.output
        ));
    }
    return record_step(context, state, step.label.as_str());
}

/// What:
///  `callers_step` runs four callers at once in both worktrees and both releases.
/// Why:
///  That is the load the incident's manager had when one of its reloads ended the session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [starter(...), ...]; const parallel = await inside({ machine: state.machine, script: `${lines.join('\n')}\nwait` }); for (const line of parallel.split('\n')) { if (line === '') continue; if (!line.endsWith(' 0')) state.failures.push(`a caller at once: ${line}`); } await recordStep({ state, label: 'several callers at once' });
/// ```
pub fn callers_step(
    context: &mut ProofContext,
    state: &mut ArmSteps,
) -> Result<(), ServiceManagerProofError> {
    let lines: [String; 4] = [
        starter(RELEASE_FIRST_PATH, WORKTREE_FIRST_PATH, "p1"),
        starter(RELEASE_SECOND_PATH, WORKTREE_FIRST_PATH, "p2"),
        starter(RELEASE_FIRST_PATH, WORKTREE_SECOND_PATH, "p3"),
        starter(RELEASE_SECOND_PATH, WORKTREE_SECOND_PATH, "p4"),
    ];
    let script: String = format!("{}\nwait", lines.join("\n"));
    let parallel: String = context.inside(&state.machine, script.as_str())?;
    for line in parallel.split('\n') {
        if line.is_empty() {
            continue;
        }
        if !line.ends_with(" 0") {
            state.failures.push(format!("a caller at once: {line}"));
        }
    }
    return record_step(context, state, "several callers at once");
}

/// What:
///  `commit_steps` runs the scenario's steps one after another in order.
/// Why:
///  Each commit lands on the branch the previous one moved,
///  so the steps cannot run concurrently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[index]; if (step === undefined) return; await attemptCommit({ state, step }); await commitSteps({ state, steps, index: index + 1 });
/// ```
pub fn commit_steps(
    context: &mut ProofContext,
    state: &mut ArmSteps,
    steps: &[Step],
) -> Result<(), ServiceManagerProofError> {
    for step in steps {
        attempt_commit(context, state, step)?;
    }
    return Ok(());
}
