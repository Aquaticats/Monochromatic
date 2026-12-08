# Survey of the fault sweeps' "unrecovered" red: one brief

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report on the night of 2026-12-07;
the coordinating session copied it here at the clock reading 2026-12-07T23:27:44-05:00,
without its section on the state of the machine,
with home paths shortened.

- Its one brief is queued,
  with a note the session added:
  the wrapper has a pack writer of its own (`src/native/commit/commit_objects_pack.rs`),
  and a pack of the wrapper's own left half written is the wrapper's leftover,
  which the read must still report.
- The logs this report reads stood in another round's scratch folder and expire with it;
  the counts quoted here are what is kept of them.
- Where this report names a file under `keep/`,
  the probes' scripts and their logs stand beside this page in one text file,
  under this page's name with a suffix.

Unapproved and non-final.
Written 2026-12-07T23:18:05-05:00 by the round
`survey-briefs-for-find-why-a-service-killed-at-a-system-call-sometimes-leaves-the-repository-unrec-of-2026-12-07-night`.
The owner declares completion.
This round read and wrote nothing outside its worktree's reads and its scratch folder's `keep/`:
it changed no file of the repository and committed nothing.
It built nothing and ran no test of the repository.

## The brief this round writes

1.
`git-policy-cli-a-kill-sweep-reads-an-unrecovered-repository-by-the-wrappers-own-leftovers-not-by-a-killed-gits-temporary-packs`
(kind `wrapper-rented`,
branch type `fix`,
126 characters of name).
Its one thing:
a red of the fault sweeps no longer reports a file Git's own packing wrote as a leftover of the wrapper,
and every leftover the wrapper owns still fails the same read.
It is sized `fix with a control`,
because a real run met the state (below) and what it costs is a whole run's verdict.
It waits for nothing.

## What the logs hold

The logs are the lock-pass round's,
under `~/temp/agent/git-policy-cli-the-lock-pass-no-longer-reports-a-lock-a-live-git-wrote-itself-scratch/keep/logs/`,
which expires a day after its last change.
The counts below are that folder's own summary lines,
read with `rg --line-number 'Summary'`:

- `rented-binary-whole-target-once-after-the-change-and-merge-b294a57b06.log`:
  `1557 tests run: 1550 passed (4 slow), 7 failed, 4 skipped`.
- `rented-binary-whole-target-on-main-d8b360545b-baseline.log`:
  `1556 tests run: 1552 passed (5 slow), 4 failed, 4 skipped`.
- `rented-binary-the-seven-failing-modules-on-main-d8b360545b.log`:
  `82 tests run: 76 passed, 6 failed, 1478 skipped`.

For each red member,
which kill of how many,
at which call,
what it printed,
and what it printed when it passed:

- `fault_trace::a_service_killed_at_each_pwrite64`,
  one of five kills,
  case `service-kill-pwrite64-1`,
  `garbage: 2`,
  `packs: 3`,
  pack directory of three real packs beside `multi-pack-index.lock` and `multi-pack-index~pid.lock`,
  no temporary pack in it;
  its `first run said:` is empty,
  so the commit landed.
- `fault_trace::a_service_killed_at_each_rename`,
  one of twelve,
  case `service-kill-rename-4`,
  `garbage: 2`,
  three real packs beside `tmp_pack_pHtaa2`,
  `tmp_idx_wrqLBB`,
  `tmp_rev_aWNzhb` and `.tmp-126738-pack-f4d6da9f2a317563127d598c35978057efc53a76.idx` with its `.pack` and `.rev`.
- `fault_trace::storage_that_fails_during_a_commit`,
  one of forty-six faults of five calls (`write` 29,
  `pwrite64` 5,
  `fsync` 1,
  `rename` 12,
  `renameat2` 6),
  case `io-error-write-8`,
  `garbage: 2`,
  `.tmp-158278-pack-2429fcb6baceb26a01853f7e28e27f39f2ae8d61.pack`,
  `tmp_idx_2q3Je1` and `tmp_rev_4wrszv`;
  its first run said the service could not finish the commit and nothing in the repository changed.
  This one needs no kill:
  the control's own `EIO` fault broke the write.
