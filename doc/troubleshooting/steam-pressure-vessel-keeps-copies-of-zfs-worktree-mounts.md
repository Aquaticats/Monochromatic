# Steam's pressure-vessel 0.20261110.0 keeps a copy of every ZFS worktree mount, so git worktree remove keeps the clone while Steam runs

Unapproved and non-final:
written by a Pi run on 2026-12-18 from issue #6992,
against the wrapper on `main` at `119f37d12d9` with crate version `0.6.1-alpha.114`,
and pressure-vessel `0.20261110.0`.
The kernel propagation half was reproduced in a throwaway container;
the real-ZFS guest arms on `main` and the real-pool trial were read and not rerun.
No upstream report was filed.

## Symptom

With Steam running,
a clean managed ZFS worktree's `git worktree remove` can stand with its clone kept
while Steam's container lives.
On 2026-12-17 the holder was Steam's container process `pv-adverb`,
started at 19:33 local,
and root's holder scan could not read its mount namespace under the `zed` AppArmor profile.
The removal said:

```text
# issue #6992, comment of 2026-12-17
29 namespace read(s) were incomplete
```

The wider profile is recorded in [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md),
section "The holder scan reads other mount namespaces,
loaded 2026-12-17T20:50:14-05:00".
It let the scan finish and name holders,
but it did not move a copy the host's unmount could not reach.

The real-pool trial records what a private checkout did to an idle copy of a clone,
and to a copy with a file open:

```text
# doc/planning/cli-git-zfs-removal-under-a-shared-parent-real-pool-trial.md
host clone row: ... zfs private
host umount status=0 err=
standin copy rows after unmount:
339 338 0:62 / /root/trial/private/checkout/.claude/worktrees/slot ...
zfs destroy ... status=1 err=cannot destroy '...': dataset is busy
```

```text
# doc/planning/cli-git-zfs-removal-under-a-shared-parent-real-pool-trial.md
opened file through copy on fd 9: clone-root-file-shared
host umount status=32 err=umount: /root/trial/shared/checkout/.claude/worktrees/slot: target is busy.
```

Under a shared checkout with an idle copy,
the same trial shows the host unmount taking the stand-in's copy away
and `zfs destroy` answering zero.
The wrapper on `main` changes over an old private checkout to shared;
the rest of this record states the call chain and what a person sees.

## Root cause

### The container copies every mount under the home directory

pressure-vessel builds a bubblewrap command line,
exposes the home directory read-write into the container,
and executes bubblewrap,
which creates a new user and mount namespace.

The home export starts in [`pressure-vessel/wrap-home.c`][wrap-home-c],
lines 340 to 345:

```c
// pressure-vessel/wrap-home.c:340-345 at commit 71726863ae10e349d8b29775f978189b813eb126
      case PV_HOME_MODE_SHARED:
        pv_exports_expose_or_warn (exports, FLATPAK_FILESYSTEM_MODE_READ_WRITE,
                                   real_home);
```

[`pressure-vessel/wrap.c`][wrap-c-use-home] calls that function at lines 623 to 630,
appends the home arguments and exports to the bubblewrap command line at lines 855 to 867
([`wrap.c`][wrap-c-append]),
and replaces itself with bubblewrap at lines 1247 to 1249
([`wrap.c`][wrap-c-exec]):

```c
// pressure-vessel/wrap.c:1247-1249
  pv_bwrap_execve (final_argv,
                   (int *) inherit_fds->data, inherit_fds->len,
                   error);
```

[`pressure-vessel/flatpak-exports.c`][flatpak-exports-c] turns an exposed path into a bubblewrap bind mount at lines 542 to 549:

```c
// pressure-vessel/flatpak-exports.c:542-549
      else
        {
          g_debug ("\"%s\" is meant to be shared (ro or rw) with the container",
                   path);
          flatpak_bwrap_add_args (bwrap,
                                  (ep->mode == FLATPAK_FILESYSTEM_MODE_READ_ONLY) ? "--ro-bind" : "--bind",
                                  path, path, NULL);
        }
```

Bubblewrap creates its mount namespace with `CLONE_NEWNS` and,
for a non-root caller,
its user namespace with `CLONE_NEWUSER`
([`subprojects/bubblewrap/bubblewrap.c`][bubblewrap-clone],
lines 3057 to 3059):

```c
// subprojects/bubblewrap/bubblewrap.c:3057-3059
  clone_flags = SIGCHLD | CLONE_NEWNS;
  if (opt_unshare_user)
    clone_flags |= CLONE_NEWUSER;
```

It marks every inherited mount recursively slave before building the new root
([`bubblewrap.c`][bubblewrap-slave],
lines 3277 to 3281):

