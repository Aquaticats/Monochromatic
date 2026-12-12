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

The root sources live in `package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/`.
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

### Measure the directory reads on 2026-12-12T10:13:07+00:00

The disposable guest booted from a shared root with `virtiofsd --cache=never`.
Before the first mount table read,
the worker resolved each absolute `/proc/<pid>/task` path through that root.
It repeated the lookup for each thread's `ns/mnt` link and `root` directory.
This happens even though the files themselves are on procfs.

Codex collected kernel events in a private tracing instance,
following the worker from its fork through exit.
The control was `4edf28c304`.
The build at `d2fe36ef89` used the directory handle in
`scanning_other_mount_namespaces/visit_threads_from_an_open_proc_folder.rs`.
Each of the probe's passes opens the supplied procfs afresh.
The namespace and root reads in `mount_namespace_tasks.rs` start at that handle.
The returned thread paths still name the caller's directory.

- In the control,
  the shared filesystem answered 557 task folder lookups,
  569 namespace link lookups,
  569 thread root lookups and 37 table lookups.
- In the changed build,
  the only shared filesystem lookups for those paths were the 37 table lookups.
  The table counts in each run were 13 while the worker held the mount,
  12 after the holder exited and 12 at the closing scan.
- The sets of thread paths used for root and namespace reads agreed within each pass.
  The counts of live threads differed across runs.
  They were 190,
189 and 190 in the control and 183,
182 and 182 with the open directory.
  The trace reported no buffer overruns or dropped events.

With only process events traced,
the same executable run twice reached the deadline both times in the control
and passed both times with the open directory.
Worker lifetimes for these repeats ranged from 349,797 to 349,973 microseconds
and from 156,848 to 210,229 microseconds respectively.
Across four interleaved pairs with both orders represented,
the new worker ran for 0.343 to 0.441 times the observed lifetime of the control.
Each control timed out and each changed build passed.
These ratios compare against a worker stopped at the deadline.
They cannot predict how long the control would have taken to finish.
The identity records matched their saved hashes.

The earlier experiment in `dadafa8b6f` changed the worker's current directory.
The source guard `no_source_changes_the_process_directory` rejected that call.
The change was removed in `1930566c5a`.
The final traversal has no process directory change.
The fixture at `d2fe36ef89` checks both reads after the procfs name moves,
a fresh listing of its replacement and a long link target.

On a fresh boot without the tracer,
the guest imported the same offline image,
loaded the test key and ran `zfs-mount.service`.
The probe passed on the first try and reached `teardown`.
The distinct device mismatch still stopped reconciliation.
No test extended the deadline or rewrote an identity.
This measurement is specific to the guest's shared root.

### Check the published executable on 2026-12-12T10:33:19+00:00

Codex booted the published x86-64 `0.6.1-alpha.72` with different encrypted checkout images.
Each boot recorded a single passing probe before the first observation.
Both results reported `last-finished teardown` and `in-flight none`.
One checkout attached its worktree automatically.
The [different device number](git-zfs-worktree-mount-refused-after-the-device-number-changes.md)
stopped the other after the probe passed.

## Verified workarounds

Read and save the result on the affected boot before another probe replaces it.

```sh
# /run/git-worktree-clone-mount-probe/result
grep -E '^(boot|time|verdict|verdict-step|in-flight|last-finished) ' /run/git-worktree-clone-mount-probe/result
journalctl --boot --unit=reconcile-git-worktree-clone-mounts.service --no-pager
```

## Encrypted guest with the released wrapper at 2026-12-12T16:55:14+00:00

Codex saw `verdict timed-out` on two uninstrumented cold starts with `0.6.1-alpha.79`.
The reported steps were `move` and `closing-scan`.
On the first boot the encrypted checkout mounted but the worktree did not.
The readiness file was absent.
Starting the same unit again without changing the binary or the datasets restored the worktree.
That retry does not qualify unattended startup.

The guest used a virtiofs root and its own encrypted pool.
A scheduler trace of the worker reported 31% of its interval running.
Its other time included both runnable waits and blocked calls.
A separate system call trace counted 644 mount namespace links and 644 followed thread roots.
The worker opened 35 mount tables before it exited.
The root lookups took 16.5% of that traced interval.
Another instrumented boot counted 656 links and 656 root lookups,
30 mount tables and 22.4% in root lookups.
The trace included entry and exit for each counted lookup.
The worker reached the closing scan in both traces.
These fractions describe instrumented failures only.
They do not isolate the cause of the difference between boots.
The uninstrumented starts identify a real failure independent of the tracing.

A further trace that included a successful boot counted 643 thread roots and 39 mount tables.
The guest's `fuse_request_send` events showed 169 `FUSE_GETATTR` requests inside followed thread roots.
Opening the tables also caused 39 `FUSE_LOOKUP` and 39 `FUSE_GETATTR` requests.
The service was active,
the encrypted dataset IDs were unchanged and the control file checksums matched.
The `fuse_request_sent` event did not show those requests on this kernel.
One successful boot does not resolve the cold failures.

Keep the existing deadline and refusal controls.
Check whether reading roots only when selecting a mount table can preserve the reader order,
all namespace visits and the full holder checks.
Codex's verification remains unapproved.

## Probe controls at 2026-12-12T17:07:57+00:00

Commit `13607e87d8` measured three root reads for two namespaces with a readable first thread in each.
The same control requires three reads for the holder scan.
The revised probe at `f27b5c6865` needed two.
It deferred unknown roots,
tried a fallback when the preferred thread ended and refused a bad namespace link.
The plain reader kept reading from the original directory when its name was reused,
refused a final symlink and a directory and enforced the byte limit.
The Kubernetes job passed 57 focused tests,
176 broader checks and both Clippy configurations.
The selections overlap.
The release review returned a Sonnet quota message.
## Cold starts from identical encrypted images at 2026-12-12T17:29:48+00:00

Codex installed the same verified release on both ends of each request.
From a preserved disk image,
the guest booted with `0.6.1-alpha.79` traced,
`0.6.1-alpha.80` untraced,
`.79` untraced,
`.80` untraced and `.80` traced.
Each new boot ID reached an active service.
Dataset IDs and control file checksums matched throughout.
The release kept the 350 ms bound.
The old failures did not recur in these controls,
so the passes alone cannot establish a change in failure rate.

The traces recorded 1,581,325 and 1,629,052 entries with no CPU reporting drops or overruns.
The old worker read 643 namespace links and followed 643 thread roots.
The new worker read 601 namespace links and followed 37 thread roots.
The number of file server attribute requests inside those root checks fell from 169 to 34.
Thread populations differ across boots.

Both probes opened 39 mount tables.
The 37 tables of other processes caused 74 file server requests in the old probe and none in the revised one.
The revised probe opened those tables relative to the directory it already held.
The two opens of its own table still caused four requests in each boot.
This identifies the work avoided during the instrumented comparison.
It leaves the actual workstation boot and release qualification open.
Codex's checks are unapproved.

## What does not work

`verdict-step none` alone does not identify a timeout.
A successful run also wrote that line.
The guest's retry passed the probe and then met a
[separate refusal about the device number](git-zfs-worktree-mount-refused-after-the-device-number-changes.md).
Fixing the message alone cannot restore a mount.

The reader belongs to this repository.
There is no upstream filing.
