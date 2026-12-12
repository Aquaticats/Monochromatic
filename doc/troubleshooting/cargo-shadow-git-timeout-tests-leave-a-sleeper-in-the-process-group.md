# Cargo shadow 0.1.5-alpha.45 Git timeout tests can leave an exited sleeper in the process group

Codex reproduced this on an OVHcloud Kubernetes worker and checked the fixture change.
The findings are unapproved.
The production process group checks have not changed.

## Symptom

With no delegated control group and a container parent that did not collect orphaned children,
two controls in `git_fallback_tests.rs` failed.

- `a_git_that_outlives_its_bound_is_stopped_and_named` printed `5.319330824s`
  at the assertion on elapsed time in the original run.
- `a_timeout_in_the_sequential_fallback_is_reported_not_skipped` expected a timeout.
  Cargo shadow instead reported
  `the members of the process group could not be shown gone within 5s`.

The first run passed 66 of 68 selected tests.
The pod's process table showed 204 zombies.
That count covers the whole pod.
The two `sleep` entries had parent 1 and process groups 19912 and 20244.
The parent appeared as `node-MainThread`.

## Root cause

At `592a2f828c` the test programs ran a shell that could spawn a separate sleeper.
The first test set up its child in `package/cargo-shadow/cli/src/git_fallback_tests.rs:746`.

```rust
// package/cargo-shadow/cli/src/git_fallback_tests.rs
environment.git.program = script(directory.path(), "slow-git", "sleep 5");
```

The second test used the same command for an upstream lookup in the shell case at line 1142.

```sh
# package/cargo-shadow/cli/src/git_fallback_tests.rs
*upstream*) sleep 5;;
```

With no user manager the worker used a process group.
At `package/cargo-shadow/cli/src/bounded_run_containment_process_group.rs:205` the shadow stopped the group
and collected its own child.

```rust
// package/cargo-shadow/cli/src/bounded_run_containment_process_group.rs
let reaped: Reaped = {
    let _ = kill_process_group(group, Signal::KILL);
    reap(child)
};
```

The check at line 211 still required the group to disappear.

```rust
// package/cargo-shadow/cli/src/bounded_run_containment_process_group.rs
if test_kill_process_group(group) == Err(Errno::SRCH) {
```

A killed shell can leave its killed child for another process to collect.
That sleeper kept the group visible.
The shadow could not prove that every member had gone.
The observed refusal does not establish that a program could still write.

## Verification at 2026-12-12T18:12:38+00:00

To isolate the two controls,
run the package task in a disposable checkout.

```sh
# package/cargo-shadow/cli/mise.toml
mise run //package/cargo-shadow/cli:test:debug -- \
  a_git_that_outlives_its_bound_is_stopped_and_named \
  a_timeout_in_the_sequential_fallback_is_reported_not_skipped
```

The surrounding process matters.

- With a parent that collected adopted children during the test,
  both original controls and a broader selection of 73 tests passed on Kubernetes.
- With a parent that adopted children but waited for the test command to return before collecting orphans,
  both controls failed at `592a2f828c`.
  The parent observed two exited sleepers and four exited Git processes.
- On the same worker with the same delayed collection,
  both controls passed at `1dcdeadd4a`.
  The parent saw four exited Git processes and no sleeper.
  It collected the exited children before returning.
  Clippy passed.
- The separate descendant checks reported `this host cannot give it a delegated control group` in the pod.
  All four selected child and descendant checks passed with the workstation's delegated control groups.

## Verified workarounds

Use a parent that collects exited children throughout the Kubernetes job.
The worker ran the launcher as a child,
waited for any child,
reported how many children it adopted and returned the launcher's own exit status.
That keeps the whole job's process table usable.
It does not exercise delayed collection.

For a test whose subject is the timeout of a single program,
use `exec sleep 5` in place of `sleep 5`.
The shell becomes the program that times out.
This removes coverage of an additional child from that command.
Keep the separate descendant tests in `bounded_run_tests.rs`.

## What does not work

Running the unchanged test under a parent that collects children immediately hides the failure.
Counting zombies in the whole pod also cannot identify the affected group.
The comparison held back collection through the command's exit and checked the names of the adopted children.

## Upstream filing decision

The controlled change is to the project's test programs and worker.
The evidence does not identify a fault in Git,
the container runtime or the kernel.
Codex did not file an upstream report.
