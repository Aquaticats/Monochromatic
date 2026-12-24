# Git wrapper 0.6.1-alpha.86 repeats cleanup when the first holder records must stay

Codex recorded the failure on 2026-12-13T02:30:02+00:00.
This is an unapproved investigation of issue 6923.
The owner decides release qualification.
The Rust excerpts use paths relative to `clearing_the_locks_left_by_processes_that_have_ended`.
That folder lives in `package/git-policy/cli/src/waiting_your_turn_to_change_git_files/`.

## Symptom

`git status --short --untracked-files=no` succeeds without a warning.
In a directory full of holder records,
every call can leave another file under `.git/cli-git-lock-holders`.
On the ZFS checkout Codex counted 2,442,033 regular files there at 2026-12-13T02:26:05+00:00.
Two inspections found the same first 512 names.
Every record in that group named another machine.
The boot IDs also differed.
The difference in machine identity prevents a local process lookup from proving that the holder ended.

The first report measured a full listing on an older release.
On `.86`,
a system call trace of `status` showed two directory reads for holder records,
one directory open,
one record creation and 512 record reads.
No record was removed.
Neither `git --version` nor `git rev-parse HEAD` listed this folder.
None of the commands listed `.git/rr-cache`.
An explicit directory scan registered a read for each directory in the same trace check.

## Root cause

At `5a2e8395b0`,
`abandoned_locks.rs:317` and `:348` shared a single reading between the lock check and cleanup.

```rust
// abandoned_locks.rs
let records: RecordedHolders = RecordedHolders::read(common_dir.as_path());
// The lock checks ran here.
records.sweep(standing_lock_pids(outcome.standing.as_slice()).as_slice());
```

`lock_holder_record_reads.rs:136` and `:142` began every reading at the first entry.

```rust
// lock_holder_record_reads.rs
let Ok(entries) = std::fs::read_dir(folder.as_path()) else {
    return Vec::new();
};
// The first bounded group of names.
for entry in entries.flatten().take(MOST_ENTRIES_READ) {
```

The skip at `lock_holder_record_reads.rs:294` to `:296` protects records the pass cannot discard.

```rust
// lock_holder_record_reads.rs
if pids_in_use.contains(pid)
    || holder_state(Some(&(*pid, identity.clone()))) != HolderState::Gone
{
```

The original estimate assumed that removing finished records would expose later names.
That assumption fails when the first group must stay.
Cleanup can then miss an ended local process indefinitely.
The measured count does not tell us how many records can be removed or how they got there.

## Verification

Run from the repository root with the control introduced at `faff47d9f5`.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- \
  the_pass_after_a_full_reading_of_retained_records_reaches_a_finished_holder