- On `main`,
  the same assertion:
  `chmod` one of six (`service-kill-chmod-2`,
  `tmp_pack_V95l3j`,
  `tmp_idx_TRryn5`,
  `tmp_rev_q0QShg`),
  `ftruncate` one of four (`service-kill-ftruncate-1`,
  `tmp_pack_pfCCAU`,
  `tmp_idx_bG7KYL`),
  `unlink` one of twelve of a call made fifteen times (`service-kill-unlink-1`,
  `multi-pack-index.lock` and `pack-c8873425517b8a793f8507299d7852d8b67ca2a5.mtimes` beside four real packs),
  each `garbage: 2`.
- When one of these members passes it prints nothing:
  a sweep prints only the cases that failed,
  so no passing run of these members put any word in these logs.
- The same whole run had one more red beside these,
  `fault_limits::a_memory_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository`,
  and it is a different state:
  its message is `1 of 11 limits left the repository unrecovered:` over `as-wrapper-59: unexpected exit 101` with the wrapper's own `no thread could be started` refusal,
  so a refused thread and not a pack count (`panicked at src/native/binary/binary_fault_limits_tests.rs:485:5`).
  It passed in that run's baseline on `main` and in the narrow run.
  Issue 6656,
  open,
  names that class (`Four native_binary controls fail at their own bounds when the host has no available memory`),
  so this round does not fold it into the brief.

Whether the reds share one state:
yes,
in the sense that matters,
and it is one line of one helper.
Each prints the `git count-objects -v` count above zero over `.git/objects/pack`,
and none prints an entry in `.git/cli-git-transactions`,
an `.git/index.lock`,
a folder under `.git/monochromatic-git-policy-cli/shadow` or a `.keep`,
because `assert_nothing_left` returns at its first failure.
They are not one state in what the garbage is made of:
one case's count is over locks and `.mtimes` files a `multi-pack-index` write leaves,
the others' over `tmp_pack_*`,
`tmp_idx_*`,
`tmp_rev_*` and `.tmp-<pid>-pack-*` files a repack leaves.
Which file the second of the `unlink` case's two garbage files is,
this round cannot say:
its pack directory lists one lock and one `.mtimes` file and nothing else the count would take.

## What "unrecovered" asserts, and how the harness knows the service ended

The two service sweeps report at `package/git-policy/cli/src/native/binary/binary_fault_trace_tests.rs:703` (`sweep_service_call`) and `:641` (`sweep_service`).
Both report the verdict of `verify_recovery_with` (`package/git-policy/cli/src/native/binary/binary_fault_support.rs:398`),
and its last step at `:457` is `assert_nothing_left` (`package/git-policy/cli/src/native/binary/binary_commit_tests.rs:197`),
which asks,
in this order,
no entry in `.git/cli-git-transactions`,
no `.git/index.lock`,
no folder under `.git/monochromatic-git-policy-cli/shadow`,
`garbage: 0` from `git count-objects -v` (`:236`),
and no `.keep` in `.git/objects/pack`.
Before that line the same function asks that the next command succeeds,
that the branch holds one commit with `A  a.txt` staged or two commits with a clean status,
that `git fsck --strict --no-dangling` passes,
and that a further file stages and commits.
So "unrecovered" here means:
the repository took every one of those steps,
and only the pack directory's garbage count was not zero.

How the harness ends the service before it reads:
`service_case` (`binary_fault_trace_tests.rs:491`) runs the commit,
then `end_the_pressure` (`package/git-policy/cli/src/native/binary/binary_fault_run.rs:439`),
then calls the recovery function.
`end_the_pressure` resets the launch and calls `stop_all` (`package/git-policy/cli/src/native/binary/binary_support_fixture_services_of_the_worktrees.rs:296`),
which for each service calls `kill_with_everything_it_started` (`package/git-policy/cli/src/native/binary/binary_support_fixture_service.rs:135`):
SIGTERM to the service,
up to two seconds of waiting,
SIGKILL to the process group,
`child.kill()`,
`child.wait()`.
`child` is the tracer forward,
not the service,
and the group signal reaches the service's own children,
which is why the kill is written the way it is (`:122` to `:134`).
So the direct child is reaped,
and the rest of the group is signalled but not waited for.
What is left for the read to see is the files a killed writer had already written;
whether a writer was still alive at the read is not settled by reading,
and the brief's step 2 asks the round to measure it.

## What the product recovers, and whether a state the logs show is one it does not cover

