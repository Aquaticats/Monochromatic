# The landed sweep ages a worktree by the record Git wrote, 2026-12-02

Unapproved and non-final:
the owner declares completion.
What stands here is what one round did for issue 6441.
It was written before the change and brought up to date after every step,
and the round's own reading of the issue is in its last sections.
The evidence logs are named here and kept in the round's scratch folder under `keep/`,
which does not outlive the day,
so every fact a later round needs stands in this file and in the code it changed.

## What stands on `main`, and what the quoted reading got right

`main` at `22fbd921e8` (2026-12-02T08:03:56-05:00) holds the defect,
in `package/git-policy/cli/src/native/worktree/worktree_removal_second_look.rs`:

- line 161 calls `process_working_inside(worktree, admin, look.proc_root, age_of(worktree))`,
  so the age the sweep judges a process this account cannot see into is the worktree **folder's** own;
- line 322 is `pub(crate) fn age_of(directory: &Path) -> Option<Duration>`,
  which calls `libc::statx` with `libc::STATX_BTIME` on that folder,
  and answers `SystemTime::now().duration_since(made)`;
- line 353 is the `#[cfg(not(target_os = "linux"))]` twin answering `None`.

`worktree_process_inside.rs` on `main` takes that age as `worktree_age`,
decides a process whose working folder and descriptor table cannot be read by it,
and takes a process older than the age as outside the worktree.

So the quoted reading's first sentence holds word for word,
and the two lines it names are the lines that do it.
The reading was right in four more places and wrong or narrow in three:

- right:
  the notice it quotes is still produced,
  by `WorkingProcess::why` in `worktree_process_inside.rs`,
  inside a longer sentence that names the program the kernel shows,
  what the kernel refuses and the way on.
- right:
  the branch it names is four commits ahead of `main` (`da90cd499f`,
  `567375cba6`,
  `a73298e117` and `cd1becbe05`),
  and a dry merge of it into `origin/main` conflicts in exactly four paths,
  read with `git merge-tree --write-tree --name-only origin/main <branch>`,
  which are `worktree_process_inside.rs`,
  `worktree_process_inside_tests.rs`,
  `worktree_removal_second_look.rs` and `worktree_removal_second_look_tests.rs`,
  while its `SPEC.md` hunk auto-merges.
- right:
  the route the wrapper takes on a volume that can snapshot is still the snapshot rung,
  where `worktree_snapshot.rs` makes the destination a btrfs subvolume snapshot of the source,
  through `fs_btrfs_ioctl::snapshot_create_at`,
  and the ladder swaps it into the directory `git worktree add --no-checkout` made.
- narrow:
  the reading says a control that needs a btrfs subvolume runs on a rented machine or a container given one.
  A rented machine has one:
  its preparation formats a 16 GiB image and mounts it at `/home/ubuntu/git-policy-cli-rented/btrfs-fixture`,
  and the action's script exports `CLI_GIT_TEST_ROOT` as that path (`bin/native-rented-machine-prepare.ts`).
  The container gate does not:
  its fixture root is a tmpfs and its image sets `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`,
  under which such a control prints `BTRFS CONTROL NOT RUN` and passes.
- right,
  and it is the control this round could hold without any btrfs volume:
  a folder whose birth time is earlier than the worktree's registration.
  Git makes the folder and writes the registration a moment after it,
  so that window exists on every filesystem that records birth times,
  and a directory a control makes first widens it.
  Measured on this workstation's own Git:
  `folder-born 2026-12-02 08:28:33.395441023 -0500` against `registration-born 2026-12-02 08:28:34.613435687 -0500`,
  so `git worktree add` did add into an empty directory a control had made.
- wrong:
  the reading says nothing about what the sweep does when no record names a made time.
  `main`'s module doc already answers it,
  the worktree stays,
  and this round keeps that answer and says it in the words a person reads.

No record forbids the change.
`doc/decision/` and `doc/planning/` hold no rule about which time a worktree's age is read from,
and the owner's answer for issue 6824 keeps a process the wrapper cannot place,
which is the direction this change goes too.
That answer is recorded in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.

