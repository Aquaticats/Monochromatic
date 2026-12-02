# The landed sweep ages a worktree by the records Git wrote, not by the folder's birth time, 2026-12-02

Unapproved and non-final:
 the owner declares completion.
What stands here is what one round did for issue 6441,
 written before the change and brought up to date after every step.

## What this round is for

Issue 6441 says the landed-worktree sweep keeps a worktree the wrapper made as a snapshot,
 because the sweep judges a process that hides its working folder by the birth time of the worktree's folder,
 and a btrfs snapshot keeps the birth time of the subvolume it was taken from.
The quoted reading that sized this round
 (`ROUND`,
 because a real run met the defect on 2026-11-13)
 adds that `main` still ages a worktree by its folder,
 and asks for one measurement first:
 on a worktree made the way the wrapper makes one today,
 is the folder's birth time the source's or the add's?

## Step 1: what stands on `main`, and where the quoted reading was right

`main` is `22fbd921e8` (2026-12-02T08:03:56-05:00).
`package/git-policy/cli/src/native/worktree/worktree_removal_second_look.rs` on it reads:

- line 161: `if let Some(working) = process_working_inside(worktree, admin, look.proc_root, age_of(worktree))`,
  so the age the sweep judges a process this account cannot see into is the worktree **folder's** own;
- line 322: `pub(crate) fn age_of(directory: &Path) -> Option<Duration>`, under `#[cfg(target_os = "linux")]`,
  which calls `libc::statx` with `libc::STATX_BTIME` (line 333) on that folder and answers
  `SystemTime::now().duration_since(made)`;
- line 353: the `#[cfg(not(target_os = "linux"))]` twin that answers `None`.

`worktree_process_inside.rs` on `main` takes that age as `worktree_age: Option<Duration>` (line 272) and decides a
process whose working folder and descriptor table cannot be read by it (`could_be_working_inside`, line 467, through
`started_before`, line 574): a process older than the folder is taken to be outside the worktree.

So the quoted reading's first sentence holds word for word: `main` still ages a worktree by its folder's birth time,
and the lines it names are the lines that do it.

The reading was right in four more places and wrong or narrow in three:

- right: the notice it quotes is built from a sentence that still exists in `main`'s words
  (`worktree_process_inside.rs`, `WorkingProcess::why`): `nothing shows it started before this worktree was made`.
  What `main` prints today is longer, naming the program the kernel shows, what the kernel refuses and the way on;
  the sentence the issue quotes is inside it.
- right: the branch `fix/git-policy-cli-landed-worktree-made-as-a-snapshot-is-not-kept-because-of-a-process-older-than-it`
  is four commits ahead of `main` (`da90cd499f`, `567375cba6`, `a73298e117`, `cd1becbe05`), 14,494 commits of `main`
  missing, and a dry merge of it into `origin/main` (`git merge-tree --write-tree --name-only origin/main <branch>`)
  conflicts in exactly four paths: `worktree_process_inside.rs`, `worktree_process_inside_tests.rs`,
  `worktree_removal_second_look.rs` and `worktree_removal_second_look_tests.rs`; its `SPEC.md` hunk auto-merges.
- right: the route the wrapper takes on a volume that can snapshot is still the snapshot rung.
  `worktree_snapshot.rs` on `main` makes the destination a btrfs subvolume snapshot of the source
  (`fs_btrfs_ioctl::snapshot_create_at`) and swaps it into the directory `git worktree add --no-checkout` made.
  So the folder the sweep reads is a snapshot's, and the defect applies to every worktree the wrapper makes on btrfs.
- narrow: the reading says a control that needs a btrfs subvolume runs "on a rented machine, or a container given one".
  A rented machine has one: its preparation formats a 16 GiB image and mounts it at
  `/home/ubuntu/git-policy-cli-rented/btrfs-fixture` with `user_subvol_rm_allowed`, and the action's script exports
  `CLI_GIT_TEST_ROOT` as that path (`bin/native-rented-machine-prepare.ts`, `RENTED_BTRFS_ROOT`).
  The container gate does not: its fixture root is a tmpfs, and the image sets `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`
  (`bin/native-test-containerfile.ts`), under which such a control prints `BTRFS CONTROL NOT RUN` and passes.
  So the btrfs control runs on the rented machine and in `native:test:host:btrfs`, and nowhere else.