```c
// subprojects/bubblewrap/bubblewrap.c:3277-3281
  /* Mark everything as slave, so that we still
   * receive mounts from the real root, but don't
   * propagate mounts to the real root. */
  if (mount (NULL, "/", NULL, MS_SILENT | MS_SLAVE | MS_REC, NULL) < 0)
    die_with_mount_error ("Failed to make / slave");
```

Its binds are recursive with `MS_BIND | MS_REC`
([`bind-mount.c`][bind-mount-c],
lines 454 to 464):

```c
// subprojects/bubblewrap/bind-mount.c:454-464
  if (src_fd != -1)
    {
      cleanup_free char *src_proc = fd_to_proc_path (src_fd);

      if (mount (src_proc, dest_proc, NULL, MS_SILENT | MS_BIND | (recursive ? MS_REC : 0), NULL) != 0)
        {
```

The home bind carries the worktree mounts that stand beneath the home directory into that namespace.
The copy's propagation then decides whether the host's later unmount reaches it:
a mount copied from a shared parent is a slave of the host's peer group and follows the host's unmount,
while a mount copied from a private parent stays behind.
A file open through the copy keeps the host's unmount answering `EBUSY` in both states.
This is ordinary Linux mount propagation and bubblewrap's documented sandbox boundary,
not a pressure-vessel defect.

### The wrapper made the checkout private

The wrapper's own design record says why clones under the checkout stopped following the host.
`doc/planning/cli-git-zfs-removal-unmounts-at-the-slot-design.md`,
lines 16 to 38:

> The boot unit makes the checkout's mount private
> (`propagation_step.rs`,
> `propagation_calls.rs`).
> A removal moves the clone's mount to the staging folder under `~/.cache`
> because the design requires a descriptor unmount and took moving the clone off its slot as the way to
> keep it out of a path the account can change.
> ...
> The kernel refuses `move_mount` when the moved mount's parent is shared,
> so the checkout's mount must be private for the move to pass.
>
> Under a private parent a host unmount does not reach a copy that another mount namespace holds.

So each worktree clone mounted under that private checkout became a private copy in Steam's mount namespace.
The wrapper's unmount at the staging folder removed only its own copy,
and the clone's destroy met Steam's copy,
answering `dataset is busy`.
The mount's private bind is named as the cause at lines 73 to 77 of the same design:

> **A private bind whose unmount reaches no other namespace.**
> This is the property that causes the Steam conflict,
> so the new design gives it up on purpose.

Under the `zed` AppArmor profile the scan also could not read that namespace's disconnected paths,
so it reported the incomplete reads quoted in the symptom.
[The AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md) holds that widening and its measurements.

### What the wrapper on main does about it

The boot and sweep path makes a private checkout shared and proves the set on the same mount instance.
`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/propagation_step.rs`,
lines 156 to 176 and 200 to 225:

```rust
// package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/propagation_step.rs:156-166
    if before.propagation.carries_shared() {
        let record: PropagationRecord = an_answer(
            places,
            checkout.as_path(),
            &before,
            beneath,
            PropagationOutcome::AlreadyShared,
        );
        return finished(places, &record);
    }
    if !before.propagation.is_private() {
```

```rust
// package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/propagation_step.rs:200-225
    if let Err(failure) = calls.make_shared(opened) {
        ...
    }
    let after: DescriptorMount = match calls.mount_of(opened) {
        ...
    };
    let proved: bool = after.mount_id == before.mount_id
        && after.propagation.carries_shared()
        && after.peer_group.is_some();
```

`doctor` checks the live mount row and names the command that repairs a private checkout.
`package/git-policy/cli/src/the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/mount_checks.rs`,
lines 214 to 247:

```rust
// package/git-policy/cli/src/the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/mount_checks.rs:214-218, 242-247
    if row.optional_field(SHARED_FIELD_PREFIX).is_some() {
        return pass(format!(
            "the checkout's mount (id {}) is shared",
            row.mount_id
        ));
    }
    ...
    return finding(
        "propagation",
        format!(
            "the checkout's mount is not shared ({state}), and the route needs its unmount to reach the copies other namespaces hold; make it shared with `mount --make-shared {operand}` after the mount is made",
        ),
    );
```

The unmount turn reads the slot,
its topmost row and the mount table,
and unmounts at the slot through the parent descriptor,
so the checkout's shared parent carries the unmount to the following copies.
`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/unmount_turn.rs`,
lines 145 to 147,
159 to 165 and 209 to 224:

```rust
// package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/unmount_turn.rs:145-147
    if let Some(refusal) = the_preflight_before_the_first_mount_call(request) {
        return refusal;
    }
```

