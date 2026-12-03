# The size of the read a two-force removal pays before its unmount, measured 2026-12-02

Status:
written by an agent round
(round C9 of `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`),
unapproved and non-final.
The owner declares completion.
The runs were taken on 2026-12-03 in the rented machine's clock,
which is 2026-12-02 in this workstation's offset.
The plan's own section names this file with 2026-12-01,
and the name is kept so a reader who follows the plan finds it.

What it answers,
as the fourth point asks it:

- what a two-force removal of a slot nothing holds pays for the read that rounds C1,
  C4 and C5 put in its order,
  against the same removal on the build before round C1,
  measured in one round with the two builds alternating over one input;
- what each part of that read costs on the same input;
- how the number moves with the number of processes the account has;
- and whether the read needs a ceiling,
  which this record answers as no,
  with the number in it.

What it does not answer:
the read's share of the whole removal,
which this workstation cannot drive (see "What was measured,
and what could not be");
the read where the unmount and the plan are real,
which is a guest's;
and a ceiling for a machine far larger than the one measured.

## Why no guest is needed, and when one would be

The plan's section says what the input has to be:

<!-- quote-block: doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md -->
```text
  neither a guest nor a pool is required:
  the read is the wrapper's own read of this account's processes,
  and the removal's cost is taken to the point before the unmount,
  over the crate's fixtures and a fixture repository of a known number of processes.
```

That is what this round did,
and the reason it can:
both reads answer from this account's own process records and from the mount points somebody hands them,
so neither opens `/dev/zfs` nor asks the kernel about a pool.
A guest with a file-backed pool would be owed only if the number had to be taken where the
unmount request and the plan are real,
which this one is not:
it stops before the unmount,
and the pass reads no mount table of its own.
The scan does read mount tables,
and a ZFS row would add one line of them to its `read` share,
not a new kind of work.

## What was measured, and what could not be

The plan's section asks for one removal of a slot nothing holds in each of two builds.
That shape cannot be driven outside the crate,
for three reasons a reader can check:

- the executable stops before the read.
  `complete_the_bound_clones_removal`
  (`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:184`)
  opens the live pool reads,
  which open `/dev/zfs`,
  before it calls the order that holds the read.
  This workstation's rules forbid opening `/dev/zfs`,
  and a machine rented for this crate's check has no pool,
  so the executable meets its "the removal's lineage proof could not run" stop
  and never reaches the read;
- the library's removal cannot be built from outside the crate.
  `RemovalCompletion`'s fields are public,
  but `RemovalForce` has no public constructor
  (`removal_force.rs:71` and `:82` are `pub(crate)`),
  and the entry keeps the scan and the arm in `pub(crate)` fields
  (`removal_entry.rs:194` and `:197`),
  so no program outside the crate can say "two forces" or hand the entry its scan;
- the crate's fixtures are compiled for tests only.
  `lib.rs:864-869` gates `testing` and the fixture modules behind `cfg(test)`,
  and this round adds no test and no source file.

So the subject measured here is the read the order itself makes,
through the two shipped functions it calls at its two pre-unmount read positions,
with the arguments the order hands them.
Those two are the scan,
`TheLiveHolderScan.holders_of`
(`worktree_clone_removal_proof_and_plan/fresh_holder_scan.rs`),
which is the fresh all-namespace scan the first position asks,
and the pass,
`the_path_holders_the_commands_namespace_has`
(`worktree_clone_forced_removal/the_path_holders_in_the_commands_namespace.rs`),
which is round C1's pass over this account's processes in the command's own mount namespace.

The release calls them in this order:

1. `enter_the_removal_over` asks `the_holders_a_read_sees_before_the_locks_answer`
   (`removal_entry.rs:364`),
   which reaches the arm's `the_read_and_its_refusals_before_the_locks_answer`
   (`worktree_clone_forced_removal/the_holders_the_arm_ends_before_the_plan.rs:437`).
   That function makes the scan,
   calls `the_holders_the_read_sees` and weighs what it saw,
   and signals nothing;
2. before the unmount,
   `enter_the_removal_over` asks `end_the_holders_the_read_passed`
   (`removal_entry.rs:397`),
   which reaches `the_endings_after_the_last_refusal`
   (`the_holders_the_arm_ends_before_the_plan.rs:514`).
   That function reads the same rows again and ends the ones force may end.

Both positions read the command's own namespace through the same function,
and the serial number of that call,
at `the_holders_the_arm_ends_before_the_plan.rs:257`,
says why a slot that stands in no mount of its own pays nothing for it:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_holders_the_arm_ends_before_the_plan.rs -->
```text
    //  a removal whose clone stands in no mount of its own pays no pass over the process table,
```

A mounted clone is in a mount of the command's own namespace,
which the fixture's slot stands in for here,
so the pass runs and a two-force removal pays it twice before it asks for its unmount.
The arms therefore count two passes:
each kept reading is one fresh invocation of one program,
and it pays for both positions.

What the measurement leaves out,
and who would pay for it:

- the claim,
  the binding record,
  the lock's answer,
  the lineage proof and the plan's read,
  which are common to both builds and belong to no arm of this round;
- the refusals position's own unit and control-group reads,
  and the caller-chain walk and weighing that follow the pass when it names a holder,
  which are the act's and not the read's size;
- everything after the unmount.

## The two arms

The build at this round's base is `1677a20e479822656f224e4e44a3e17bab953936` (2026-12-02T19:37:09-05:00),
the tree the rented machine unpacked from this round's worktree when
`mise run //package/git-policy/cli:native:rented:check -- zf-r1` made and prepared it.
It holds round C1 (`0e73bfa63b`) and round C5 (`569318daa1`),
each checked with `git merge-base --is-ancestor <commit> 1677a20e47`,
whose exit was 0 for both.
Its crate is `monochromatic-git-policy-cli` 0.6.1-alpha.60.

The build before round C1 is `65f31d9abe2369183a274fc68916a8e79ce900bb` (2026-12-01T12:30:55-05:00),
the first parent of round C1's merge.
Round C1's merge was found by `git log origin/main --merges --format='%h %cI %s' --grep='path holders'`,
which named `0e73bfa63b` (2026-12-01T12:34:41-05:00),
and `git show --no-patch --format='%P' 0e73bfa63b` prints
`65f31d9abe2369183a274fc68916a8e79ce900bb 520eeda1035aae6b47f4402d1e454388d524b810`,
whose first word is the build before the round.
Its crate is `monochromatic-git-policy-cli` 0.6.1-alpha.59.
The commands and their output are in the evidence folder
(`the-two-arms-and-how-each-was-found-2026-12-03.txt`).

The scan's own read is the same code in both arms:

```sh
# from the repository top level
git diff --stat 65f31d9abe 1677a20e47 -- \
  package/git-policy/cli/src/native/clone_holder_scan \
  package/git-policy/cli/src/native/mount_namespace_scan
# only holder_scan_text.rs and its tests, which print lines and read nothing
```

That is why the old arm is a fair interleaved control for the scan,
and why the difference between the arms is round C1's pass alone.

The code this page measures stands unchanged at the branch's later merge of `origin/main`,
`1af1b51985`.
`git diff --quiet 1677a20e47 HEAD -- <each of the six paths>` answers nothing for
`the_path_holders_in_the_commands_namespace.rs`,
`the_path_holders_the_commands_namespace_has.rs`,
`the_reads_of_one_process_of_the_commands_namespace.rs`,
`clone_holder_scan`,
`mount_namespace_scan`
and `fresh_holder_scan.rs`,
so the number describes the branch as it stands and not only the tree the machine unpacked.

### The build commands

Each arm was built on the rented machine,
once,
in the release form a release ships:

```sh
# on the machine, as the account the crate's controls run as
/home/ubuntu/.cargo/bin/cargo build --release \
  --manifest-path /home/ubuntu/readsize/old/Cargo.toml
# finished in 2m 22s: monochromatic-git-policy-cli v0.6.1-alpha.59

/home/ubuntu/.cargo/bin/cargo build --release --offline \
  --manifest-path /home/ubuntu/readsize/base/Cargo.toml
# finished in 2m 20s: monochromatic-git-policy-cli v0.6.1-alpha.60
```

Each build is the harness crate's,
because the measurement links the crate as a library.
The harness's manifest copies the crate's own four profile tables,
`[profile.release]` with `panic = "unwind"`,
`overflow-checks = true` and `strip = "symbols"`,
and `[profile.release.build-override]` with `opt-level = 3`,
because cargo reads profiles only from the workspace root
and the harness is a workspace of its own.
The crate's executable is not part of this measurement,
for the reason under "What was measured,
and what could not be".

The toolchain,
as the machine answered it:

- `cargo 1.102.0-nightly (39eba940b 2026-11-27)` and `rustc 1.102.0-nightly (2be539647 2026-11-29)`,
  the releases `toolchain.lock.json` pins;
- Ubuntu 24.04.4 LTS,
  kernel `6.8.0-136-generic`,
  8 vCPUs and 16 GiB;
- `git version 2.56.1`,
  for the input's own repository.

### The input

One fixture repository and one slot nothing holds,
the same for both arms,
under `/home/ubuntu/readsize/fixture/repository`:

- a Git repository made with `git init --quiet --initial-branch=main`
  and one empty commit,
  because the input is a repository and not a bare folder;
- a slot folder at `/home/ubuntu/readsize/fixture/repository/.claude/worktrees/read-size-slot-2026-12-02`,
  which is the clone's mount point for both arms;
- nothing holding it:
  no process's working folder,
  root,
  open file,
  program or mapping lies under the slot,
  and the pass's own zero rows in every reading of the spread phase show it.

`make-the-input.ts.txt` beside this page is the script that makes it,
and `the-input-made-by-the-script-2026-12-03.txt` is its run.
The slot stands in for the one thing the machine cannot make:
a mounted clone's mount point.
The machine has no pool,
so no mount of a ZFS dataset stands there,
and the pass does not need the mount to be real,
because it compares each path it reads with the mount point's own spelling.

## The measurement as it was taken

One driver,
`run-the-two-arms.ts.txt`,
called the two built programs on the machine,
alternating which arm ran first in each round,
over one input,
and wrote every run's own line to one JSONL file.
Every call is one fresh process,
and every call makes two untimed readings first,
so the binary's code and the kernel's tables are warm,
and then seven kept readings.
Each kept reading times the two functions from just before the first to just after the last.

The phases were:

- six rounds with nothing holding the slot and no fixture process,
  alternating which arm went first,
  which gives the spread on unchanged input and the number itself;
- two rounds each at 32,
  128 and 512 sleeping fixture processes of this account in this mount namespace,
  and two rounds at 64 sleeping fixture processes of this account in another mount namespace,
  each started and ended by the harness,
  which is how the number moves with the account's process count;
- two rounds with one holder of the fixture's own,
  a sleeping process whose working folder is the slot,
  which is the positive control;
- three rounds of the scan alone and three of one pass alone,
  on the build that has both,
  which is the parts.

The first run carried 18 phases,
30 calls and 210 kept readings.
The second carried 22 phases,
38 calls and 266 kept readings,
and it is the run whose numbers this page quotes first.
Every fixture process sleeps and computes nothing.
All commands that reached the machine carried a bound of their own,
and the driver ran inside `systemd-run --user --scope --slice=agent-work.slice` with a memory cap,
a CPU quota,
a process cap,
`IOWeight=1` and a runtime bound.

## The spread on unchanged input

Forty-two kept readings of each arm,
in one run,
alternating which arm went first.
Milliseconds,
the median and the smallest-to-largest range:

- the build at the base:
  **10.192**,
  from 10.066 to 10.413,
  the largest over the smallest 1.035;
- the build before round C1:
  **2.092**,
  from 2.064 to 2.217,
  the largest over the smallest 1.074;
- inside the base arm:
  the scan **2.125** (2.097 to 2.257) and the two passes **8.047** (7.965 to 8.316);
- inside the old arm:
  the scan **2.092** (2.064 to 2.217).

A second run of the same phases,
taken twenty minutes earlier with the same two binaries,
read 10.650 (10.578 to 10.847) for the base arm and 2.192 (2.164 to 2.326) for the old one.
So the between-run difference is 4.5 per cent for the base arm and 4.8 per cent for the old one,
which is the same size as the spread measured inside one run,
and the ratio below is quoted for both runs.

## The number, as a ratio

The whole read one removal pays before its unmount,
as a ratio of the build at the base to the build before round C1,
each ratio taken inside one round:

- 4.768,
  4.850,
  4.852,
  4.934,
  4.864 and 4.780,
  a median of **4.851** and a range of **4.768 to 4.934** over six rounds;
- the earlier run read 4.832,
  4.876,
  4.773,
  4.856,
  4.937 and 4.873,
  a median of 4.865 and a range of 4.773 to 4.937.

The absolute times those ratios were taken from are context only:
10.192 milliseconds against 2.092 in the first run,
10.650 against 2.192 in the second.
The ratio does not rest on them:
it is one arm over the other in the same round,
on one machine,
over one input.

So the read rounds C1,
C4 and C5 put in the order multiplies what a two-force removal
of a slot nothing holds pays for its pre-unmount read by **4.85**,
from 4.77 to 4.94,
and the added cost is about 8.1 milliseconds at the machine's own process count.
The addition is the pass twice,
8.047 of the 10.192.
The scan,
which the build before round C1 already made,
is the rest,
2.125.

## Each part of the read

The code carries no timing of its own for either read:
`rg 'Instant::now'` over the two folders finds one release use,
`removal_head_destroy.rs:304`,
which is the destroy's re-ask and stands after the plan.
So every figure here comes from two probes outside the source,
both named:

- the harness's own two clocks,
  around each call,
  which is the untimed figure the ratio rests on;
- `strace --summary-only` over fifty invocations of one read,
  which gives the syscall counts exactly and the time by class as strace sees it.

### The scan and one pass

- the scan alone:
  **2.131** milliseconds at the machine's own count;
- one pass alone:
  **4.132** milliseconds;
- the scan and two passes:
  2.131 + 2 times 4.132 = 10.396,
  against the 10.192 measured in the same run,
  a residual of 0.204 milliseconds,
  which is 2 per cent of the whole and is the clock's and the last pass's own last instruction.

### The pass, by the two terms its cost follows

The pass reads every process record of this machine,
and then reads one process only when it is this account's
and stands in this process's own mount namespace.
Four counts give both terms:

- one pass at the machine's own count,
  4 processes of this account in the namespace:
  4.02 milliseconds;
- one pass at 36,
  which is 32 fixture processes added:
  12.17;
- one pass at 132,
  which is 128 added:
  37.04;
- one pass at 516,
  which is 512 added:
  138.55.

A line through those four readings is

- **2.97 milliseconds of fixed cost per pass**:
  the socket table,
  the process listing,
  and the reads of every process the pass meets
  and does not keep,
  which is this machine's other accounts and their threads;
- **0.26 milliseconds for each process of this account that stands in the namespace**,
  the slope between neighbouring counts being 0.259,
  0.259 and 0.264.

This account's processes standing in another mount namespace cost much less,
because the pass reads their record's own account and namespace and keeps them no further.
Sixty-four of them added **4.04 milliseconds to two passes**,
which is 0.032 per process per pass,
about an eighth of the in-namespace process's cost.

### The pass and the scan by the kernel work they ask for

Fifty invocations each,
under `strace --summary-only`.
Its own per-call figure is inflated by the tracer,
about 6 to 8 microseconds a call,
so it is quoted as counts and shares and never as a time:

- the scan,
  1,291 calls per invocation:
  `getdents64` 20,110 calls and 29.5 per cent of the traced time,
  `readlink` 11,156 (11,003 of them refused) and 19.7,
  `openat` 10,311 and 18.4,
  `close` 10,311 and 14.4,
  `fstat` 10,060 and 13.7,
  `read` 2,063 and 3.4;
- the pass,
  2,451 calls per invocation:
  `read` 83,713 calls and 66.2 per cent,
  `openat` 11,061 and 10.5,
  `close` 11,061 and 8.6,
  `statx` 10,451 and 8.0,
  `readlink` 4,406 and 4.4,
  `getdents64` 1,110 and 1.7.

Read against the code's own list of reads
(`the_reads_of_one_process_of_the_commands_namespace.rs`
and `the_path_holders_the_commands_namespace_has.rs`),
that is:

- the socket table,
  read once per pass:
  one `openat` and one `read` of a table this machine held at 115 lines and 8,727 bytes,
  inside the `read` share and part of the fixed cost;
- the process listing of `/proc`:
  the `getdents64` share;
- each process's own account,
  from its `status`:
  one `openat` and one `read`,
  and then `statx` for its own record,
  which is what the sixty-four other-namespace processes cost;
- each kept process:
  `readlink` for its working folder,
  its root,
  its program and each open descriptor,
  one `getdents64` for the descriptor folder,
  `openat` and `read` for its mappings,
  and one `readlink` for each of its threads' working folders,
  which is the 0.26 milliseconds a process of this account costs;
- the scan's one mount table per namespace:
  one `read` of this machine's 24-line,
  2,512-byte `/proc/self/mountinfo`,
  inside the scan's small `read` share,
  and its 11,003 refused `readlink`s,
  which is one per thread of the processes this account may not read.

## How the number moves with the account's process count

Each row is a median over the readings of that phase,
with the fixture processes started and ended by the harness.
The count in brackets is this account's processes in the command's namespace,
and the record count is the machine's whole process table:

- the machine's own count,
  4 (198 records):
  base **10.192** milliseconds,
  old **2.092**,
  ratio **4.871**;
- 36 (232 records):
  base **26.959**,
  old **2.529**,
  ratio **10.659**;
- 132 (329 records):
  base **78.290**,
  old **3.866**,
  ratio **20.251**;
- 516 (713 records):
  base **287.368**,
  old **8.944**,
  ratio **32.128**.

Two things follow,
and neither is a ceiling:

- the read grows linearly in this account's processes,
  at about 0.26 milliseconds a process per pass and 0.52 for the two positions,
  so the whole read is 10 milliseconds at four processes and 287 at five hundred and sixteen;
- the ratio grows with the count because the build before round C1 pays only the scan,
  which grows far more slowly,
  2.09 to 8.94 milliseconds over the same range.

## The positive control

An arm where the read must show,
seeded with one holder of the fixture's own,
a sleeping process whose working folder is the slot:

- the build at the base found one holder in each of its fourteen readings,
  and named it as a working-directory holder;
- the build before round C1 found none in any reading,
  because it has no pass to find one with;
- in the same run,
  with nothing holding the slot,
  the base arm found none in its forty-two readings.

So the zero in the spread phase is "nothing to see" after something was seen:
the same call,
on the same input,
with one process added,
names the holder.
The one holder's own cost is not measurable.
The base arm's two passes read 8.047 milliseconds with nothing holding the slot
and 8.218 with the holder standing,
which is 0.171 inside the spread of 0.351 over the same readings.
That is the read's shape:
it reads every process to its last entry,
so a holder costs no more than a process that holds nothing.

## Whether the read needs a ceiling

No,
by this number,
and no question is written into `doc/handover/questions-for-the-owner.md`.

The reasons this record can give:

- the read is linear in the account's processes,
  at about 0.26 milliseconds a process per pass,
  and this machine's account held four;
- a workstation with several hundred processes of one account pays tens of milliseconds,
  and the five-hundred-process arm paid 287 milliseconds for the whole read,
  which is two passes and one scan and not a wait a person would notice at a removal;
- no reading met a state where the read itself refuses or is bounded.
  The pass's own words say so:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_path_holders_in_the_commands_namespace.rs -->
```text
///  No bound is put on the number of processes or holders here:
```
- the question the plan holds open,
  refusing as a blind read does or going on with a report as an incomplete scan does,
  is a question about a read that could not finish,
  and no pass of this round made a blind read:
  the pass's blind list was empty in every reading that made one.

The plan's own rule is kept:
an accepted cost sets a bound and never a stop,
so this stands as the fact the fourth point asked for,
and a later round that meets a machine where the cost grows without bound owes the question then.

## What this record did not measure

- the whole removal.
  The claim,
  the binding record,
  the lock's answer,
  the lineage proof,
  the plan's read
  and everything after the unmount are not in the number.
  They are common to both builds,
  so the difference is still round C1's read,
  but the ratio above is the read's ratio against the read positions,
  and not the ratio of two whole removals;
- the read where the unmount is real.
  No guest with a file-backed pool ran,
  because the plan says a guest is used only where the unmount and the plan have to be real,
  and this number stops before the unmount.
  A pool would add the mount table's ZFS row and the unmount request's own cost,
  neither of which the pass reads;
- a machine with another kernel.
  This machine answers `ENOTTY` to `NS_GET_ID` and `ENOSYS` to `listns`,
  so the scan names namespaces by their `ns/mnt` link text,
  which is the path it takes when the kernel has no such call;
- the count of holders.
  The pass reads every process to its last entry and stops at nothing,
  so the number of holders does not move the number,
  and the positive control shows it:
  one holder costs 0.171 milliseconds inside a spread of 0.351;
- anything on this workstation.
  No command of this round opened `/dev/zfs`,
  mounted anything,
  or compiled this crate here.

## The evidence

Beside this page,
in `the-size-of-the-read-a-two-force-removal-pays-2026-12-01-evidence/`:

- `run-the-two-arms.ts.txt`,
  the driver that alternates the arms and writes every run;
- `the-runs-of-the-two-arms-2026-12-03.jsonl`,
  the run whose numbers are quoted first,
  22 phases,
  38 calls and 266 kept readings;
- `the-runs-of-the-first-round-2026-12-03.jsonl`,
  the earlier run,
  18 phases,
  30 calls and 210 kept readings;
- `read-the-runs-into-numbers.ts.txt`,
  the reader that turns either file into these numbers;
- `the-numbers-the-two-arms-give-2026-12-03.txt`,
  the reader's output for the first run;
- `the-numbers-the-first-round-gives-2026-12-03.txt`,
  its output for the earlier one;
- `the-read-before-the-unmount-base-arm.rs.txt`,
  the base arm's program as it was built;
- `the-read-before-the-unmount-old-arm.rs.txt`,
  the old arm's program as it was built;
- `the-strace-summary-of-fifty-scans-2026-12-03.txt`,
  strace's summary over fifty scans;
- `the-strace-summary-of-fifty-passes-2026-12-03.txt`,
  its summary over fifty passes;
- `make-the-input.ts.txt` and `the-input-made-by-the-script-2026-12-03.txt`,
  the script that makes the fixture repository and its slot,
  and its run;
- `the-two-arms-and-how-each-was-found-2026-12-03.txt`,
  the commands that name the two commits,
  and their output;
- `the-machines-own-facts-2026-12-03.txt`,
  the machine's kernel,
  processor count,
  toolchain,
  and the sizes of the tables it too reads;
- `check-the-records-quotations.ts.txt` and `check-the-records-quotations-output.txt`,
  the check that every quotation in this page is in the file it names.

The machine's own mount-namespace identity is written `<masked-machine-mount-namespace>` in the two run files,
and nowhere else;
no number here reads that field,
which is why masking it changes no figure.
Everything else in the folder is as the machine and the driver wrote it.

## How to make the numbers again

The machine is made and prepared by the crate's own task,
with the round's own prefix and the size the decision fixes:

```sh
# from the repository top level
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
mise run //package/git-policy/cli:native:rented:check -- zf-r1
```

Then,
on the machine:

1. the fixture is made by `node make-the-input.ts /home/ubuntu/readsize/fixture`;
2. the build before round C1 is unpacked from two archives of the paths the crate needs,
   which are `package/git-policy/cli`,
   `package/zfs`,
   `package/jsonc-edit`,
   `package/catalog-specifier`,
   `package/forbidden-strings`,
   `package/linter/monochromatic-lint`,
   and `package/forbidden-strings/core`,
   the last of which the first archive's list misses,
   pushed and extracted at `/home/ubuntu/readsize-old-tree`;
3. each arm's crate directory holds `src/main.rs` from the evidence folder
   and a `Cargo.toml` whose dependency names its own tree,
   copied with the crate's `Cargo.lock` so the resolver keeps the versions that build holds;
4. each arm is built with the `cargo build --release` line under "The build commands";
5. the driver is run from this workstation,
   which reaches the machine through `mvm exec`,
   with the words the evidence folder's log carries;
6. the reader turns the file the driver wrote into the numbers above.

`mise run //package/git-policy/cli:native:rented:destroy -- zf-r1` takes the machine away.