## The two measurements the issue asked for first

### The workstation's own Git, without btrfs
Read on 2026-12-02T08:28:33-05:00,
through the repository's installed wrapper,
into a fixture with no global configuration,
and kept as `keep/workstation-git-birth-times-2026-12-02T0828.txt`.

- a worktree added at a path that did not exist:
  folder `2026-12-02 08:28:33.395441023 -0500`,
  registration `2026-12-02 08:28:34.613435687 -0500`,
  `.git` file `2026-12-02 08:28:34.613435687 -0500`;
- a worktree added into an empty directory a second earlier:
  folder `2026-12-02 08:28:33.287441496 -0500`,
  registration `2026-12-02 08:28:34.613435687 -0500`.

### The rented machine's btrfs fixture root
Read on the round's machine on 2026-12-02T14:01:58Z to 14:02:01Z,
with the machine's Git 2.56.1 on kernel 6.8.0-136-generic,
and kept as `keep/btrfs-birth-times-on-the-rented-machine-2026-12-02T1402.txt`.

- READ-1,
  a subvolume and a snapshot of it taken a second later:
  `source-born 2026-12-02 14:01:58.820170711 +0000` and `snapshot-born 2026-12-02 14:01:58.820170711 +0000`,
  the same instant to the nanosecond.
  This is the defect:
  the wrapper's rung makes the destination exactly such a snapshot.
- READ-2,
  a plain add at a path that did not exist:
  folder,
  registration and `.git` file all carry `2026-12-02 14:02:00.047135575 +0000`,
  because btrfs writes them in one transaction.
- READ-3,
  an add into an empty directory a second earlier:
  folder `2026-12-02 14:02:00.058135260 +0000` against registration `2026-12-02 14:02:01.263100742 +0000`,
  which is the window the btrfs-free control places a process in.
- READ-4,
  after `git worktree move`:
  the registration and the folder keep their birth times and only their modification times move.

A first probe run failed in its last arm,
because it snapshotted a plain directory inside its own subvolume,
and its whole output is `keep/rented-probe-birth-times-first-arm-failed-2026-12-02T1400.log`.

## The controls, red before the change

`543be57e85` holds `worktree_removal_second_look_tests.rs` and nothing else,
so the tree that run was made from is `main`'s code with those controls in it.
Both controls are in the crate's fixtures and in that one file.

### Control A: a folder older than its registration
It needs no btrfs volume:
it makes an empty directory,
waits 1.2 seconds and lets Git add a worktree into it,
so the worktree's folder is born before its registration.
A process table holds one process this account cannot read into,
started halfway between the two birth times,
and the control says the sweep must remove the worktree.
Its second arm starts the same process after the registration and says the sweep must keep it,
so the arm that removes is no sweep that never ran.

Red on `main`'s code,
run as `native:rented:test` with the filter `is_judged_by_the_registration`,
and kept as `keep/rented-test-red-a-worktree-whose-folder-is-older-than-its-registration-2026-12-02T0852.log`:

```text
Starting 1 test across 1 binary (12149 tests skipped)
    FAIL [   1.240s] (1/1) monochromatic-git-policy-cli worktree::worktree_removal_second_look::tests::a_worktree_whose_folder_is_older_than_its_registration_is_judged_by_the_registration
  assertion `left == right` failed: a process that started before the worktree was made proves nothing about it, so a landed worktree goes
    left: Some("process 6767 (which the kernel no longer shows, having ended) belongs to this account, and hides its working folder, ...")
   right: None
     Summary [   1.254s] 1 test run: 0 passed, 1 failed, 12149 skipped
```

### Control B: a worktree the ladder made as a snapshot
It needs a btrfs fixture root,
so it runs on the rented machine and in `native:test:host:btrfs`,
and prints `BTRFS CONTROL NOT RUN` and passes where there is none.
It makes the worktree with the ladder's rung on a subvolume repository,
asserts that the folder the snapshot became carries the source subvolume's birth time,
and puts a hidden process halfway between the source's birth time and the registration's,
with a second arm that starts it after the registration.