```rust
// package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/unmount_turn.rs:209-224
    match request.calls.unmount_at_slot(&parent, request.slot) {
        Ok(()) => {}
        Err(refusal) if refusal.errno == libc::EBUSY => {
            if let Some(preflight) = request.preflight {
                let at: TheSlotTheBindIsAbout<'_> = the_slot_the_bind_is_about(request);
                preflight.after_a_busy_unmount(&at);
            }
            return UnmountOutcome::Reattached {
```

Before its first mount call the root handler scans every holder namespace and files the scan beside the receipt.
For an ordinary removal the scan that stops the removal names only holders whose tasks use the clone;
a holder that only keeps a mount copy does not stop it.
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holders_before_the_first_mount_call.rs`,
lines 254 to 278:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holders_before_the_first_mount_call.rs:254-278
        let stopped: HolderScan = holders_that_stop_an_ordinary_removal(
            remaining,
            self.proc_root.as_path(),
            self.namespaces,
        );
        // The scan filed under an ordinary removal's nonce names only the holders that stop it.
        // A holder whose tasks are not shown to use the clone does not stop it,
        // whether it only keeps a copy or its namespace could not be read,
        // so the scan the wrapper verifies before each delete must not name that holder.
        if stopped.holders.len() != scan.holders.len()
            && let Err(error) = self.scan_file.publish_the_scan_file(&stopped)
        {
            return Some(refused(
                ForcedRefusal::Blind {
                    reads: vec![format!(
                        "the holder scan's own text could not be published beside the receipt: {error:?}"
                    )],
                },
                at.slot_path,
            ));
        }
        if stopped.holders.is_empty() {
            return None;
        }
        return the_mounts_the_preflight_still_sees(&stopped, at, self.proc_root.as_path());
```

The same file's `holders_that_stop_an_ordinary_removal` at lines 106 to 115
tests each holder with `holder_uses_the_clone`,
Its doc at
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/holders_that_use_the_clone.rs:23-35`
names the distinction:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/holders_that_use_the_clone.rs:23-35
/// What:
///  Classify each holder namespace:
///  one whose task is shown to use the clone
///  (working directory,
///  root,
///  open file,
///  running program or mapping under a mount) names the holder namespace;
///  one whose tasks show none is mount-only.
/// Why:
///  A program that holds only a copy of the mount (Steam's container) and one
///  that uses a file in the clone are told apart by the same per-task reads the forced act uses.
```

A holder that only has the mount leaves the plan's head `owed`.
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_completion_holder_scan.rs`,
lines 121 to 133:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_completion_holder_scan.rs:121-133
    let incomplete: usize = scan.incomplete_reads();
    let lines: Vec<String> = the_holder_lines(&scan);
    if lines.is_empty() {
        return Ok(HoldersAfterTheUnmount::Clear {
            incomplete,
        });
    }
    let using: Vec<String> = input.holders.holders_that_use_the_clone(&scan)?;
    if scan.own_mounts.is_empty() && using.is_empty() {
        return Ok(HoldersAfterTheUnmount::MountOnly {
            lines,
            incomplete,
        });
    }
```

`removal_completion_head_present.rs:191-202` hands that answer to `owe_the_destruction`,
which publishes the plan with head `owed`,
marks the clone's owed property,
settles the Git registration,
removes the folder and Git entry while keeping the plan,
and prints what it waits for.
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_completion_owe.rs`,
lines 61 to 90:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_completion_owe.rs:61-90
    publish_the_plan(
        &folder,
        &plan,
        input.entry.slot,
        WhatBecameOfTheClone::Standing,
    )?;
    if let Err(error) = input
        .head
        .mark_destruction_owed(plan.facts.clone_dataset.as_str(), plan.facts.run.as_str())
    {
        return Err(RemovalStop::TheOwedPropertyCouldNotBeWritten(
            plan.facts.clone_dataset.clone(),
            format!("{error}"),
        ));
    }
    let settle = settle_the_registration_of_an_owed_clone(input, &plan)?;
    let records = remove_the_binding_and_inventories_keeping_the_plan(
        input.entry.common_dir,
        input.entry.slot,
        &plan,
    )?;
    let said = if holder_lines.is_empty() {
        String::from(
            "the space of this clone is freed later, once no process holds a copy of its mount; it waits for no holder the scan reads",
        )
    } else {
        format!(
            "the space of this clone is freed later, once no process holds a copy of its mount; it waits for: {}",
            holder_lines.join("; ")
        )
    };
```