- right, and it is the control this round could hold without any btrfs volume: a folder whose birth time is earlier
  than the worktree's registration. Git makes the folder and writes the registration a moment later, so the window
  exists on every filesystem that records birth times, just in milliseconds; a directory a control makes first widens
  it. Measured on this workstation's own Git (`/usr/bin/git`, through the wrapper):
  `folder-born 2026-12-02 08:28:33.395441023 -0500`, `registration-born 2026-12-02 08:28:34.613435687 -0500`,
  so `git worktree add` did add into an empty directory a control had made.
- wrong: nothing in the quoted reading says what the sweep does when the records name no made time;
  `main`'s module doc already answers it (the worktree stays), and this round keeps that answer.

The reading named no decision that forbids the change: `doc/decision/` and `doc/planning/` hold no rule about which time
a worktree's age is read from, and the owner's answer recorded for issue 6824 in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
("Issue 6824, the landed sweep reads a copied mount namespace as another folder") keeps a process the wrapper cannot
place, which is the direction this change goes too: a made time it cannot read keeps the worktree.

## Step 2: the controls, red before the change

Two controls are committed red in `543be57e85`,
which holds `worktree_removal_second_look_tests.rs` and nothing else,
so the tree that run was made from is `main`'s code with those two controls in it.
Both are in the crate's fixtures and in one file.

**Control A, `a_worktree_whose_folder_is_older_than_its_registration_is_judged_by_the_registration`
(`worktree_removal_second_look_tests.rs`).**
It needs no btrfs volume: it makes an empty directory, waits 1.2 s, and lets Git add a worktree into it,
so the worktree's folder is born before its registration on any filesystem that records birth times.
A process table holds one process this account cannot read into, started halfway between the two birth times,
and the control says the sweep must remove the worktree;
the second arm starts the same process after the registration and says the sweep must keep it.

Red, kept in `keep/rented-test-red-a-worktree-whose-folder-is-older-than-its-registration-2026-12-02T0852.log`,
run as `native:rented:test -- ya-r1 is_judged_by_the_registration` on `ya-r1` on 2026-12-02:

```text
Starting 1 test across 1 binary (12149 tests skipped)
FAIL [1.240s] monochromatic-git-policy-cli worktree::worktree_removal_second_look::tests::a_worktree_whose_folder_is_older_than_its_registration_is_judged_by_the_registration
assertion `left == right` failed: a process that started before the worktree was made proves nothing about it, so a landed worktree goes
  left: Some("process 6767 ... and nothing shows it started before the worktree was made, so it may be working in it. ...")
  right: None
Summary [1.254s] 1 test run: 0 passed, 1 failed, 12149 skipped
```

**Control B, `btrfs_a_worktree_made_as_a_snapshot_is_judged_by_when_the_worktree_was_made`.**
It needs a btrfs fixture root, so it runs on the rented machine (its preparation mounts one) and in
`native:test:host:btrfs`, and prints `BTRFS CONTROL NOT RUN` and passes everywhere else.
It makes the worktree with the ladder's own rung on a subvolume repository, asserts that the folder the snapshot became
carries the source subvolume's birth time, and puts a hidden process halfway between the source's birth time and the
registration's; the second arm starts it after the registration.

Red, kept in `keep/rented-test-red-btrfs-snapshot-2026-12-02T0856.log`.

One run of Control B was stopped before it started its tests, because the word I typed as its filter
(`...is_judged_when...`) is not a substring of its name and would have run no test at all;
that run's log is `keep/rented-test-stopped-a-mistyped-filter-matched-nothing-2026-12-02T0854.log` and it proves nothing.

## Step 3: the change, and what the unmerged branch still offers

`main`'s `worktree_removal_second_look.rs` now reads:

- `worktree_age(admin)` where it read `age_of(worktree)`, so the time comes from the registration's own birth time
  through `crate::lock_birth_times::birth_time_of`, the one reader of a birth time this crate already has;