Red on `main`'s code,
and kept as `keep/rented-test-red-btrfs-snapshot-2026-12-02T0856.log`:

```text
Starting 1 test across 1 binary (12149 tests skipped)
    FAIL [   1.284s] (1/1) monochromatic-git-policy-cli worktree::worktree_removal_second_look::tests::btrfs_a_worktree_made_as_a_snapshot_is_judged_by_when_the_worktree_was_made
  assertion `left == right` failed: a process that started before the worktree was made proves nothing about it, so a landed worktree goes
    left: Some("process 6666 (which the kernel no longer shows, having ended) belongs to this account, and hides its working folder, ...")
   right: None
     Summary [   1.296s] 1 test run: 0 passed, 1 failed, 12149 skipped
```

That failure is reached only after the control's two assertions on the birth times hold,
so it is a controlled confirmation of the issue's working explanation.

Green,
the same two controls with their modules,
kept as `keep/rented-test-green-359-tests-worktree-modules-and-source-guard-2026-12-02T0934.log`,
and again after the first merge of `main`,
kept as `keep/rented-test-green-modules-after-the-first-merge-2026-12-02T1004.log`:

```text
Summary [  22.061s] 359 tests run: 359 passed, 11792 skipped
Summary [  22.770s] 359 tests run: 359 passed, 11797 skipped
```

One run of Control B was stopped before it started any test,
because the word I typed as its filter (`...is_judged_when...`) is not a substring of its name,
so it would have run nothing at all.
Its log is `keep/rented-test-stopped-a-mistyped-filter-matched-nothing-2026-12-02T0854.log`,
and it proves nothing.

## The change

`worktree_removal_second_look.rs`:

- the call passes `worktree_age(admin)` where it passed `age_of(worktree)`,
  so the time is the registration's own birth time,
  read through `crate::lock_birth_times::birth_time_of`,
  which is the one reader of a birth time this crate already has;
- `worktree_age` replaces `age_of`,
  and the folder's `statx`/`STATX_BTIME` call and its `cfg(not(target_os = "linux"))` twin are both deleted,
  because `birth_time_of` reads no `statx` this file owns and already answers `None` where no time is recorded.

`worktree_process_inside.rs` gains one private field,
`made_time_known: bool`,
on `WorkingProcess`,
and the two reasons about a process this account cannot see into choose one clause by it:

- `nothing shows it started before this worktree was made`,
  when the records named a time;
- `nothing shows when this worktree was made`,
  when they did not.

A worktree whose made time nothing reads is kept either way,
so the decision is unchanged and only the words a person reads are.

### What this round took from the branch the issue names

Read with `git log --format=%H origin/main..origin/<branch>` and `git diff origin/main...origin/<branch>`.

- the reading itself,
  that the made time is the registration's birth time and never the worktree folder's;
- the sentence a worktree with no readable made time gets,
  and the fact that it is still kept;
- the btrfs control,
  which makes the worktree with the ladder's own rung and states what the folder carries;
- the SPEC passage's substance:
  which record the time is read from,
  why the folder's own birth time is not it,
  and that an unrecorded time keeps the worktree.

### What this round left, and why

- the second record the branch reads,
  the worktree's own `.git` file,
  and its `min` of the two.
  That file lives inside the worktree's folder,
  which the snapshot rung replaces whole,
  so what the rung writes there and when is a property of the rung that neither the branch nor this round measured.
  The registration is enough:
  it is written as Git adds the worktree,
  in the repository's own Git directory,
  and no snapshot of a checkout reaches it;
- the branch's reason for the earlier of two (`git worktree repair` re-making the registration),
  which no run has met,
  so it loses nothing here and costs the smaller function;
- the branch's `MadeTime` enum,
  which two reasons read:
  one private `bool` says the same thing;