The automatic retry runs from the commit service and from later wrapper commands.
The service calls `finish_the_removal_plans_live_and_watch`
(`package/git-policy/cli/src/the_background_commit_helper/after_commit_work_of_the_service/service_work_worktree_upkeep.rs:441-447`),
which watches the recorded holders by pidfd and starts the finish pass when the last one ends;
a later wrapper command calls `finish_the_removal_plans_live`
(`package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/wrapped_command_notices_snapshots_and_manual_push.rs:254-259`).
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/finishing_a_zfs_clone_removal/the_live_pass.rs:52-75`:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/finishing_a_zfs_clone_removal/the_live_pass.rs:52-75
pub fn finish_the_removal_plans_live(common_dir: &Path) -> Vec<String> {
    return finish_the_removal_plans_over(&TheLivePassOneCommandRuns {
        common_dir,
        reader: &TheLiveDatasetReader,
        watch_owed: false,
    });
}
...
pub fn finish_the_removal_plans_live_and_watch(common_dir: &Path) -> Vec<String> {
    return finish_the_removal_plans_over(&TheLivePassOneCommandRuns {
        common_dir,
        reader: &TheLiveDatasetReader,
        watch_owed: true,
    });
}
```

`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/finishing_a_zfs_clone_removal/destroying_an_owed_clone.rs:63-84`
opens the pidfds,
waits for every holder to end,
forgets the watch and runs the finish pass;
its destroy path returns `OwedDestruction::StillBusy` at lines 130 and 142
when the pool still answers `dataset is busy`,
so the plan stays until a later wake takes it.

A holder that uses the clone still cancels an ordinary removal,
and a later automatic removal is skipped while its recorded holders run.
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/held_worktree_record.rs:9-12`:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/held_worktree_record.rs:9-12
//!  An automatic removal that a holder stopped must not be tried again by every command,
//!  and it is tried again once every process that held it,
//!  by process number and start,
//!  is gone.
```

`package/git-policy/cli/src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_removal_held_worktrees.rs:213-220`
hands a worktree whose recorded holders are gone back to the commit service
and queues nothing while one still runs.

### What the wrapper names

A holder line names the namespace,
the mount point and mount number,
the task path the scan read it through,
and the process's program,
process number and start time.
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holder_words_a_report_prints.rs`,
lines 159 to 173 and 338 to 351:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holder_words_a_report_prints.rs:159-173
    let process_words: String = match the_start_of_a_process(process_number, proc_root) {
        ProcessStart::Running {
            started_at_ms,
            ..
        } => format!(
            "process {process_number} ({shown_program}), which has run since {}",
            format_iso_milliseconds(started_at_ms as i64)
        ),
        ProcessStart::Missing => format!(
            "process {process_number} ({shown_program}), which has ended since the scan, so its start time is unknown"
        ),
        ProcessStart::Unknown(reason) => format!(
            "process {process_number} ({shown_program}), whose start time is unknown ({reason})"
        ),
    };
```

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holder_words_a_report_prints.rs:338-351
pub(crate) fn the_holder_line_for_a_report(
    namespace: &str,
    task: &Path,
    mount_id: u64,
    mount_point: &Path,
    proc_root: &Path,
) -> String {
    let process_words: String = the_process_words_for_a_scan_task(task, proc_root);
    return format!(
        "namespace {namespace} holds it at {} (mount {mount_id}, read through task {}): {process_words}",
        escape_path(mount_point),
        escape_path(task)
    );
}
```

The scan before the first mount call files the holders it names;
for a used holder that stops an ordinary removal,
the refusal names the process before anything is unmounted.
When the unmount answers `EBUSY`,
a fresh scan adds every process of the handler's own mount namespace
whose working directory,
root,
program,
open file,
mapping or thread working directory lies under the clone.
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holders_after_a_busy_unmount.rs:65-94`
installs that scan.
A mount-only holder is not the one that stops an ordinary removal;
its line appears in the owed removal's `waits for:` line and in `doctor`,
which reads the same scan and lists owed plans.
`doctor`'s holder reading is in
`package/git-policy/cli/src/the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/clone_facts_gathering_holders.rs`.

## Verification

### Versions under test

- Wrapper:
  crate `0.6.1-alpha.114`,
  `package/git-policy/cli/Cargo.toml:3`.
- Steam runtime:
  pressure-vessel `0.20261110.0`,
  read from `VERSIONS.txt` under `~/.local/share/Steam/steamapps/common/SteamLinuxRuntime_soldier`
  and `~/.local/share/Steam/steamapps/common/SteamLinuxRuntime_4`.
- Upstream source:
  `steam-runtime-tools` tag `v0.20261110.0`,
  commit `71726863ae10e349d8b29775f978189b813eb126`,
  with bubblewrap `0.13.1` in its `subprojects/bubblewrap` tree.
  The blob in the GitHub mirror cited here matched the upstream clone byte for byte.
- Kernel:
  `7.3.8-1-cachyos`;
  util-linux `2.42.4` in the container.

### Harness in a throwaway container

