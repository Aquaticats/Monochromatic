//! What:
//!  The scratch repository,
//!  worktree script and background caller lines the reload proof runs inside its disposable machine.
//! Why:
//!  The repository's `/work` folder must be handed to the container user before the first Git call,
//!  and the caller line is what the four-at-once step runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! worktreeScript({ root, first, second, git, user }); starter({ release, worktree, change });
//! ```

/// What:
///  `CONTAINER_GIT` is the real Git executable inside the proof container,
///  `CONTAINER_USER` is the account every command runs as,
///  `WORKTREE_ROOT` is the scratch repository's folder and `WORKTREE_FIRST_PATH` and `WORKTREE_SECOND_PATH` are its two worktrees.
///  Their sibling typing them here would drift from the scripts that spell them.
/// Why:
///  the worktree script makes the repository under that root,
///  hands it to that account and adds those two worktrees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktreeRoot = '/work'; const containerGit = '/usr/bin/git';
/// ```
use crate::service_manager_proof_constants::{
    CONTAINER_GIT,
    CONTAINER_USER,
    WORKTREE_FIRST_PATH,
    WORKTREE_ROOT,
    WORKTREE_SECOND_PATH,
};
/// What:
///  `ProofContext` is the effectful handle the worktree steps run their commands through.
///  Its sibling module globals would share one machine list between proof runs.
/// Why:
///  creating the scratch repository runs through the context's injected command seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await context.inside({ machine, script });
/// ```
use crate::service_manager_proof_context::ProofContext;
/// What:
///  `ServiceManagerProofError` is the refusal returned when the scratch repository cannot be made.
///  Its sibling a plain `String` would lose the class name the captured outcomes compare.
/// Why:
///  `make_worktrees` returns it through `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `Machine` names the one disposable container the worktree script runs in.
///  Its sibling a bare container string would lose the unit count the proof holds.
/// Why:
///  both proofs pass their started machine to `make_worktrees`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { readonly container: string; readonly units: number };
/// ```
use crate::service_manager_proof_machine_types::Machine;

/// What:
///  `worktree_script` builds the shell script that makes the scratch repository
///  and its second worktree.
/// Why:
///  The first line hands `/work` to the container user,
///  and the hand-over precedes every Git call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return [`mkdir --parents ${root}`, `chown ${user}:${user} ${root}`, ...].join('\n');
/// ```
pub fn worktree_script(
    root: &str,
    first: &str,
    second: &str,
    git: &str,
    user: &str,
) -> String {
    let lines: [String; 12] = [
        format!("mkdir --parents {root}"),
        format!("chown {user}:{user} {root}"),
        format!("rm -rf {first} {second}"),
        format!("mkdir --parents {first}"),
        format!("cd {first}"),
        format!("{git} init --quiet --initial-branch=main ."),
        format!("{git} config user.email a@example.invalid"),
        format!("{git} config user.name 'a person'"),
        String::from(r#"printf "base\n" > a.txt"#),
        format!("{git} add a.txt"),
        format!("{git} commit --quiet --message base"),
        format!("cd {first} && {git} worktree add --quiet --detach {second}"),
    ];
    return lines.join("\n");
}

/// What:
///  `starter` builds one background caller line through one release and worktree.
/// Why:
///  The four-at-once step runs four of these in both worktrees and both releases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commands = [`printf 'base\\n${change}\\n' > ${worktree}/a.txt`, `cd ${worktree}`, `${release}/git add a.txt`, `${release}/git commit --message '${change}' -- a.txt >/dev/null 2>&1`, `echo "done ${change} $?"`].join('; ');
/// return `( ${commands} ) &`;
/// ```
pub fn starter(
    release: &str,
    worktree: &str,
    change: &str,
) -> String {
    let commands: [String; 5] = [
        format!("printf 'base\\n{change}\\n' > {worktree}/a.txt"),
        format!("cd {worktree}"),
        format!("{release}/git add a.txt"),
        format!("{release}/git commit --message '{change}' -- a.txt >/dev/null 2>&1"),
        format!("echo \"done {change} $?\""),
    ];
    return format!("( {} ) &", commands.join("; "));
}

/// What:
///  `make_worktrees` runs the worktree script inside the machine.
/// Why:
///  Both proofs start from a scratch repository with two worktree instances.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await inside({ machine, script: worktreeScript({ root: worktreeRoot, first: worktreePaths.first, second: worktreePaths.second, git: containerGit, user: containerUser }) });
/// ```
pub fn make_worktrees(
    context: &mut ProofContext,
    machine: &Machine,
) -> Result<(), ServiceManagerProofError> {
    let script: String = worktree_script(
        WORKTREE_ROOT,
        WORKTREE_FIRST_PATH,
        WORKTREE_SECOND_PATH,
        CONTAINER_GIT,
        CONTAINER_USER,
    );
    context.inside(machine, script.as_str())?;
    return Ok(());
}