- the branch's `panic!` in the control's no-step runner:
  this round gives the rung an error instead,
  which the control's own `is_subvolume_root` assertion then catches;
- the branch's `git worktree move` and `repair` passage,
  which the fix does not rest on;
- the branch's figures from its own machine,
  which this round cannot confirm and replaces with the issue's own 2026-11-13 reading.

Nothing of the branch was merged and nothing of it was deleted:
its four commits stand on `origin` as they were.

## The README and SPEC passages

`SPEC.md`,
in the paragraph that says what the commit service proves again before it destroys anything,
after "The registration the record names must still be the one standing beside that path":

```text
 The time a worktree was made decides every process whose working folder or descriptor table this account may not
 read,
 and it is read from the record Git wrote as it added that worktree:
 the birth time of the registration under `<common Git directory>/worktrees`
 (`src/native/worktree/worktree_removal_second_look.rs`,
 `worktree_age`).
 The worktree folder's own birth time is never that time.
 A btrfs snapshot keeps the birth time of the subvolume it was taken from,
 ...
 A file system that records no birth time for it says nothing,
 and the worktree is then kept as it is kept when a process's own start cannot be read.
```

`README.md`,
in the bullet that lists what keeps a landed worktree,
after the sentence about a program that spawns a wrapped merge with a linked worktree as its own working folder:

```text
   a process that belongs to this account and hides its working folder is judged by when the worktree was made,
   which is the birth time of the registration Git wrote as it added it,
   never the birth time of the worktree's own folder,
   which a snapshot keeps from the subvolume it was taken from:
   a worktree made as a snapshot therefore does not read as old as the checkout it came from;
```

## Lines of code added and removed outside test files

The figures are this change's own,
from `git diff --numstat` of `52190dde21` against `543be57e85`,
which is the tree that change was written on,
for the files that are not test files:

- `src/native/worktree/worktree_removal_second_look.rs`:
  29 added and 43 removed;
- `src/native/worktree/worktree_process_inside.rs`:
  55 added and 17 removed;
- `SPEC.md`:
  25 added and 1 removed;
- `README.md`:
  19 added and 2 removed.

So Rust outside test files is 84 lines added and 60 removed.
A diff of whole files against `22fbd921e8` after the three merges reads more than that in `README.md` and `SPEC.md`,
because those merges brought other rounds' lines into both files.
Counted as `tokei` counts code,
the two files held 411 code lines before the change and 414 after it,
so the change adds 3 code lines net and leaves the doc lines where they were at 33.
Test files are exempt and hold 443 added and 2 removed.

The package's budget figure,
from the guide's own command,
measured on this branch on 2026-12-02:
334,831 code lines in 2,642 files,
against the owner's ceiling of about 500,000.

### What this round cut, and why nothing needs it

- `age_of` with its `statx`/`STATX_BTIME` read and its platform twin,
  17 code lines with their docs.
  One place called it,
  and that place now reads the registration through `birth_time_of`.
  `git grep age_of` over every ref on `origin` finds that name in other modules only,
  and never in a caller this change left behind.
- The branch's second record with its `min`,
  and its `MadeTime` enum:
  neither is a state a run has met,
  and the registration alone answers the question.

### What this round refactored

Nothing beyond that cut.
The two reasons now build one clause from one `let` instead of one long `format!` each,
which is the same sentence a reader met.

## The package's four checks on the rented machine