The container harness models pressure-vessel's namespace shape with `unshare --user --map-root-user --mount`.
It uses `tmpfs` and bind mounts,
changes no host mount,
and mounts only inside a private namespace.
Run it as a file named `probe-pressure-vessel-mount-propagation.sh` inside a bounded container with util-linux:

```sh
# shell: run probe.sh inside a bounded container
podman run --rm --interactive --name pvprobe --cpus=1 --memory=512m \
  --pids-limit=128 --network=none <image> \
  unshare --user --map-root-user --mount --propagation private sh -s < probe.sh
```

```sh
#!/bin/sh
# probe-pressure-vessel-mount-propagation.sh
# Run inside a throwaway container. Models pressure-vessel's mount namespace with
# unshare --user --map-root-user --mount, as its bundled bubblewrap creates one.
set -eu
base=/run/pv-probe
mkdir -p "$base/source"
printf 'payload\n' > "$base/source/file.txt"

wait_for_copy() {
  pid=$1
  slot=$2
  tries=0
  until grep -F " $slot " "/proc/$pid/mountinfo" >/dev/null 2>&1; do
    tries=$((tries + 1))
    if [ "$tries" -ge 100 ]; then
      echo "stand-in never copied $slot"
      exit 1
    fi
    sleep 0.05
  done
}

has_copy() {
  pid=$1
  slot=$2
  if grep -F " $slot " "/proc/$pid/mountinfo" >/dev/null 2>&1; then
    echo yes
  else
    echo no
  fi
}

stop() {
  pid=$1
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
}

shared_parent=$base/shared-parent
mkdir -p "$shared_parent"
mount -t tmpfs tmpfs "$shared_parent"
mount --make-shared "$shared_parent"
slot=$shared_parent/slot
mkdir -p "$slot"
mount --bind "$base/source" "$slot"
echo "case=shared idle parent_propagation=$(findmnt --noheadings --output PROPAGATION --target "$slot")"
unshare --user --map-root-user --mount --propagation slave sh -c 'exec sleep 120' &
pid=$!
wait_for_copy "$pid" "$slot"
echo "standin_before=$(has_copy "$pid" "$slot")"
if umount "$slot" 2>"$base/shared-idle.err"; then u=0; else u=$?; fi
echo "host_umount=$u err=$(cat "$base/shared-idle.err")"
echo "standin_after=$(has_copy "$pid" "$slot")"
stop "$pid"

private_parent=$base/private-parent
mkdir -p "$private_parent"
mount -t tmpfs tmpfs "$private_parent"
mount --make-private "$private_parent"
slot=$private_parent/slot
mkdir -p "$slot"
mount --bind "$base/source" "$slot"
echo "case=private idle parent_propagation=$(findmnt --noheadings --output PROPAGATION --target "$slot")"
unshare --user --map-root-user --mount --propagation slave sh -c 'exec sleep 120' &
pid=$!
wait_for_copy "$pid" "$slot"
echo "standin_before=$(has_copy "$pid" "$slot")"
if umount "$slot" 2>"$base/private-idle.err"; then u=0; else u=$?; fi
echo "host_umount=$u err=$(cat "$base/private-idle.err")"
echo "standin_after=$(has_copy "$pid" "$slot")"
stop "$pid"

open_parent=$base/open-parent
mkdir -p "$open_parent"
mount -t tmpfs tmpfs "$open_parent"
mount --make-shared "$open_parent"
slot=$open_parent/slot
mkdir -p "$slot"
mount --bind "$base/source" "$slot"
echo "case=shared open parent_propagation=$(findmnt --noheadings --output PROPAGATION --target "$slot")"
unshare --user --map-root-user --mount --propagation slave sh -c 'exec sleep 120' &
pid=$!
wait_for_copy "$pid" "$slot"
exec 9<"/proc/$pid/root$slot/file.txt"
if umount "$slot" 2>"$base/open.err"; then u=0; else u=$?; fi
echo "host_umount_with_open_file=$u err=$(cat "$base/open.err")"
echo "standin_after_busy=$(has_copy "$pid" "$slot")"
exec 9<&-
if umount "$slot" 2>"$base/open-after-close.err"; then u=0; else u=$?; fi
echo "host_umount_after_close=$u err=$(cat "$base/open-after-close.err")"
echo "standin_after_close=$(has_copy "$pid" "$slot")"
stop "$pid"

detached_parent=$base/detached-parent
mkdir -p "$detached_parent"
mount -t tmpfs tmpfs "$detached_parent"
mount --make-shared "$detached_parent"
slot=$detached_parent/slot
mkdir -p "$slot"
mount --bind "$base/source" "$slot"
echo "case=shared detached parent_propagation=$(findmnt --noheadings --output PROPAGATION --target "$slot")"
unshare --user --map-root-user --mount --propagation private sh -c 'mount --make-rprivate / && exec sleep 120' &
pid=$!
wait_for_copy "$pid" "$slot"
if umount "$slot" 2>"$base/detached.err"; then u=0; else u=$?; fi
echo "host_umount=$u err=$(cat "$base/detached.err")"
echo "standin_after_detached=$(has_copy "$pid" "$slot")"
stop "$pid"

echo probe=done
```