The product's own reading of what a stopped Git child leaves is `package/git-policy/cli/SPEC.md:16961` to `:16968`,
and it is about the wrapper's own stop with the wait `CLI_GIT_CHILD_WAIT_SECONDS`.
Nothing in the product sweeps `.git/objects/pack`.

Measured by this round on the repository's own Git (`git version 2.56.1`),
read without the installed wrapper,
with the scripts and logs in `keep/`:

- `git count-objects -v` names each such file,
  `warning: garbage found: .git/objects/pack/tmp_pack_...` and `warning: no corresponding .idx`;
  four planted names in a repository of three objects gave `garbage: 4` (`keep/log-of-the-probe-that-count-objects-calls-four-planted-temporary-files-garbage.log`).
- `git repack -a -d`,
  `git gc`,
  `git maintenance run --task=gc`,
  `git maintenance run --auto --no-detach`,
  `git fsck --strict --no-dangling` and `git status --porcelain`,
  each on a fresh copy of that repository,
  exited 0 and left the `tmp_*` files,
  with `garbage: 4` after each (`keep/log-of-the-real-git-probe-which-commands-clear-the-temporary-packs.log`).
- One arm ran `git prune --expire=now`:
  the pack directory came out empty and the count still said `garbage: 1`,
  which this round cannot explain and on which nothing here rests (`keep/log-of-the-probe-that-git-prune-expire-now-clears-the-three-tmp-files-and-not-the-tmp-pack-file.log`).
  That command is also one `package/git-policy/cli/SPEC.md:23196` to `:23204` names as not supported while a commit is prepared or landed.
- A repository holding a stale `multi-pack-index.lock` beside a `tmp_pack_*` file committed,
  staged,
  passed `git status --porcelain` and ran `git maintenance run --auto --no-detach` at exit 0 each,
  and kept both files (`keep/log-of-the-probe-that-a-stale-multi-pack-index-lock-leaves-the-repository-working.log`).

So the state the logs show is one the wrapper's recovery does not cover,
and covering it loses nothing:
a repository in it commits,
stages and passes `fsck`.
What stays is Git's own unfinished packing,
bytes,
and this is why no brief asks the product to sweep it.

## Where the recorded decisions bear on this

- `doc/handover/cli-git-native-integration.md:293`,
  ``Garbage in `objects/pack` after a commit``;
  `:296`,
  `not a defect of the native commit and not a leftover`;
  `:313` and `:314`,
  `Fix, test only:`;
  `:315` and `:316`,
  `edited_repository` in `src/native/binary/binary_commit_tests.rs` sets `maintenance.autoDetach false` and `so the wrapper returns after the maintenance finished`.
  That covers a maintenance still running when the wrapper returns.
  It does not cover a maintenance a kill cut short,
  which the files measured above outlive.
- `package/git-policy/cli/SPEC.md:16961`,
  `A stopped Git child leaves none of Git's lock files behind.`,
  and `:16962` to `:16968`,
  which say Git removes its own locks when it catches the signal and that a child which cannot answer the stop leaves one.
  About the wrapper's own stop,
  not the fixture's group kill.
- `package/git-policy/cli/SPEC.md:23184` to `:23193`,
  which names `git maintenance run --auto`,
  the maintenance a landing starts,
  among the maintenance that may run while a commit is made.
- `doc/decision/cli-git-test-support-wait-for-an-idle-commit-service-takes-a-third-look.md:7` and `:8`,
  `It concerns test support only:` and `no product code changes with it.`
- `AGENTS.md` rule `SUF`,
  `A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.`;
  `SZ1`,
  `Size a remedy to its state: one a real run met, or that loses work, gets a fix with a control;`;
  `SZ3`,
  `Before a finding becomes an issue or a round, say whether a real run has met its state and what is lost when it is;`.

No decision is older than the code it speaks of:
the handover entry is a record of 2026-11 and speaks of `edited_repository`/`staged_repository` as they stand at `package/git-policy/cli/src/native/binary/binary_commit_tests.rs:164` and `package/git-policy/cli/src/native/binary/binary_fault_support.rs:167`;
the SPEC sentences are about the product's stop,
which this task does not change;
the decision on test support is a standing rule and not a claim about code.

## Work that got no brief