Every call ran on the round's machine,
with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`,
in its own capped scope,
and the name each log is kept under is given beside it.

- `native:rented:check`,
  which is `cargo check --locked --offline --all-targets`:
  exit 0,
  after the first merge of `main`,
  kept as `keep/rented-check-green-after-the-first-merge-2026-12-02T0947.log`,
  where the crate is `0.6.1-alpha.60`.
- `native:rented:clippy`,
  which is `cargo clippy --locked --offline --all-targets -- -D warnings`:
  exit 0,
  kept as `keep/rented-clippy-green-after-the-first-merge-2026-12-02T0952.log`,
  and once before that merge as `keep/rented-clippy-green-before-the-first-merge-2026-12-02T0938.log`.
- `native:rented:test` with four filters,
  which are `worktree_removal_second_look::tests`,
  `worktree_process_inside::tests`,
  `worktree_landed` and `source_guard::`:
  exit 0,
  `Summary [22.061s] 359 tests run: 359 passed, 11792 skipped` and then `11797 skipped` after the merge.
- `native:rented:test:binary` with the filter `landed`:
  exit 0,
  `Summary [7.505s] 10 tests run: 10 passed, 1451 skipped`,
  kept as `keep/rented-test-binary-landed-green-2026-12-02T0956.log`.
  That filter names the target's landing controls and not the sweep,
  so those ten show the target builds and runs and do not exercise this change.

The last run of the three lib checks after the second merge of `main` is kept as
`keep/rented-checks-after-the-second-merge-2026-12-02T1018.log`,
and its statuses are given at the end of this file.

The four checks the guide requires after a change to the crate are the four above,
and the modules the change touches are the two whose filters ran.
The whole library suite was not run,
and why is said below.

## Every failure of every run, with its kept log

- `keep/rented-machine-check-first-call-compile-error-2026-12-02T0843.log`:
  `error[E0063]: missing field made_time_known in initializer of WorkingProcess`,
  because the field was added before the test file that builds one was updated.
  Mended in the same call's tree,
  and the log is kept as it ran.
- `keep/rented-test-stopped-a-mistyped-filter-matched-nothing-2026-12-02T0854.log`:
  a call I stopped,
  because its filter could not match its control's name.
- `keep/rented-test-provider-500-on-the-listing-2026-12-02T0918.log`,
  and `keep/rented-test-provider-500-on-the-listing-second-call-2026-12-02T0922.log`:
  `OVHcloud GET /v1/cloud/project/<project>/instance answered 500`,
  three reads of the listing failed,
  and the documented workaround is the same call again.
  The third call answered,
  and the machine was untouched by the two.
- `keep/rented-test-green-modules-first-run-one-wrong-made-time-2026-12-02T0903.log`:
  one expected answer in `worktree_process_inside_tests.rs` carried the other value of `made_time_known`,
  `left: Some(WorkingProcess { ... made_time_known: true ... })` against `right: ... false ...`.
  Mended,
  and the module ran green in the next call.
- `keep/rented-test-green-modules-second-run-a-typo-in-the-test-file-2026-12-02T0928.log`:
  `error[E0425]: cannot find value truee in this scope`,
  from a script of mine that replaced `false` with `true` in a five-character value.
  Mended,
  and the module ran green in the next call.
- `keep/rented-probe-birth-times-first-arm-failed-2026-12-02T1400.log`:
  the first birth-time probe,
  whose last arm answered `ERROR: Not a Btrfs subvolume: Invalid argument`.
  Its READ-1 to READ-3 agree with the second probe's.

## Which `main` the work rests on, and what the merges brought

The branch was made from `main` at `22fbd921e8` (2026-12-02T08:03:56-05:00),
and every measurement and red run above is against that commit.

Two merges of `main` came after the change:

- `3a6cafb06d` merged `main` at `c0191d8a0f`,
  which brought into the files this change touches 17 added lines in `README.md` and 9 in `SPEC.md`,
  all of them another round's text about the ignored-state copies a worktree is owed.
  Nothing came into the two Rust files or their tests.
- `4af5065fb8` merged `main` at `6c89154697`,
  which brought 17 more added lines in `README.md` and 9 in `SPEC.md`,
  from the issue 6380 round.
  Nothing came into the two Rust files or their tests.
- `a640d6a151` merged `main` at `0cbbc41348`,
  which brought 8 added lines in `README.md` and 23 in `SPEC.md`,
  from the issue 6296 round and the prewarm round's record.
  Nothing came into the two Rust files or their tests.

A fourth merge came after the checks of the third one,
and it is the tree this branch ends on:
`c19f209623` merged `main` at `d4ac995b68`,
which brought 21 added lines in `README.md` and 17 in `SPEC.md` from the issue 6353 round.
Nothing came into the two Rust files or their tests,
so the checks of the third merge still describe the code this branch ends with;
no further machine run was made after it,
and that is the one place this round's checks are older than its tree.

The passages this change wrote stand after all four merges:
`SPEC.md` line 3983 and `README.md` line 1681.

## The issue's sentences, one by one

1. "After a branch lands,
  the wrapper's sweep removes the worktree that held it,
  unless a process of the account that hides its working folder started before this worktree was made
  could still be inside it."
  True,
  and unchanged:
  the sweep keeps such a worktree and now asks that question of a time the worktree really has.
2. "The wrapper reads the worktree's age from its folder's birth time (`age_of` ... line 293 on `main` at `d7fb9bdf38`,
  through `statx` with `STATX_BTIME`;
  it still reads the folder's birth time there)."
  True of `main` at `d7fb9bdf38` and of `main` at `22fbd921e8`,
  where the lines are 161 and 322.
  False of this branch,
  where `age_of` is gone.
3. The same sentence read as a cause:
  this round's two controls hold it,
  red on `main`'s code and green after the change.
4. The notice of 2026-11-13 said that the branch:
  "is now on main:
  process 5289 belongs to this account,
  hides its working folder,
  and nothing shows it started before this worktree was made."
  That sentence is still the one `main` prints inside a longer line,
  and still the one this branch prints when the records name a made time.
  The reading of 2026-11-13 itself is the issue's measurement and this round did not repeat it.
5. The issue says that process 5289 was the account's `systemd --user` manager,
  that the worktree's record under `.git/worktrees` was born at 20:16:28,
  and that its folder carried the birth time 2026-11-08 03:33:27,
  and that thirteen of fourteen folders carried one birth time to the millisecond.
  The issue's own measurement,
  not repeated here.
6. "The reading was not confirmed by a controlled run:
  the working explanation is that a worktree made as a btrfs snapshot keeps its source folder's birth time."
  Confirmed now:
  a snapshot carries the source's birth time to the nanosecond,
  and a control makes the wrapper's own rung produce exactly that state and fails on `main`.
7. The issue says the landed worktree is kept for ever and with it its build tree,
  of about 1.5 to 8 GiB each,
  and that no data is lost.
  True while the defect stands,
  and it is the cost this change removes for snapshot-made worktrees.
  No build tree's size was measured here.
8. The issue says the fix branch is not merged and that no open issue names this defect.
  Read and partly taken,
  and neither merged nor deleted.
9. "What would settle it ... show,
  on a worktree made the way the wrapper makes one today,
  whether the folder's birth time is the source's or the add's,
  and,
  if it is the source's,
  to compare the process's start time with a time the worktree really has,
  which is the registration record."
  Done:
  it is the source's for a snapshot-made worktree,
  the registration's birth time is the add's,
  and this branch compares the process with that time.

So every sentence of the issue holds on this branch,
and `52190dde21` carries `Closes #6441`.