Output of that run:

```text
# probe output in the package's native test base image, 2026-12-18
case=shared idle parent_propagation=shared
standin_before=yes
host_umount=0 err=
standin_after=no
case=private idle parent_propagation=private
standin_before=yes
host_umount=0 err=
standin_after=yes
case=shared open parent_propagation=shared
host_umount_with_open_file=32 err=umount: /run/pv-probe/open-parent/slot: target is busy.
standin_after_busy=yes
host_umount_after_close=0 err=
standin_after_close=no
case=shared detached parent_propagation=shared
host_umount=0 err=
standin_after_detached=yes
probe=done
```

### Patterns that work and patterns that fail

Works cleanly:

- A following copy under a shared parent:
  the host's unmount removes it (`standin_after=no`),
  which is the state `main` gives a new checkout.
- A file open through a following copy:
  the unmount answers `EBUSY` (`host_umount_with_open_file=32`),
  and after the descriptor closes the next unmount takes the copy (`standin_after_close=no`).
- The same shared parent after an old private checkout is made shared,
  which the real-pool trial measured and the propagation step does.

Fails or stands:

- An idle following copy under a private parent:
  the host unmount succeeds and the copy stays (`standin_after=yes`),
  so a real pool refuses the destroy with `dataset is busy`.
- A copy in a namespace made private on purpose:
  the copy stays even under a shared parent (`standin_after_detached=yes`),
  which is the mount-only holder the owed-destruction path records for later.
- A file open through the copy keeps the unmount refused until it closes,
  in either parent state.

The real-ZFS guest arms that exercise the wrapper's full path are on `main`:
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_slot_unmount_guest_tests.rs`
covers empty,
idle follower,
open file,
old private checkout,
old private checkout after the runbook command,
and retry after a cut;
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_grammar_commands_guest_tests.rs`
builds a Steam stand-in with `unshare --user --map-root-user --mount --propagation private`,
and checks the owed plan,
its `freed later` line,
the refused cancel,
and destruction after the stand-in ends.
Those arms were read,
not rerun here.
The real-pool trial,
`doc/planning/cli-git-zfs-removal-under-a-shared-parent-real-pool-trial.md`,
records the ZFS measurements.

## Verified workarounds

The wrapper on `main` contains the repair:

- Keep the checkout shared.
  An old private checkout changes over on the next root run or boot through `propagation_step.rs:156-176, 200-225`.
  The one runbook command for an administrator is `mount --make-rshared <checkout>`,
  and `doctor` prints `mount --make-shared <operand>` after the mount is made.
  Tradeoff:
  a clone mounted while Steam or another program runs also propagates
  into that program's container and is readable during the program's life,
  and its copy goes when that clone is unmounted.
  A program whose namespace was made private on purpose keeps its copy.
  A root copy older than `0.6.1-alpha.110` must be replaced first,
  because it makes the checkout private again on every root run and boot
  (`mount_checks.rs:226-236` names that root copy in `doctor`).

- Let a mount-only holder owe the destroy.
  The owner's answer of 2026-12-16,
  quoted in `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:61-81`:

  > Asked whether a removal goes through
  > when the holder only has a copy of the mount and is not using a file in it,
  > the owner picked "Remove now,
  > free space later (Recommended)".
  > The option's text,
  > quoted:
  > "The folder and Git's entry disappear at once.
  > The ZFS clone stays unmounted and noted down,
  > and the commit service deletes it once the last copy is gone,
  > for example when you close Steam,
  > or at a later command after a restart.
  > It applies to every program that only holds a copy (Steam,
  > containers),
  > not to one with a file open or a shell in the worktree:
  > there it still cancels as today."
  > What it gives up,
  > as the question said:
  > the space stays used until then,
  > and such a removal cannot be cancelled afterwards.

  On `main` this path is `removal_completion_owe.rs:61-90`:
  the folder and Git entry go,
  the plan with head `owed` stays under the clone's GUID,
  and the line names the holder it waits for.
  The commit service watches by pidfd and destroys the clone when the last copy ends,
  and a later command takes the plan up when the service is gone
  (`the_live_pass.rs:52-75`,
  `destroying_an_owed_clone.rs:63-84`).
  Tradeoff:
  the space is held until then,
  and `cancel-worktree-removal` refuses that plan:
  `cancel_refusal.rs:372` says "the removal of `{slot}` cannot be cancelled:
  `{clone}` is unmounted and its destruction is owed until no process holds a copy of its mount."

