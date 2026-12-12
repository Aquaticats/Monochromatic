# Git wrapper 0.6.1-alpha.71 names step `none` after the ZFS startup probe times out

## Symptom

Codex reproduced this in an encrypted disposable guest at 2026-12-12T09:29:27+00:00.
This report is unapproved.
The workstation checkout has not moved.

The journal of `reconcile-git-worktree-clone-mounts.service` contained
“carries the verdict `timed-out` and names the step `none`”.
The unit exited with status 2 and the worktree stayed unmounted.
A probe that failed a specific step can name that step.
A timeout can report progress without having any failed step.

## Root cause

The root sources live in
`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/`.
The worker's parent captured progress at the deadline.
See `the_mode_and_worker_that_run_the_probe_and_the_namespaces_they_scan/probe_mode.rs:281`.

```rust
// probe_mode.rs:281
            ProbeVerdict::TimedOut {
                in_flight: report.in_flight(),
                last_finished: report.last_finished(),
            }
```

In `the_root_start_probe/probe_report.rs:168`,
only a step with a failure supplies a verdict step.

```rust
// probe_report.rs:168
    pub fn named_step(self) -> Option<ProbeStep> {
        return match self {
            ProbeVerdict::Failed {
                step,
            } => Some(step),
            ProbeVerdict::Passed
            | ProbeVerdict::Blocked {
                ..
            }
            | ProbeVerdict::TimedOut {
                ..
            }
            | ProbeVerdict::Skipped {
                ..
            } => None,
        };
    }
```

In `the_root_start_probe/probe_record.rs:134`,
the writer therefore used `none` for that field while preserving progress separately.

```rust
// probe_record.rs:134
        lines.push(format!(
            "verdict-step {}",
            self.verdict
                .named_step()
                .map_or("none", |step| return step.name())
        ));
        lines.push(format!(
            "last-finished {}",
            self.report
                .last_finished()
                .map_or("none", |step| return step.name())
        ));
        lines.push(format!("in-flight {}", self.in_flight_word()));
```

The reader in `the_root_modes_that_attach_and_unmount_zfs_clones/sweep_probe_record.rs:171`
in release commit `237280af7b` looked up just the verdict step for every nonpassing record.

```rust
// sweep_probe_record.rs:171
    let step: String =
        line_of(record, "verdict-step").unwrap_or_else(|| return String::from("none"));
    return Err(ProbeRefusal::Blocked {
        path: path.to_path_buf(),
        verdict,
        step,
    });
```

The corrected reader in `sweep_probe_record.rs:167` at `4eeee2246d` keeps the refusal
and passes each piece of recorded progress to the message independently.

```rust
// sweep_probe_record.rs:172
        return Err(ProbeRefusal::TimedOut {
            path: path.to_path_buf(),
            in_flight: progress("in-flight"),
            last_finished: progress("last-finished"),
        });
```

## Verification

Use the package task from the repository root.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- a_timed_out_probe_reports_its_progress_and_still_blocks_the_sweep
```

The test in `c6200bd5fd` failed on the published wording and passed after `cb7224662d`.
The cases also cover a partial record at `279bc33e04`.

- An unattended boot reported `scan-after-holder` in progress after `scan-while-held`.
- Another reported `closing-scan` after `unmount`.
  Codex kept this record and mounted it read-only in a private mount namespace on that same boot.
  The published executable reproduced the journal's `none`.
  The executable from `4eeee2246d` said
  “the step in progress was `closing-scan` and the last completed step was `unmount`”.
  Both returned 2.
  The live probe result and the saved identity files matched their original hashes after both runs.
  The clone stayed unmounted.
- With either line absent,
  empty or set to `none`,
  the new test checks that no step name is invented.
  No timeout allows the sweep to attach a worktree.

## Verified workarounds

Read and save the result on the affected boot before another probe replaces it.

```sh
# /run/git-worktree-clone-mount-probe/result
grep -E '^(boot|time|verdict|verdict-step|in-flight|last-finished) ' /run/git-worktree-clone-mount-probe/result
journalctl --boot --unit=reconcile-git-worktree-clone-mounts.service --no-pager
```

## What does not work

`verdict-step none` alone does not identify a timeout.
A successful run also wrote that line.
The guest's retry passed the probe and then met a
[separate refusal about the device number](git-zfs-worktree-mount-refused-after-the-device-number-changes.md).
Fixing the message alone cannot restore a mount.

The reader belongs to this repository.
There is no upstream filing.
