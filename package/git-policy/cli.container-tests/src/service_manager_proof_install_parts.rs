//! What:
//!  The commit,
//!  worktree,
//!  journal and wrapper steps of the install proof.
//! Why:
//!  The install proof commits through two releases in two worktrees,
//!  reads the manager's journal and failed units,
//!  and puts wrappers into the container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! commit({ machine, release, worktree, change, file, background }); seedWorktree(...); waited(...); failedUnits(...); putWrapper(...);
//! ```

/// What:
///  `CONTAINER_RUNTIME_DIRECTORY` is the account runtime folder inside the proof container,
///  and `OLDER_RELEASE` is the folder the previous Git release is installed at.
///  Their sibling typing the paths here would drift from the scripts that spell them.
/// Why:
///  a background commit writes its status file under that runtime folder,
///  and the upgrade proof installs its old wrapper under that release folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containerRuntimeDirectory = '/run/user/0'; const olderRelease = '/opt/release-old';
/// ```
use crate::service_manager_proof_constants::{
    CONTAINER_RUNTIME_DIRECTORY,
    OLDER_RELEASE,
};
/// What:
///  `ProofContext` is the effectful handle every proof step receives:
///  command runner,
///  printer,
///  sleeper and started containers.
///  Its sibling module globals would share one machine list between proof runs.
/// Why:
///  each commit,
///  seed,
///  wait and wrapper step runs its script through the context's injected command seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await context.inside({ machine, script });
/// ```
use crate::service_manager_proof_context::ProofContext;
/// What:
///  `ServiceManagerProofError` is the refusal a step returns when its container command fails.
///  Its sibling a plain `String` would lose the class name the captured outcomes compare.
/// Why:
///  every function here returns it,
///  so a failed `podman exec` reaches the proof typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `non_empty_lines` trims a listing and drops its blank lines,
///  and `status_of` reads the status a background commit wrote into its first `status=` line.
///  Their sibling splitting and parsing inline would repeat the JavaScript-compatible rules.
/// Why:
///  the failed-unit listing is read into unit names only,
///  and the waited commit's status is read from the line the commit wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const units = nonEmptyLines(listed); const status = statusOf(printed);
/// ```
use crate::service_manager_proof_install_answers::{
    non_empty_lines,
    status_of,
};
/// What:
///  `Machine` names the one disposable container a proof step runs in.
///  Its sibling a bare container string would lose the unit count the proof holds.
/// Why:
///  every step's `podman exec` names the machine in the `Machine` record it is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { readonly container: string; readonly units: number };
/// ```
use crate::service_manager_proof_machine_types::Machine;

/// What:
///  `WaitedCommit` is the status a background commit ended with and its last lines.
/// Why:
///  The concurrent pair's two statuses and printouts are judged together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitedCommit = { readonly status: number; readonly printed: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct WaitedCommit {
    /// The status the commit wrote for itself.
    pub status: f64,
    /// The commit's last lines joined onto one line.
    pub printed: String,
}

/// What:
///  `commit` runs one commit through one release in one worktree.
/// Why:
///  A background commit leaves its status in a file the `waited` loop reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return inside({ machine, script: [`cd ${worktree}`, `printf 'base\\n${change}\\n' > ${file}`, `${release}/git add ${file}`, background ? `{ ${release}/git commit --message '${change}' -- ${file}; echo "status=$?"; } > ${containerRuntimeDirectory}/${change}.out 2>&1 & echo started` : `set +e; ${release}/git commit --message '${change}' -- ${file} 2>&1 | tail -n 2; echo "status=\${PIPESTATUS[0]}"`].join('\n') });
/// ```
pub fn commit(
    context: &mut ProofContext,
    machine: &Machine,
    release: &str,
    worktree: &str,
    change: &str,
    file: &str,
    background: bool,
) -> Result<String, ServiceManagerProofError> {
    let command_line: String = if background {
        format!(
            "{{ {release}/git commit --message '{change}' -- {file}; echo \"status=$?\"; }} > {CONTAINER_RUNTIME_DIRECTORY}/{change}.out 2>&1 & echo started"
        )
    } else {
        format!(
            "set +e; {release}/git commit --message '{change}' -- {file} 2>&1 | tail -n 2; echo \"status=${{PIPESTATUS[0]}}\""
        )
    };
    let lines: [String; 4] = [
        format!("cd {worktree}"),
        format!("printf 'base\\n{change}\\n' > {file}"),
        format!("{release}/git add {file}"),
        command_line,
    ];
    return context.inside(machine, lines.join("\n").as_str());
}