- For a holder that uses the clone,
  close the file or leave the worktree and run the removal again.
  The attempt records the holders in `held-worktrees/<slot>.held`;
  an automatic removal skips while they run,
  and a later command retries once every recorded holder is gone
  (`worktree_removal_held_worktrees.rs:213-220`).

The project's owner also answered the side effect on enclosed agent runs on 2026-12-16
(`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:9-33`):

> Protection:
> prefer allow when something useful has to be blocked too.

The coordinating session read that as the launcher closing nothing to a run
until both side effects were gone inside the enclosure.
The wrapper's removal of a holder copy and the `gh` login repair are on `main`,
and the launcher encloses runs again
(`package/pi-shared/subagent-driver/README.md:2260-2280`).

The sibling records are:

- [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md)
  for the `zed` rules that let the scan read another mount namespace;
- [the cargo package cache record](cargo-package-cache-lock-is-taken-by-every-lint-through-fetch-rust-dependencies.md)
  for `cargo-shadow` keeping inherited mount propagation so a Cargo namespace copies a clone only as a slave;
- [the Podman pause-process record](podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md)
  for the same copy-holder shape seen with rootless Podman;
  its private-checkout explanation predates the shared-propagation reversal on `main`.

## What does not work

- Widening AppArmor alone:
  it lets the scan read the holder and name it,
  but a copy under a private checkout still stays after the host unmount.
  The AppArmor record holds that widening.
- Keeping the checkout private or moving the clone to a staging folder under a private bind:
  that is the setting that made the copy private in the first place.
  `doc/planning/cli-git-zfs-removal-unmounts-at-the-slot-design.md:73-77` gives it up on purpose.
- Running the same removal again while the holder copy stands:
  the destroy still meets the same copy,
  and an owed plan waits for the last copy to end.
- `cancel-worktree-removal` for an owed plan:
  the command refuses with the sentence quoted in "Verified workarounds".
- Killing Steam or its container,
  or forcing the removal with `--force --force`:
  not done by this run and not needed for a mount-only holder.
  The owner's no-force answer above covers the mount-only holder;
  a run never touches a running Steam.

## Upstream filing decision

No report,
comment or patch is filed.
`.out-of-scope/` holds no entry for pressure-vessel or Steam,
so the decision rests on the six constraints.
The draft under "Draft issue,
do not file as-is" is kept as an auditable record and marked "do not file as-is".

### Duplicate and work-in-progress searches

On 2026-12-18,
the searches and their results:

- GitLab `steamrt/steam-runtime-tools` issues with `search=mount namespace`
  and `search=shared mount`:
  no results;
  open issues with `search=pressure-vessel`:
  no results.
- GitHub `ValveSoftware/steam-runtime` issues with
  `pressure-vessel mount namespace worktree` and `shared mount unmount pressure-vessel`,
  in open and closed state:
  no matching issue.
  A broader `pressure-vessel mount namespace` listing returned unrelated issues such as #876,
  #766,
  #780 and #552,
  none about a worktree mount or its host removal.
- GitHub `ValveSoftware/steam-runtime` pull requests with `pressure-vessel mount propagation`,
  open and closed:
  no matching pull request.
- GitLab open merge requests with `search=pressure-vessel mount`:
  no results.
- `CONTRIBUTING.md` in `steam-runtime-tools` says bug reports go to
  `ValveSoftware/steam-runtime` on GitHub and that the GitLab installation
  is not set up to receive third-party merge requests.

### The six constraints

1. Is it really upstream's fault?
   No.
   Bubblewrap creates a mount namespace and marks inherited mounts slave;
   pressure-vessel exposes the home directory read-write.
   Both are documented Linux sandbox behavior.
   The failure came from this repository's private checkout and private bind,
   so this is a wrapper-side cause,
   not a pressure-vessel defect.
2. Can upstream fix it?
   Not needed for this failure.
   The wrapper-side fix on `main` changes the checkout to shared and unmounts at the slot.
3. Are they supporting this use case?
   pressure-vessel intentionally shares `$HOME` and `/home` read-write;
   nothing in the source or docs states that a host's private mount must be
   removable through the container without the wrapper's propagation setting.
4. Would the repo welcome our contribution?
   `CONTRIBUTING.md` asks for issue reports at `ValveSoftware/steam-runtime`
   and states the GitLab installation accepts no third-party merge requests.
   No ban on an issue report was found,
   but no upstream change is proposed.
