# An installed ZED link fails `doctor` in the Git wrapper `0.6.1-alpha.67`

Codex reproduced the installation finding on 2026-12-11T20:07:23-05:00
on Ubuntu `24.04.4` with Linux `6.8.0-136-generic` and OpenZFS `2.4.4-1`.
This is an unapproved project report for owner review.
It covers the installed files and the diagnostic.
A live ZED event was outside this check.

## Symptom

The migration rehearsal used the release build at `0dc12232f3`.
The guest had one root-owned program and a link under the name ZED invokes,
as required by [the package specification](../SPEC.md) and the
[decision about root modes][root-modes].
The ZFS section of `git monochromatic-git-policy-cli doctor` still reported this on standard error.

```text
# /root/step19-doctor-standard-error.txt in the disposable guest
zfs: handler-installation: finding: installation: /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets is not a regular file (a symbolic link)
```

## What to check

Run these read-only checks in the configured checkout.
Compare the resolved name with the root program and check the program's owner and mode.

```sh
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
event=history_event-mount_git_worktree_clone_datasets
readlink -- "/etc/zfs/zed.d/$event"
realpath --existing -- "/etc/zfs/zed.d/$event"
stat --format='%U %a %F %n' -- "/usr/libexec/monochromatic-git-policy-cli/$event"
git monochromatic-git-policy-cli doctor
```

The [installation steps][runbook] use root and mode `0755`.
An absolute link and a relative link can both resolve to the required program.
Keep one installed program.
Copying the binary to the event path leaves two copies that can diverge.
An older diagnostic needs the manual check even if it returns a pass.

## Cause and correction

At `792edaf9dd`, line 113 of `the_handler_paths_read.rs` sent the event name to the generic path check.
Line 80 of `one_look_at_a_path.rs` inspected the directory entry itself.
Lines 97 to 103 of that file classified a link as the wrong kind of entry.

```rust
// package/git-policy/cli/src/the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/the_handler_paths_read.rs
zedlet: the_path_facts(places.zedlet.as_path()),
```

```rust
// package/git-policy/cli/src/the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/one_look_at_a_path.rs
let facts: std::fs::Metadata = match std::fs::symlink_metadata(path) {
```

At `f12ce94c83`, line 114 of `the_handler_paths_read.rs` passes the program facts separately.
Lines 93 to 126 of `one_look_at_a_path.rs` require a link and resolve its target before using those facts.

```rust
// package/git-policy/cli/src/the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/one_look_at_a_path.rs
Ok(program) if program == expected => return executable.state.clone(),
```

The permission check at `handler_checks_installation.rs:82` now requires owner execute
and forbids group or other write.
Checking any execute bit would have accepted a program with mode `0071`.

```rust
// package/git-policy/cli/src/the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/handler_checks_installation.rs
if mode & EXECUTABLE_BIT == 0 || mode & GROUP_OR_OTHER_WRITE != 0 {
```

This reading concerns a link and its target at inspection time.
It cannot establish that ancestor permissions, versions or future event delivery are correct.

## Reproduction and verification

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- the_handler_paths_read handler_checks::tests
```

- At `792edaf9dd` the selection failed 4 of 37 checks.
  Both link forms, a regular copy and a program without owner execute distinguished the old behavior.
- With the repair, all 516 selected doctor checks passed.
  The focused run with the loop case passed all 37.
  Formatting and Clippy passed.
- On the same encrypted checkout, replacing the guest program with the corrected release build
  changed only `handler-installation` in the ZFS check outcomes, from a finding to a pass.
- In private mount namespaces the same binary passed the relative link.
  A different target, a copy, a dangling link and a missing entry each produced an installation finding.
  A loop returned `unknown`.
  Modes `0775`, `0757` and `0071` each produced a mode finding.

The wrapper owns the diagnostic.
There is no upstream ZED change to request.
The [guest record][guest] separates this check from the remaining migration work.

[root-modes]: ../../../../doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md
[runbook]: ../../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md
[guest]: zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md