- `worktree_age` in place of `age_of`, with the platform twins gone: the folder's `statx`/`STATX_BTIME` call and its
  `cfg(not(target_os = "linux"))` twin are both deleted, because `birth_time_of` reads no `statx` this file owns and
  already answers `None` where no time is recorded.

`worktree_process_inside.rs` gains one private field, `made_time_known: bool`, on `WorkingProcess`, and the two reasons
about a process this account cannot see into choose one clause by it: `nothing shows it started before this worktree was
made` when the records named a time, and `nothing shows when this worktree was made` when they did not. A worktree whose
made time nothing reads is kept either way, so the decision is unchanged and only the words a person reads are.

**What this round took from `fix/git-policy-cli-landed-worktree-made-as-a-snapshot-is-not-kept-because-of-a-process-older-than-it`**
(`git log --format=%H origin/main..origin/<branch>` and `git diff origin/main...origin/<branch>`):

- the reading itself: the made time is the registration's birth time, never the worktree folder's;
- the sentence a worktree with no readable made time gets, and the fact that it is still kept;
- the btrfs control, which makes the worktree with the ladder's own rung and states that the folder the snapshot became
  carries the source's birth time;
- the SPEC passage's substance: which record the time is read from, why the folder's own birth time is not it, and that
  an unrecorded time keeps the worktree.

**What this round left, and why:**

- the second record the branch reads, the worktree's own `.git` file, and its `min` of the two. That file lives inside
  the worktree's folder, which the snapshot rung replaces whole; what the rung writes there and when is a property of the
  rung, and neither the branch nor this round measured it. The registration is enough: it is written as Git adds the
  worktree, in the repository's own Git directory, and no snapshot of a checkout reaches it;
- the branch's reason for taking the earlier of two (`git worktree repair` re-making the registration). No run has met
  that state, so it loses nothing here (`SZ1`) and costs the smaller function;
- the branch's `MadeTime` enum, which two reasons read: one private `bool` says the same thing;
- the branch's `panic!` in the control's no-step runner: an error the rung records as its fallback, which the control's
  own `is_subvolume_root` assertion then catches;
- the branch's `git worktree move` and `worktree repair` passage in the SPEC, which this round's probe read once (a move
  kept the registration's birth time, READ-4) and which the fix does not rest on;
- the branch's figures from its own machine ("157 of the 172 worktree folders carry one birth time"), which this round
  cannot confirm and replaces with the issue's own 2026-11-13 reading.

Nothing of the branch was merged and nothing of it was deleted:
the branch and its four commits stand on `origin` as they were.

## Step 4: the README and SPEC passages

`SPEC.md`, in the paragraph that says what the commit service proves again immediately before it destroys anything,
after "The registration the record names must still be the one standing beside that path, which is what the next
paragraph says the record carries.":

```text
 The time a worktree was made decides every process whose working folder or descriptor table this account may not
 read,
 and it is read from the record Git wrote as it added that worktree:
 the birth time of the registration under `<common Git directory>/worktrees`
 (`src/native/worktree/worktree_removal_second_look.rs`,
 `worktree_age`).
 The worktree folder's own birth time is never that time.
 ...
 A file system that records no birth time for it says nothing,
 and the worktree is then kept as it is kept when a process's own start cannot be read.
```

`README.md`, in the bullet that lists what keeps a landed worktree, after the sentence about a program that spawns a
wrapped merge with a linked worktree as its own working folder:

```text
   a process that belongs to this account and hides its working folder is judged by when the worktree was made,
   which is the birth time of the registration Git wrote as it added it,
   never the birth time of the worktree's own folder,
   which a snapshot keeps from the subvolume it was taken from:
   a worktree made as a snapshot therefore does not read as old as the checkout it came from;
```

## Step 5: the issue's sentences, one by one

Not yet written.

## The package's four checks on a rented machine

Not yet written.

## Lines of code added and removed outside test files

Not yet written.

## Every file this round touched, and why

Not yet written.

## What this round did not verify, and why

Not yet written.

## What this round chose that its brief did not decide

Not yet written.

## What this round did not run, and why

Not yet written.

## No process, unit, container or guest of mine is left

Not yet written.