/// What:
///  `seed_worktree` makes one seed commit through the older release.
/// Why:
///  Both worktrees must be seeded so their instances load the older unit text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seeded = await commit({ machine, release: olderRelease, worktree, change: 'seed', file: 'a.txt', background: false }); if (!seeded.includes('status=0')) throw new NativeVerificationError(`the older release did not seed ${worktree}: ${seeded}`);
/// ```
pub fn seed_worktree(
    context: &mut ProofContext,
    machine: &Machine,
    worktree: &str,
) -> Result<(), ServiceManagerProofError> {
    let seeded: String = commit(
        context,
        machine,
        OLDER_RELEASE,
        worktree,
        "seed",
        "a.txt",
        false,
    )?;
    if !seeded.contains("status=0") {
        return Err(ServiceManagerProofError::new(format!(
            "the older release did not seed {worktree}: {seeded}"
        )));
    }
    return Ok(());
}

/// What:
///  `waited` waits until a background commit wrote its status line and reads it.
/// Why:
///  The pair of concurrent commits is judged by both statuses and the commit count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await inside({ machine, script: ['set +e', 'for _ in $(seq 1 2400); do', `  grep --quiet '^status=' ${containerRuntimeDirectory}/${change}.out 2>/dev/null && break`, '  sleep 0.05', 'done', `tail -n 3 ${containerRuntimeDirectory}/${change}.out 2>/dev/null || true`].join('\n') }); return { status: statusOf({ printed: answer }), printed: answer.replaceAll('\n', ' | ') };
/// ```
pub fn waited(
    context: &mut ProofContext,
    machine: &Machine,
    change: &str,
) -> Result<WaitedCommit, ServiceManagerProofError> {
    let lines: [String; 6] = [
        String::from("set +e"),
        String::from("for _ in $(seq 1 2400); do"),
        format!(
            "  grep --quiet '^status=' {CONTAINER_RUNTIME_DIRECTORY}/{change}.out 2>/dev/null && break"
        ),
        String::from("  sleep 0.05"),
        String::from("done"),
        format!(
            "tail -n 3 {CONTAINER_RUNTIME_DIRECTORY}/{change}.out 2>/dev/null || true"
        ),
    ];
    let answer: String = context.inside(machine, lines.join("\n").as_str())?;
    let status: f64 = status_of(answer.as_str());
    let printed: String = answer.replace('\n', " | ");
    return Ok(WaitedCommit {
        status,
        printed,
    });
}

/// What:
///  `failed_units` lists the unit names the manager left failed.
/// Why:
///  A failed wrapper unit is a proof failure named in the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = await inside({ machine, script: "systemctl --user list-units --state=failed --all --plain --no-legend --no-pager 2>/dev/null | awk '{print $1}'" }); return nonEmptyLines({ listed });
/// ```
pub fn failed_units(
    context: &mut ProofContext,
    machine: &Machine,
) -> Result<Vec<String>, ServiceManagerProofError> {
    let script: &str = "systemctl --user list-units --state=failed --all --plain --no-legend --no-pager 2>/dev/null | awk '{print $1}'";
    let listed: String = context.inside(machine, script)?;
    return Ok(non_empty_lines(listed.as_str()));
}

/// What:
///  `put_wrapper` puts one wrapper at `<folder>/git` and makes it executable.
/// Why:
///  Each release in the container is a `git` program under its release folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await inside({ machine, script: `mkdir --parents ${folder}` }); await run({ args: ['podman', 'cp', wrapper, `${machine.container}:${folder}/git`] }); await inside({ machine, script: `chmod +x ${folder}/git` });
/// ```
pub fn put_wrapper(
    context: &mut ProofContext,
    machine: &Machine,
    wrapper: &str,
    folder: &str,
) -> Result<(), ServiceManagerProofError> {
    context.inside(machine, format!("mkdir --parents {folder}").as_str())?;
    let copy_args: Vec<String> = vec![
        String::from("podman"),
        String::from("cp"),
        wrapper.to_owned(),
        format!("{}:{folder}/git", machine.container),
    ];
    context.run(copy_args.as_slice())?;
    context.inside(machine, format!("chmod +x {folder}/git").as_str())?;
    return Ok(());
}