```

The original implementation failed with `the retained records must not hide the finished holder`.
The same test passed at `16024d92ff`.
The control uses the current process to keep the first group alive and reaps a real helper for the last record.

For the released executable Codex also used separate disposable repositories.
A successful `status` supplied a record.
After confirming every PID in it had gone,
Codex made copies with fresh names until each directory held 1,025.
One fixture kept the original identities.
In the other,
Codex changed only the machine field in the first 516 files in directory order,
then checked that order again.
Each observation counted only the original names still present and checked the retained set separately.

- With all original records local,
  `.86` left 514 after the first call,
  four after the next and none after the third.
- With the different machine first,
  six calls on `.86` kept every one of the 516 protected records and all 509 ended local records.
  The total grew from 1,025 to 1,031 including new files.

At 2026-12-13T02:27:25+00:00,
seven interleaved sets on the checkout compared the installed launcher,
the release executable and two calls to system Git with optional locks disabled.
There were 29 worktrees and 4,200 refs.
For `status --short --untracked-files=no` the two system calls had a median ratio of 0.997
(range 0.844 to 1.074).
The launcher's ratio to the pair mean was 4.137 (4.045 to 10.926).
The release executable's was 4.038 (3.987 to 4.277).
That comparison includes the entire command.
It does not attribute all the difference to holder records.

## Verified workarounds

The source repair at `16024d92ff` keeps one bounded reading.
In `abandoned_locks.rs:317` to `:321` only a pass with no Git lock to judge can resume cleanup.

```rust
// abandoned_locks.rs
let records: RecordedHolders = if candidates.is_empty() {
    RecordedHolders::for_cleanup_only(common_dir.as_path())
} else {
    RecordedHolders::read(common_dir.as_path())
};
```

The hint belongs to the open directory.
A stale position can repeat work or leave a record for a later pass.
A file system that refuses the attribute may keep revisiting the beginning.
The [package specification][spec] describes the protection for locks and the limits on progress.

### ZFS executable check at 2026-12-13T02:48:26+00:00

Codex fetched the debug binary built at `f535e6bb85` on the OVH worker and compared its SHA-256 digest.
It still identifies itself as `.86` before the version change.
It ran through the `git` name on the workstation in two new repositories.
With all records local,
successive `status` calls left 514,
3 and 0 original names.
With a retained first group,
the count of ended local records fell from 509 to 2 on the second call and to 0 on the third.
All six calls kept all 516 records of the other machine byte for byte.
The control for contradictory records of the same PID passed at `c6082330ae`.
Git kept the lock until the fixture removed the foreign record.
This measures reach and retention on this file system.
It sets no pass count for another directory.

### Check the installed release at 2026-12-13T03:14:41+00:00

Codex repeated the disposable tests with `0.6.1-alpha.87` through the workstation launcher.
Both ZFS and Btrfs retained all 516 foreign records byte for byte.
The number of ended local records still present was 509,
two and zero on ZFS and 509,
one and zero on Btrfs over successive calls.
With local records alone,
both fixtures also cleared all original names by the third call.

### A saved Cargo lock at 2026-12-13T03:20:39+00:00

The same executable reached no saved directory position on the main checkout.
A trace of the disposable positive control showed `fgetxattr` and `lseek`.
The main checkout had no `user.monochromatic.lock-holder-offset` before or after the trace.
A replay of the bounded directory walk found 12 candidates,
all named `Cargo.lock` under `monochromatic-git-policy-cli-displaced-locks`.
Skipping only that top-level backup folder left no candidate in that reading.

A separate ZFS fixture added one saved Cargo file to the retained group test.
The fixture checked the saved bytes after six calls.
All 509 ended local records remained.
An actual reference lock with the same leaf and directory names below `refs/heads`
also kept the pass on its first reading.
A fix must continue checking the latter.

### Distinguish private storage and branch names at 2026-12-13T03:34:59+00:00

Codex reproduced the saved file failure in `9dca66c0e6`.
The test found a Git lock candidate in the very folder the package repair uses.
The caller asks Git for `--git-common-dir` when deciding where the copies go.
The fix in `2be3dbbe91` uses the package repair library's `DISPLACED_DIRECTORY`
and checks only a direct child of the Git directory.
A saved file stays in place.

Git accepted `logs/example`,
`objects/example`,
`rr-cache/example`,
`cli-git-lock-holders/example`
and `monochromatic-git-policy-cli/work/example` with `check-ref-format --branch`.
The test in `cc56e57265` missed the reference locks for the first four
and picked up a file in the private work queue.
At `4f6de32192`,
all 44 selected host tests passed.
The walk keeps reference locks under every one of these names,
skips the queue at the root of the Git directory
and still finds a reference `Cargo` locked beneath the backup folder's name.
The tests used disposable folders.
No workstation backup or holder record was selected for manual deletion.

### Startup on the main checkout at 2026-12-13T06:00:46+00:00

Codex checked issue #6923 using the installed Git wrapper `0.6.1-alpha.90`.
The Dec 5 report counted 1,756,015 records on `.61`.
A new enumeration counted 1,014,544 regular files in `.git/cli-git-lock-holders`,
2,681 directories in `.git/rr-cache` and 28 directories in `.git/worktrees`.
Each directory's modification time stayed the same during its enumeration.
These counts cannot distinguish the effects of cleanup,
new writes and intervening work.

Codex used `strace` with child tracing and descriptor paths to observe `getdents64`,
opens,
metadata reads
and the handoff to `/usr/bin/git`.
Opening each of those directories in Node and reading an entry showed directory reads for all three.
With `git --version`,
the trace reached the real Git at line 54 with no opens or directory reads for those paths.
With `git rev-parse HEAD`,
it reached Git at line 184.
Only the worktree directory had an open and directory reads,
including the read returning zero bytes.
Neither command walked the lock records on its way to Git.

This is a check of those invocations,
independent of the cleanup worker's progress.
It does not measure time,
cover every command or explain why the count changed.
The verification is unapproved.

## What does not work

Retrying `status` without a way past the retained names reproduced the same result six times.
Counting every file as removable overstates cleanup.
Never delete the directory or treat another machine's PID as a dead local writer.

## Records of a machine ID this computer no longer has

Claude recorded this on 2026-12-24 for issue 7276,
unapproved and non-final.

`<common git dir>/cli-git-lock-holders/` of the owner's checkout held 564,775 records,
113 MB,
when the issue was filed.
A read-only census of every record later that day found 563,968 naming one boot and one machine ID
that is not the computer's,
22 and 2 naming two other boots,
also of other machine IDs,
and 670 naming the running boot.
`/etc/machine-id` was made on 2026-11-16,
after the newest of the records sampled.
A record of another machine is never proved gone,
so no pass removed one,
and every `git worktree add` cloned them.

### What can and cannot show that such a holder ended

- That the record was written before this boot began does not:
  a virtual machine saved before a restart and restored after it,
  and a program of another computer writing through a server on this one,
  outlive the restart.
  Nothing here tried either;
  this rests on what those programs do.
- A file's time does not:
  these records were written from 2026-11-14 to 2026-11-16 and every file sampled was made on 2026-12-13
  (`stat`,
  birth and change time),
  with the older modification time kept.
- The system journal did not:
  its oldest boot on this computer began on 2026-12-04.
- A person can,
  for a computer of their own.
  The wrapper takes that word as [the specification](../../package/git-policy/cli/SPEC.md),
  "Boots a person says are over",
  describes.
  Until the owner writes that line,
  the records of that boot stay.

### What a worktree add does with the records

Read from the code,
not measured.

- An ordinary ZFS add clones the dataset,
  which copies no file,
  and opens no record.
  The clone's copy of the Git folder moves into the worktree's trash with one rename
  and goes when the worktree's clone is destroyed.
- An add that starts again,
  and finds more written space in the clone than it recorded,
  walks every entry of the mounted clone for its change time
  (`add_proof_change_times_since_made.rs`):
  one metadata read per record,
  564,775 of about 2,005,000 entries then.
- When that walk cannot clear the clone,
  a second clone is compared with it
  (`add_proof_origin_changes.rs`),
  which walks both,
  with two metadata reads per entry in each:
  about 2,260,000 for those records.

## Upstream filing artifact

Nothing to add upstream.
Issue 6923 tracks this repository's wrapper.
The failure depends on its choice of which records to read.

[spec]: ../../package/git-policy/cli/SPEC.md
