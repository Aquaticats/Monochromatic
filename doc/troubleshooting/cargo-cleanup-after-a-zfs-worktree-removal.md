# Cargo cleanup after a ZFS worktree removal

## When every dated nightly is kept

Run `cargo-shadow lean run --only toolchains --dry-run` in the checkout.
A missing path below a remembered mount can freeze all compiler retirement.
The same symptom can mean a pool is offline,
a key is unloaded or a mount failed.
Resolve those conditions first.

Cargo's `lean-mount-points` remembers mounts after their directories disappear.
A real pass forgets a remembered mount point that nothing on the computer can mount again,
so a removed worktree no longer keeps the nightlies.
The [package guide](../../package/cargo-shadow/cli/README.md#when-a-mount-point-is-forgotten) says which are kept and why.
The pass prints `mount record: kept <count> mount points that are not mounted` with the reason for each group.
`a question about what can be mounted got no answer` is followed by what failed:
`/etc/fstab`,
a systemd unit folder or `zfs list`.

The Git wrapper uses fresh names for managed ZFS clones.
A completed removal can leave the protected identity record in place.

## What a confirmed removal changes

The wrapper's receipt,
described here,
is now a second way to the same end.
It adds something only while one of the questions about what can be mounted gets no answer,
because it asks neither the unit folders nor `zfs list`.

Start with the report from `cargo-shadow lean run --only toolchains --dry-run`.
The count measures pin checks.
Several checks can come from one mount.
A dry run may remember a new mount but cannot retire one.

Cargo can recognize a new managed clone when it first sees the mount.
It writes the usual `mount <path>` line in `${XDG_STATE_HOME:-$HOME/.local/state}/cargo-shadow/lean-mount-points`.
An optional `# git-zfs-v1` comment on the next line records the boot,
the unique Linux mount numbers for the checkout and clone,
the creation digest and the exact pathname.
The older readers keep the ordinary line.

A fresh add records its completed binding beside the Git registration.
The Git wrapper publishes `<slot>.retired` in
`.git/monochromatic-git-policy-cli/worktree-clones/v1/` only after unforced destruction and settlement.
The same rule applies to a completed automatic removal and a normal `git worktree remove`.
The mount point,
its binding and the registration must all be gone.
A failure to publish the receipt leaves the mount protected.
Never recreate a missing receipt by hand.

A real Cargo pass compares the receipt with its own observation.
It requires the same boot and mounted checkout.
If the path is active again,
a declaration still names it,
or the checks are uncertain,
the pass keeps protection.
A replacement seen at that path invalidates the former observation.
A path without a receipt is judged by the rules for forgetting alone.
An older Cargo writer can discard the optional comment when it rewrites the file.
Keep the ordinary line in those cases and follow the manual checks below.

A dry run can print `mount record: would retire` when the receipt and every other check agree.
This means a real maintenance pass can stop protecting this particular mount.
It says nothing about which compiler that pass could remove.
An unreadable list of declared mounts prevents this prediction.

A successful update prints `mount record: retired` and the path.
The pass still uses the mount table it read at the start.
It can report blocked pin checks for the very path it just retired.
Run the dry check again in a new process.
The new pass reads the saved change,
so the same path should no longer block those checks.
The normal pin,
age and current-use rules still apply.

Codex saw this sequence on the workstation at 2026-12-15T03:22:42+00:00.
The scheduled Cargo shadow `0.1.5-alpha.53` retired only the completed Git layout worktree.
It kept the other 67 paths and one newly mounted worktree.
The same pass still reported 177 blocked checks and kept all eight dated nightlies.
Alpha.53 has no preview line.
Codex checked the preview in a later build against a private copy of the next real observation.
The run printed one candidate and changed no bytes.
A pass in a private Rustup home retired exactly that mount and the next pass reported no retirement.
This record cites no owner review of the diagnostic change.

If another pass is updating the record,
let it finish and run the check again while any new mount is still online.
The kernel releases the mount-record lock even after a process dies.
Do not unlink the lock file to clear a wait.

If Cargo cannot open or lock `lean-mount-points.lock`,
it reports that the update was skipped.
Existing lines stay protected but this pass cannot record a newly mounted filesystem.
Use the checkout account to inspect the state directory and lock file.
Check that the directory belongs to that account and the lock is a writable regular file.
After correcting any ownership or permission problem,
run a dry run while the mount is online and confirm the mount line was written.

A report naming an empty parent directory is a separate hold.
Keep a managed `.claude/worktrees` parent intact.
The ZFS handler records its identity.
Removing that directory to silence Cargo can prevent the next managed mount.
Check the exact blocker in the grouped report instead.

### Local OpenZFS rehearsal on December 15, 2026

Codex ran the two clients against OpenZFS 2.4.4 in an isolated local guest.
The previous Git service kept a new clone.
With the matching service a merge preserved the branch and removed the clone,
its snapshot and the checkout's origin snapshot.
The tests kept an older clone,
a changed creation record,
a personal lock,
a short lock,
a missing lock,
a shell inside the clone,
an ignored file,
a tracked edit and an untracked file.
A second ignored file written after the merge queued removal also survived.

Cargo's observation matched the receipt byte for byte.
The dry run preserved the file.
A real pass removed just that mount and its comment and left all 40 earlier entries unchanged.
A second pass left the same bytes.
Another test put a different filesystem at the old pathname and then took it offline.
The path stayed protected even with the earlier receipt present.

A dry run in a second mount namespace originally erased two live observations.
After the correction the isolated pass kept the same bytes and the original namespace retired its own completed clone.
A second landing of a previously refused clone left separate failed and completed queue records.
The doctor recognized the receipts alongside the live bindings.

A fixture build ledger in section `Local OpenZFS rehearsal on December 15, 2026` one removed worktree blocked three pin checks.
After confirmation a dry run found one old test compiler eligible.
Adding `rust-toolchain.toml` to the checkout reduced the eligible count to zero.
These compiler checks ran on a fixture and removed no installed compiler.
The [owner's decision](../decision/managed-zfs-removal-after-merge-and-cargo-mount-retirement.md) defines the scope.

## Verify any candidate separately

1.  Confirm the expected pool,
    checkout and clone parent by ID.
    Check that the pool is online and the key is available.
    Confirm the checkout mount and inspect the full directory path.
2.  Compare `git worktree list --porcelain`,
    live mounts,
    child datasets and `git monochromatic-git-policy-cli doctor`.
    Require evidence of the exact completed removal.
    An absent folder alone proves nothing.
    Keep all Git root records,
    live registrations and any pending requests.
3.  With the cleanup service idle,
    save a copy of the mount history and its metadata.
    Compare separate dry runs with the original state and a candidate that omits only the retired paths.
    Give each run a private `XDG_STATE_HOME` with its own `cargo-shadow` state directory.
    Check which compilers would become eligible,
    including the pins in the remaining worktrees.
4.  Recheck the saved digest,
    path ownership and mount state before replacing the record.
    Keep every other line.
    Resume the existing service and inspect its journal.
    To recover a deliberately reused path,
    merge the saved line with the latest mount history.
    Preserve any mounts learned in the meantime.

## Workstation check on December 14, 2026

Seven completed removals left 394 unreadable pin checks in a sweep of 29 checkouts.
The original state retained all 13 dated nightlies.
Removing those seven paths in a rehearsal left 69 mount entries and made five nightlies eligible.
All five were archived and compared with the originals before the service resumed.
The service retired the same five installations and reported 3.85 GiB.
The recovery archive is 2,717,174,351 bytes.
That figure is separate from the service's estimate of retired installations.

The private records,
two dry runs,
SHA-256 and recovery archive are in
`~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/ready/remembered/`.
Use `nightlies/archive.sha256` and `nightlies/relative-entries` to verify any recovery.
Extract to a private directory first and check for an existing installation before putting a version back.

## One later checkout on 2026-12-14

Codex reproduced the hold after the `chromapm-system-packages-1214` trial.
The wrapper removed its clone,
registration,
origin snapshot and staging claim.
The 29 original checkouts remained.
The ZFS report listed zero pending requests and retained the protected root record.

With 70 remembered mounts,
the control reported eight unreadable pin checks.
Omitting the one verified removal in a second private state directory cleared the hold.
Both dry runs kept all eight nightlies.
Codex saved the history,
removed that one entry and checked all 69 remaining entries byte for byte.
The enabled Cargo service resumed,
and a live dry run kept the same eight versions.
The private evidence and rollback instructions are under
`~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/chromapm-system-packages-1214/`.

## Two independent holds on 2026-12-14

Cargo shadow `0.1.5-alpha.52` reported the following hold.

```text
retirement frozen by 369 pin file(s) or ledger(s) this pass could not read
```

One path was the completed ZFS clone removal.
The other was an empty directory that Git's container tests left behind.

### Why the two checks matter

Cargo treats a remembered mount as uncertain even if nothing is mounted there now.
See `package/cargo-shadow/cli/src/lean_mounts/absence.rs:563-569`.

```rs
let line: Option<&Path> = readings.remembered.spellings().named_point(&folder);
if let Some(recorded_line) = line {
    return Absence::MaybeNotMounted {
        folder: recorded_line.to_path_buf(),
        why: WhyNotConfirmed::APassSawItMounted,
    };
}
```

An empty folder can also hide an unmounted filesystem.
See `package/cargo-shadow/cli/src/lean_mounts/absence.rs:611-616`.

```rs
if holds_nothing(&folder) {
    return Absence::MaybeNotMounted {
        folder,
        why: WhyNotConfirmed::TheFolderHoldsNothing,
    };
}
```

Codex ran the [private comparisons](#verify-any-candidate-separately) on all 29 checkouts.
With the empty test folder still present,
omitting just the retired clone in the private copy reduced 369 unreadable checks to 192.
With the folder gone,
the same comparison reduced 177 to zero.
Either change alone still froze retirement.
All four runs kept the same eight compilers.

### Recovery and verification

The former scratch folder was `package/git-policy/cli/node_modules/.monochromatic/git-policy`.
Codex confirmed it was an unused,
ignored directory owned by the current user,
empty and outside the mount list.
Codex removed only that directory.
Use this command only after the same checks and with the tests stopped.

```bash
rmdir -- package/git-policy/cli/node_modules/.monochromatic/git-policy
```

Keep any unproven directory.
A directory can return on the next run of an older test script.
The checkout in `9e75979fc9` instead gives each build a disposable directory beside the package logs.
See `package/git-policy/cli/bin/native-container-scratch.ts:48-51`.

```ts
return await mkdtempDisposable(join(
  base,
  prefix,
),);
```

Codex ran these checks after the fix.

```bash
mise run //package/git-policy/cli:test:unit -- bin/native-container-scratch.unit.test.ts
cargo-shadow lean run --only toolchains --dry-run
```

The overlapping runs left their shared log intact.
The live check read all pins and kept eight compilers.
The mounted checkout,
all 69 other mount records and the protected Git identity survived.
The service resumed.
The four dry runs and the original history are in `shadows-preserve-links-1214/mount-coverage/` under
`~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/`.

### Reading both holds in one pass

The source following Cargo shadow `0.1.5-alpha.52` reports up to eight folder and cause pairs.
The installed `alpha.52` reports the first detailed failure and a total.
The [package guide][pin-summary] shows the additional rows.

Codex ran the release and the candidate on private copies of the mount record.
The original history alone reproduced 177 checks at the removed clone.
An additional simulated missing mount in the private copy produced 120 more.
The candidate printed both counts.
The release printed only the first cause.
Both counted 297 checks and retained all eight compilers.
The second mount in that comparison differs from the original empty directory,
which had accounted for 192 checks.

The regression test also covers the original combination of a remembered mount and an empty folder.

```bash
cd package/cargo-shadow/cli
cargo nextest run --release --locked --offline --test lean one_pass_names_both_folders_that_block_pin_checks
```

The test keeps the registration evidence and the compiler.
The extra report grants no permission to forget mount history.

[pin-summary]: ../../package/cargo-shadow/cli/README.md

### Upstream filing decision

There is nothing to file upstream.
Both the producer and the consumer are in this repository.
The Git test change fixes the local layout while preserving the supported mount check.
There is no external maintainer to ask about contributions or willingness to fix the issue.
The working change and its regression test are here.
This record cites no owner review of these revisions.
