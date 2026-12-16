# The four reds of the wrapper's executable test target: what the records say, and two briefs

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report in the night of 2026-12-08;
the coordinating session copied it here at the clock reading 2026-12-08T02:01:48-05:00,
without its section on the state of the machine,
with home paths shortened.

- Its two briefs are queued,
  each with a note of the session on three rules of the night
  (no re-export outside an index file,
  the line budget,
  and which other red controls are `main`'s own):
  `git-policy-cli-the-three-service-pruned-controls-name-a-state-the-landing-really-meets-and-pass-in-a-whole-run`
  and `git-policy-cli-issue-6345-the-landed-removals-control-passes-in-a-whole-run-because-the-hand-over-is-traced-and-mended`.
  Each measures first which side is wrong,
  the control or the program.
- The four controls were found red by the merge owner of `2d5560e5eb`,
  in kept logs of several rounds on trees whose files equal `main`'s.
  They are excused by name in every merge read until these two rounds have merged.
- The round's one probe,
  what `git fast-import` does with a blob the store does not hold,
  stands beside this page with its output.

Unapproved and non-final.
This round read `main` and the kept logs,
ran one probe,
and wrote `keep/briefs.json`.
It built nothing,
ran no test,
changed no file of the repository,
committed nothing,
and started no machine.
The owner declares completion.

- Round started at the clock's `2026-12-08T01:27:36-05:00`.
- The worktree's `HEAD` is `2d5560e5eb`;
  the branch has 0 commits of its own.
- `origin/main` stood at `635bdf0b00` at the last fetch of this round.
- The six source files this round read are byte-identical in the two trees
  (`git diff --stat origin/main HEAD -- <those six files>` prints nothing),
  so every state this page describes stands on `main`'s tip as well as on the worktree.

## The two briefs

1. `git-policy-cli-the-three-service-pruned-controls-name-a-state-the-landing-really-meets-and-pass-in-a-whole-run`.
   Its one thing:
   the three `service_pruned` controls are green,
   each naming a state the landing really meets,
   and each still a control of the plain failure `SPEC.md` records;
   the round settles which side is wrong with one of the two measurements the brief names before it mends anything.
   Sized `fix with a control`:
   a real run met the state (the module run reads "6 tests run:
   3 passed,
   3 failed",
   and both whole runs carry the three),
   and what is lost is a whole run of the executable's target.
   Waits for nothing:
   the round the coordinator named,
   `git-policy-cli-every-use-names-the-module-that-defines-a-name-and-no-file-outside-an-index-reexports-one`,
   is merged on `main` as `2d5560e5eb`.

2. `git-policy-cli-issue-6345-the-landed-removals-control-passes-in-a-whole-run-because-the-hand-over-is-traced-and-mended`.
   Its one thing:
   `a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes` passes in a whole run,
   and the state that failed it is mended or named by a line the merge prints and a control of its own.
   Sized `fix with a control`:
   a real run met it twice (the whole gate of `0.6.1-alpha.62` on 2026-12-06 and whole run 2 of 2026-12-08),
   and what is lost is the same whole run.
   Waits for nothing;
   the stale unmerged branch that touched this control is named inside the brief with what to do about it,
   and it is not a wait because merging it is not wanted.

Both briefs are `kind` `wrapper-rented`,
both change Rust of the crate,
and the two share no file.

## What each red is, and what the records decide

### Three `service_pruned` controls

`package/git-policy/cli/src/native/binary/binary_service_pruned_tests.rs`,
lines 309,
334 and 389.
The failing assertion is line 275,
`assert_eq!(seen.code, Some(1), "{text}")`,
the first assertion of `assert_plain_failure` that reads the child's exit status,
and the panic reads:

```text
assertion `left == right` failed:
  left: Some(0)
 right: Some(1)
```

The text after the colon is empty,
so the wrapper exited 0 and said nothing.
The service's own line in the same log (`answered request=... branch="refs/heads/main" outcome=landed ... landing_ms=30`)
says the commit landed.

The crash-report assertion (lines 261 to 265) passed in all three,
because the panic is at 275 and that assertion is
before it,
so no `fast_import_crash_<pid>` was left.
The control that stages the same removal at the same phase of the same blob in a reftable store (line 362) passes.

The probe of this round says what a landing over content that is really gone does,
and it is in `keep/probe-fast-import-with-a-missing-blob-2026-12-08.log`:
`git fast-import` answers `fatal: blob not found: M 100644 459bb...bed a.txt`,
dumps a crash report,
and leaves the branch unmoved.
So the failing run landed a complete commit over a blob the store held,
and no content was lost there.

What that leaves open,
and what the brief asks the round to measure first:
whether something writes the blob again
between the removal and the landing (the control's premise is then stale) or whether a question answers "present" for an
object the store no longer holds (then the product is wrong).
The brief names both measurements.

The last changes,
read with `git log` on the two files and on what they call:

- the control's subject text:
  `02e33cccfa`,
  2026-11-01T16:39:33-05:00,
  and only renames and formatting after it;
- the content question:
  `batch_content_missing` in `src/native/landing/service_pruned.rs` (lines 282 to 360),
  last moved by `e327848a90` (2026-11-27T05:23:37) and last changed in what it asks by
  `179e4ce120` (2026-11-22T01:19:03) and `57c9272fea` (2026-11-22T15:51:46);
- the tree read that runs after the `service-staged` marker:
  `src/native/commit/commit_index_listings.rs:153` to `:159`,
  last changed by `e5e64f755c` (2026-12-03T02:35:08).

### The held-commit control

`package/git-policy/cli/src/native/binary/binary_worktree_removal_held_commit_tests.rs:1176`.
The failing assertion is line 1278,
the `.expect("the removal the merge handed over finished")` on the call at line 1277,
and the message is `the hand-over the merge made did not finish within 60s: no record of a removal was ever written`
with the queue's five folders empty and no kept-worktree notice.
Whole run 2 of 2026-12-08 reads "1557 tests run:
1551 passed (6 slow),
6 failed,
4 skipped".
The trace it prints says the merge "printed no line saying the removal was not woken",
that the sweep printed "(no line about a worktree)",
and that the wait gave up "after 10 ms and 2 looks".

It passed in whole run 1 on the same tree and 6 of 6 alone.
The wait was last changed by `79bdb96882` (2026-12-07T17:23:28-05:00),
the no-record sentence by `5ce4b67b15`
(2026-12-06T15:42:35-05:00),
and the product code it reads,
`src/native/worktree/worktree_landed_after_a_merge.rs`,
has had no change since 2026-11-12 other than formatting and the split's renames.

Two shapes fit the trace and the brief names both:
`after_a_merge` returns `None` without a line when `head_of` (lines 137 to 155,
called at line 263) cannot answer,
or the record is written later than the wait's two readings 10 ms apart.
Issue 6345's last comment names a third window (its `Finished` arm) that this failure is not.

## Work that got no brief, and why

- The two `fault_trace` members of the same run,
  `a_service_killed_at_each_pwrite64_leaves_a_recoverable_repository`
  and `a_service_killed_at_each_openat_leaves_a_recoverable_repository`,
  are not in this task's list,
  and the running
  round `git-policy-cli-a-kill-sweep-reads-an-unrecovered-repository-by-the-wrappers-own-leftovers-not-by-a-killed-gits-temporary-packs`
  owns both by name.
  A brief from me would have to share its files,
  so there is none.
- Nothing in this task is already met on `main`:
  the three controls fail there and so does the held-commit one in a whole run,
  as the four kept logs of 2026-12-08 show.
- One state gets one stated sentence and no brief,
  and the sentence already stands where its readers meet it:
  issue 6345's last comment says a removal that completes between the wait's two reads would read as a red,
  and names reading the worktree again before taking such a red as the product's.
- No decision is owed to the owner for either piece:
  each turns on a measurement the round itself makes,
  which `AGENTS.md` rule `QGR` gives the round to settle and record.

## Records quoted, with their place

- `AGENTS.md`,
  section "Pre-response checklist":
  rules `SZ1` to `SZ3` (size a remedy to its state),
  `SUF` (a test that passes alone and fails in its suite is a contention or ordering defect until measured otherwise),
  and section "Before responding to the user" rule `QGR`.
- `package/git-policy/cli/SPEC.md`:
  - lines 23082 to 23086,
    section "Private preparation":
    "A `git gc --prune=now` between preparation and landing can remove such an object:
    the service then answers that the content is unavailable,
    the wrapper prepares once more,
    and a second loss ends the commit with a plain message
    that says what happened.";
  - line 23115,
    "That protection is the reference and nothing else.";
  - lines 23196 to 23201,
    section "Maintenance that may run while a commit is made",
    what is not supported;
  - lines 23213 to 23215,
    the same section,
    detect and say so,
    not prevent;
  - lines 4289 to 4291,
    section "Git work a removal never destroys",
    a landed worktree's removal being recorded for the commit service.
- Issue 6345,
  its comment of 2026-12-06 (the project's rule for a control that fails in its suite) and its last comment
  (what it still waits for,
  and the `Finished` arm),
  read with `gh issue view 6345 --comments`;
  the whole text is kept in `keep/issue-6345-comments-2026-12-08.md`.
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section at line 3275,
  "Demanding work goes to rented machines,
  the firewall is opened beforehand,
  and paused rounds resume by search",
  which is why both briefs are `wrapper-rented`,
  and line 6479 for the owner's "Aim for around 500k LoC of code at max and cut and clean as you go."
- `doc/handover/cli-git-rust-implementation.md:43` to `:55`,
  "Standing directions",
  the split first,
  which is why both briefs run behind the split's rounds and wait for none of them now that the named one has merged.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
  line 1781,
  "One round's check,
  clippy and tests run on a rented machine";
  line 2552,
  "A whole run of the executable's target";
  line 2963,
  "The size budget,
  and cutting as you go".
- `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`:
  the rented-machine rule,
  the synthetic-load ban,
  and the rule that a brief names the skill and the package's guide.
- The two finished prompts whose shape this round copied,
  both under `~/temp/agent/pi-runs/`:
  `git-policy-cli-issue-6904-a-control-of-the-bound-slot-refusal-asserts-what-the-refusal-prints-today-prompt.md`
  and `pi-shared-subagent-driver-issue-6425-four-small-states-two-starts-of-one-name-a-kept-message-an-empty-answer-and-a-quoted-path-prompt.md`.

Every quotation in the two briefs is checked against the file it came from by `check-quotes.py`,
which reads 40 fragments and reports 0 missing,
and by the same script against the briefs' own text,
which reports 0 not quoted.

## Decisions older than the code they speak of

- `SPEC.md` lines 23082 to 23086 were written on 2026-11-01 (`c827fbe460`) and say "the wrapper prepares once more",
  while `src/native/landing/service_pruned.rs`,
  lines 32 to 35,
  says "It does not prepare the commit again",
  last touched by `a0c6c85ed8` (2026-12-03),
  and each control asserts `removed == vec![true]` under "the commit was not prepared again".
  The brief asks the round to read which holds and to report it,
  and forbids editing `SPEC.md`.
- Issue 6345's last comment (2026-12-06) points at "about lines 650 to 656" and "about lines 674 to 676" of the test
  file;
  after `79bdb96882` (2026-12-07) those reads stand at 653 to 661 and the arms at 664 to 683.
  The subject of the sentence stands;
  its line numbers have moved,
  and the brief gives today's.
- Issue 6345's comment of 2026-12-06 says the control no longer hands the removal over itself;
  today's file agrees,
  the wait only reads.

## What I could not judge by reading, and what would settle it

- Which side of the three `service_pruned` reds is wrong.
  Two measurements are named in the brief:
  `git cat-file -e <blob>` and the loose path after the command returns,
  and a printed answer at the landing.
- Which of the two shapes fits the held-commit failure:
  the sweep's own exit path in a failing arm,
  and when the queue's first record appears relative to the merge's return.
- Whether the unmerged 2026-11-16 branch `fix/git-policy-cli-merge-that-lands-a-branch-keeps-the-held-commit-of-the-worktree-it-removes-in-the-gate-container`
  (`0c12bcb31c`) still holds anything:
  I read its message and its file list,
  not its hunks against today's file.
  The brief tells the round to read that diff and name what it holds.
- Whether the kept-reference mechanism bears on the pruned-content question:
  I did not read `src/native/landing/service_land_side_reference_write.rs`,
  so the briefs claim nothing about it.
- The unmerged commits that touch `src/native/landing/service_pruned.rs` from other branches
  (`1b1f91407a`,
  `f9aaf7edac`,
  `50ebbd3dab`) are about the drawn shadow tree,
  by their commit messages;
  I did not read their diffs,
  and no brief of mine depends on them.

## The probe this round ran

One probe,
in `keep/` with its whole output:
`probe-fast-import-with-a-missing-blob-2026-12-08.log`.
It made a throwaway repository under `probe-fast-import-with-a-missing-blob-2026-12-08/` in this round's scratch folder,
with its own `HOME` and `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` unset,
and ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=1G`,
`CPUQuota=200%`,
`TasksMax=256`,
`IOWeight=1` and `RuntimeMaxSec=180`.
It wrote no file outside this round's scratch folder and deleted nothing:
the blob it imports is one `git hash-object` names without `--write`,
so no store ever held it.
Two earlier attempts of the same probe in the same folder stopped:
one on this repository's no-variable-in-a-deletion rule,
one on a fixture whose base commit already existed.
Both touched nothing outside the scratch folder,
and their scripts stay beside the one that ran.

## Files, collisions, waits

- The six source files the two briefs may change (three for each brief):
  `binary_service_pruned_tests.rs`,
  `landing/service_pruned.rs`,
  `landing/service_land_attempt_reads.rs`,
  `binary_worktree_removal_held_commit_tests.rs`,
  `worktree/worktree_landed_after_a_merge.rs` and `worktree/worktree_landed_sweep_notice.rs`.
  The two briefs share none.
- Twelve `pi-*` units were running at `2026-12-08T01:57:08-05:00`
  (`systemctl --user --no-ask-password list-units --type=service --state=running 'pi-*' --no-legend | wc --lines`),
  7 of them rounds of this package.
  A search of the prompt of every round under `~/temp/agent/pi-runs` for those six names finds them only in
  three prompts of earlier issue-6345 rounds,
  which have ended.
  One running round's prompt names the three
  `service_pruned` controls in a sentence that tells its agent they are `main`'s own and not its task.
- The cut `git-policy-cli-provisioning-the-unit-templates-and-the-unit-writing-guard-are-gone` owns
  `src/native/service/service_provision*`,
  `src/native/service/service_units/`,
  `src/native/service/systemd_dbus*`,
  `landing/service_messages_of_a_manager_that_did_not_answer.rs`,
  `landing/service_messages_of_a_start_that_was_asked_and_did_not_come.rs`,
  three `binary_service_*_tests.rs` files and `invocation/real_git_record.rs`;
  none of those is one of the six.
- `waits_for` is empty for both,
  with the merge that answers the coordinator's named wait recorded under "The two briefs".
- The one walk over the remote refs this round ran,
  `git log --remotes --not origin/main` for the six files,
  found the stale held-commit branch named under "What each red is" and no unmerged commit that mends either state.

## The machine at the end

Nothing of this round runs:
no process,
no `systemd-run` unit,
no container and no guest.
The only `agent-work.slice` scope units standing are two `failed` ones from other sessions' `podman run` calls,
older than this round's start.
No `sudo`,
no `virsh`,
no provider API call,
no `mise run toolchain:install`,
no `pnpm install`,
no editor,
no build and no test ran.
The probe's scopes were `--scope` runs and ended with their commands.

## What this round wrote

Under this round's scratch folder's `keep/`,
and nowhere else in the repository:

- `briefs.json`,
  the two briefs,
  checked with
  `python3 -I -c "import json,sys; d=json.load(open(sys.argv[1])); print(len(d), [b['name'] for b in d])" keep/briefs.json`,
  which prints the two names;
- `report.md`,
  this page;
- `failing-lines-and-trace-of-the-four-controls-on-2026-12-08.log`,
  every line of the four kept logs this page quotes;
- `probe-fast-import-with-a-missing-blob-2026-12-08.log`,
  the probe's whole output;
- `issue-6345-comments-2026-12-08.md`,
  the issue read whole.

Outside `keep/`,
and cleared when the round ends:
`build-briefs.py` (the briefs' text and the JSON writer),
`check-quotes.py` (the 40-fragment check) and the probe's folder with its scripts and its throwaway repository.

The work is unapproved and non-final;
the owner declares completion.