What stays open and is no part of the issue's text:
the question the crate's module doc keeps for the owner,
that a process which started before the worktree can change into it afterwards,
is unchanged,
and this change makes no answer to it.

## What this round did not verify, and why

- **No end-to-end sweep.**
  Both controls make the sweep's state in process and call `why_the_worktree_stays` with a table they wrote.
  A real wrapped merge removing a worktree the wrapper made on btrfs was not run,
  so that claim rests on the control and the one code path it covers.
- **The branch's `repair` reading.**
  This round read the `move` arm once on btrfs and no `repair`,
  and the change does not rest on either.
- **The workstation's ZFS clone route.**
  No dataset clone was made,
  so this round cannot say what birth time such a folder carries.
  The fix removes the folder's birth time from the question on every filesystem.
- **A real filesystem without birth times.**
  The state is covered by a control arming the crate's own `BirthTimes::Hidden` hook,
  and no such filesystem was read here.
- **The whole library suite**,
  and why is in the next section.

## What this round chose that its brief did not decide

- **One record,
  not two.**
  The made time is the registration's birth time only.
  Not taken:
  the branch's worktree `.git` file and its `min` of the two reads.
  What that costs:
  a filesystem that records no birth time for a `.git/worktrees` directory,
  but does for a file beside the checkout,
  keeps the worktree although the file might have named a time,
  and that loses no work.