5. Will they likely fix it?
   No defect or proposed change was found in the tracker;
   a request to change the wrapper's private-checkout choice is not upstream's.
6. Have we prototyped a minimal fix compatible with their architecture?
   No upstream prototype was made;
   the minimal fix is in this repository's wrapper and already landed on `main`.
   The fail at constraint 1 means the auto-prototype gate does not fire.

None of the six is satisfied for an upstream filing.
The risk to the poster if someone filed anyway:
the poster's account would be visible to the project's maintainers and trackers,
and repositories with trust or blocklist systems can record a filing;
the poster decides,
and this record makes no recommendation.

### Readiness check

Not run for filing because constraint 1 fails.
Checked and recorded in this record:
source trace,
tracker duplicate and in-progress searches,
and the contribution policy.
Not run:
another pressure-vessel release line,
issue-template fit,
a clean-runner reproduction repository,
and a prototype in upstream's tree.

### Draft issue, do not file as-is

~~~md
# pressure-vessel's home exports copy a host worktree mount, and a private host parent hides it from the host's unmount

labels: pressure-vessel

pressure-vessel 0.20261110.0 runs bubblewrap, which creates a new mount namespace
and marks inherited mounts recursively slave. With `PV_HOME_MODE_SHARED`,
`pressure-vessel/wrap-home.c` exposes the home directory read-write and
`flatpak-exports.c` turns it into a recursive `--bind`.
A host mount under `$HOME` is therefore copied into the container's namespace.

When the host mount's parent is private, the copy stays after the host unmounts,
and a ZFS destroy on the host answers `dataset is busy`.
When the parent is shared, the slave copy follows the host's unmount.
Measured in a container with the same namespace shape:

```text
case=shared idle parent_propagation=shared
host_umount=0 err=
standin_after=no
case=private idle parent_propagation=private
host_umount=0 err=
standin_after=yes
```

Source trace at commit 71726863ae10e349d8b29775f978189b813eb126:
`pressure-vessel/wrap-home.c` lines 340-345,
`pressure-vessel/wrap.c` lines 623-630, 855-867 and 1247-1249,
`pressure-vessel/flatpak-exports.c` lines 542-549,
`subprojects/bubblewrap/bubblewrap.c` lines 3057-3059 and 3277-3281,
and `subprojects/bubblewrap/bind-mount.c` lines 454-464.

Suggested fix: not in pressure-vessel.
The consumer changed its host checkout mount to shared so the slave copy follows
the host's unmount, and unmounts at the slot instead of a private staging bind.
~~~

## Related records

- Decision:
  `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
  note of 2026-12-16 for issue #6992.
- Planning:
  `doc/planning/cli-git-zfs-removal-unmounts-at-the-slot-design.md`;
  `doc/planning/cli-git-zfs-removal-under-a-shared-parent-real-pool-trial.md`.
- Troubleshooting:
  [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md);
  [the cargo package cache record](cargo-package-cache-lock-is-taken-by-every-lint-through-fetch-rust-dependencies.md);
  [the Podman pause-process record](podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md).

[wrap-home-c]: https://github.com/aphrody-labs/steam-runtime-tools/blob/71726863ae10e349d8b29775f978189b813eb126/pressure-vessel/wrap-home.c#L340-L345
[wrap-c-use-home]: https://github.com/aphrody-labs/steam-runtime-tools/blob/71726863ae10e349d8b29775f978189b813eb126/pressure-vessel/wrap.c#L623-L630
[wrap-c-append]: https://github.com/aphrody-labs/steam-runtime-tools/blob/71726863ae10e349d8b29775f978189b813eb126/pressure-vessel/wrap.c#L855-L867
[wrap-c-exec]: https://github.com/aphrody-labs/steam-runtime-tools/blob/71726863ae10e349d8b29775f978189b813eb126/pressure-vessel/wrap.c#L1247-L1249
[flatpak-exports-c]: https://github.com/aphrody-labs/steam-runtime-tools/blob/71726863ae10e349d8b29775f978189b813eb126/pressure-vessel/flatpak-exports.c#L542-L549
[bubblewrap-clone]: https://github.com/aphrody-labs/steam-runtime-tools/blob/71726863ae10e349d8b29775f978189b813eb126/subprojects/bubblewrap/bubblewrap.c#L3057-L3059
[bubblewrap-slave]: https://github.com/aphrody-labs/steam-runtime-tools/blob/71726863ae10e349d8b29775f978189b813eb126/subprojects/bubblewrap/bubblewrap.c#L3277-L3281
[bind-mount-c]: https://github.com/aphrody-labs/steam-runtime-tools/blob/71726863ae10e349d8b29775f978189b813eb126/subprojects/bubblewrap/bind-mount.c#L454-L464