- The product sweeping Git's temporary packs after a landing:
  one stated sentence,
  and no brief.
  Nobody has met a run in which the files cost anything (measured:
  a repository holding them commits,
  stages and passes `fsck`),
  so `SZ1` gives it a sentence and not a round.
  The sentence belongs in the page the brief's step 7 writes,
  which says the wrapper's recovery does not clear them.
  No question is drafted for the owner either,
  for the same reason:
  a sweep in the product would be a change of maintenance behaviour,
  and nothing measured here asks for it.
- The stale `multi-pack-index.lock` and `.mtimes` class:
  one stated sentence,
  in the same page.
  Measured:
  a stale lock beside a temporary pack left a commit,
  a status and a maintenance at exit 0,
  and kept both files.
- The wait `settle_service_work` (60 seconds,
  `package/git-policy/cli/src/native/binary/binary_support_observation_waiting_for_the_after_commit_work.rs:31`) being shorter than a claim's lease (120 seconds,
  `:193` and `:194`):
  nothing is owed.
  The function's own doc comment states the gap and names the reader to use instead (`:192` to `:198`),
  so it is a known limit and not a defect;
  the brief names it as a limit of the second way it offers.
- The confirmations that `main` already meets,
  each with the file and line that shows it:
  the message already lists the sorted pack directory,
  and already prints the case label with the call and its position (`binary_fault_trace_tests.rs:704`,
  `:641`);
  the state has been met in four logs and no issue names it (`gh issue list --state all --search 'unrecovered'` answered `[]` at 2026-12-07T23:17:41-05:00);
  the fixtures already keep the automatic maintenance in the foreground (`binary_commit_tests.rs:164`).
  None of these gets a brief.

## What this round could not judge by reading

- Whether a writer of Git is still alive when the sweeps read the repository.
  The stop reaps the tracer and signals the group,
  so what the read can meet is files already written;
  only a run that watches the group after the signal settles it.
  The brief asks for that measurement in step 2 and leaves the stop's files out of the round's task.
- Which file the second garbage entry of the `unlink` case is.
  The log lists one lock and one `.mtimes` file;
  a count of one more is not explained by that listing.
- The whole of `binary_fault_trace_tests.rs` (2,272 lines at `main` `d451a78a36`).
  This round read the sweeps,
  `service_case`,
  the recovery chain,
  the fixture's stop,
  and the maintenance helpers,
  and not the rest of that file;
  a limit of the sweeps' shapes elsewhere in it would not change the brief,
  which is about the read they share.
- Whether the first way of the brief's step 5 (naming Git's temporary shapes) keeps working across Git releases.
  The names come from Git's own source in the second half of this year;
  nothing here can detect a release that renames them,
  and the brief says so.
- Whether `garbage: 0` was ever reachable on a kill in a repository of this size.
  Every red here has a pack directory that would fail the count even before a kill could be blamed,
  so this round reads the check as one that measures Git's working files,
  and the brief asks the round to confirm that judgement against its own reds rather than to trust it.

## Seen on the way

- `git prune --expire=now` emptied the pack directory and `git count-objects -v` still said `garbage: 1`,
  and this round cannot explain that count from that listing.
- A scope whose probe went through the installed wrapper's `git` is held open by the resident commit service the wrapper starts,
  so such a probe ends by `RuntimeMaxSec` and not with its script.

## What is in `keep/`

- `briefs.json`,
  the one brief.
- `report.md`,
  this report.
- `report-rendered.html`,
  this report rendered with `pandoc --from=gfm --to=html5` and read through,
  with zero backticks left outside a code span.
- `brief-body-rendered-for-reading.html` and `brief-body-rendered-for-reading.htm`,
  the brief's body rendered the same way and read through,
  with zero backticks left outside a code span.
- `the-script-that-checks-the-briefs-quotations-against-their-files.ts`,
  which checked all thirty-five quotations the brief carries against the file each names (and against the brief),
  and answered `35 quotations checked, 0 with a problem`.
- `probe-the-garbage-count.sh`,
  `probe-with-real-git.sh`,
  `probe-a-stale-multi-pack-index-lock.sh`,
  `probe-whether-git-prune-expire-now-clears-the-three-temporary-files.sh`,
  and `probe-which-command-removes-the-temp-files-through-the-installed-wrapper.sh`,
  with the four logs named through this report.