- **A private `bool` instead of the branch's `MadeTime` enum**,
  one fewer public shape for the same two sentences.
- **The btrfs-free control is the folder-first one**,
  because the quoted reading asks for a second control the crate's fixtures can hold,
  and that one needs no mount.
- **`test:binary` filtered by `landed`**,
  not the whole target:
  the target's other controls start the built executable and none reads this change.
- **The whole suite is not run**,
  per the package's own guide,
  "A round runs the modules it touched,
  its guest arms where its brief asks for them,
  and the controls its brief asks for,
  red and green".

## What this round did not run, and why

- The whole-library suite and the executable's whole target,
  for the reason above.
- `native:test:host:btrfs` on this workstation,
  whose home is on ZFS,
  so its btrfs controls refuse.
- The ZFS guest arms,
  the four `ssh_terminal` controls and the taskless walk's two controls,
  none of which reads this change and each of which needs a guest or a ZFS fixture root.
- Mutation campaigns,
  which the project has paused.
- Nothing was released and no workflow was dispatched.

## The last merge, and the checks after it

`4af5065fb8` merged `main` at `6c89154697` and changed nothing in the two Rust files or their tests.
After it,
one call ran the three lib checks on the round's machine,
and its whole output is `keep/rented-checks-after-the-second-merge-2026-12-02T1018.log`:

- `native:rented:check` exits 0,
  and its log ends `Finished dev profile [unoptimized + partial debuginfo] target(s) in 44.90s`;
- `native:rented:clippy` exits 0,
  and its log ends `Finished dev profile [unoptimized + partial debuginfo] target(s) in 1m 01s`;
- `native:rented:test` with the four filters exits 0,
  and its log says `Summary [22.446s] 359 tests run: 359 passed, 11804 skipped`.

The same three checks ran again on a machine of the round's own after the third merge,
in one call whose whole output is `keep/rented-checks-after-the-third-merge-2026-12-02T1040.log`:

- `native:rented:check` exits 0,
  and its log ends `Finished dev profile [unoptimized + partial debuginfo] target(s) in 1m 51s`;
- `native:rented:clippy` exits 0,
  and its log ends `Finished dev profile [unoptimized + partial debuginfo] target(s) in 1m 31s`;
- `native:rented:test` with the four filters exits 0,
  and its log says `Summary [21.683s] 359 tests run: 359 passed, 11810 skipped`.

`mise run //package/git-policy/cli:format:rust -- --check` exits 0 on the merged tree.
The repository's linter,
run from the worktree's root on every file this change touched,
reports nothing on a line this change wrote:
the two Rust files and their tests hold none,
`SPEC.md` and `README.md` hold only warnings in other rounds' text,
and this file holds none.

## No process, unit, container or guest of mine is left

- The two machines of the round's own prefix are gone:
  `native:rented:destroy` answered that each is destroyed and nothing of it is left,
  and `mise exec -- mvm --backend ovh list --prefix ya-` answers `no VM begins this round's prefix`.
- Every call ran in its own `systemd-run --user --scope` in `agent-work.slice`,
  so each ended with the call that started it.
- No container was started by this round.
- No process of this round stands:
  a walk of every process whose working folder is this worktree lists only this round's own agent process,
  which the launcher started and ends with the run,
  and no unit named after this round is running beyond that launcher's own unit.

Unapproved and non-final:
the owner declares completion.
What was done and checked stands above.
What is open is the miss the crate's module doc names for the owner,
and the whole-library run this round did not make.
