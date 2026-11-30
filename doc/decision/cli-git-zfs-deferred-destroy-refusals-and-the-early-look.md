# cli-git ZFS removal over a marked origin: what each refusal leaves, and a look before the unmount

## Status

Accepted 2026-11-22 in the question tool,
recorded 2026-11-22T19:15:35-05:00.
It answers three questions that the gate review of the deferred-destroy checks design put to the project
(`~/temp/agent/gate-review-zfs-deferred-destroy-checks-design-2026-11-22/keep/review-diff-check.md`,
section "Questions as they now stand",
questions QA-1,
QA-2 and Q1),
about the open item "The removal's deferred-destroy checks" of `doc/planning/cli-git-zfs-worktree-design-proposal.md`
and plan step 16 of `doc/planning/cli-git-zfs-worktree-implementation-plan.md`.
The design it binds is still unapproved:
`doc/planning/cli-git-zfs-deferred-destroy-checks-design.md`,
on its own branch.
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).

An origin snapshot that somebody marked with `zfs destroy -d` is destroyed by ZFS itself once its last clone is gone.
The project had already decided that a removal checks for that mark twice and refuses.

## What was decided

### What a refusal at the first check leaves

Asked:
the first check runs after the clone is unmounted and before anything is deleted.
The project chose "A:
stay pending (Recommended)":
the removal is kept pending,
the clone stays unmounted,
and the worktree is out of use until a person deals with the mark and runs the removal again,
or runs the cancel command to get the worktree back.
The removal does not remount the clone by itself,
although it does so for a holder its scan sees:
a holder goes away by itself and a mark does not.

### A look before the unmount

Asked:
should the removal also look for the mark before it unmounts anything,
inside the lineage proof it makes anyway.
The project chose "Yes,
look before unmounting (Recommended)":
a marked origin is refused there with the worktree still mounted and nothing written.
The state of a refusal at the first decided check then arises only when the mark appears between that look
and the check.

This adds a third refusal point to the two the project decided earlier.
That the look costs no extra read is an inference until the step that makes the lineage proof is built.

### Carried from the questions file on 2026-11-30: the round that added the two readings

The heading `The two readings a forced removal skipped, and the snapshots it destroyed` left the questions file,
`doc/handover/questions-for-the-owner.md`,
on 2026-11-30,
because the early look this record decides is what its one question waited on,
and the tree now makes that look in `judge_the_look`
(`package/git-policy/cli/src/native/worktree_removal_deferred_origin_check/origin_verdict.rs`),
read on 2026-11-30.

Round:
`git-policy-cli-two-forces-still-read-transferred-history-and-the-origin-side-and-refuse-an-inherited-snapshot`,
branch `fix/git-policy-cli-git-policy-cli-two-forces-still-read-transferred-history-and-the-origin-side-and-refuse-an-inherited-snapshot`,
merge into `main` `70a17ea05e`.

What it chose that its brief did not decide,
each with the way not taken and its cost:

- Where the two readings live:
  they move whole to `the_clones_own_objects.rs` as `pub(crate)`.
  Reason:
  with the two readings in `lineage_proof.rs` the repository linter reported `rust/max-lines` there,
  311 code lines against a bound of 300,
  and the package's guide says such a file splits into sibling modules by role.
  Way not taken:
  keep them in `lineage_proof.rs` and shorten prose until it fits,
  which leaves the file one edit away from the bound forever.
  Cost of what was taken:
  one more module in the folder and a name in the folder's own file list.
- Which transaction group the forced path compares:
  the clone's live group from the pool's reply.
  Way not taken:
  the record's `cloneCreatetxg`,
  which is one of the identities the failed proof could not establish,
  so a reused name would be judged against a group that proves nothing about the live clone,
  and inherited history at or below the live group could pass.
- Where the origin-side inventory comes from:
  the one `prepare_the_removal_over_a_plan` reads before the proof,
  passed in.
  Way not taken:
  re-read it inside the live proof,
  which is a second read of the same record,
  a second failure mode on a path that must not fail late,
  and two values that could differ within one removal.
- The sentences the forced path prints:
  the strict proof's own `TransferredHistory` and `OriginSideHit` sentences.
  Way not taken:
  a forced-path pair that names two forces as the state's history,
  which is a second pair of sentences for one state.
  Cost:
  a person at two forces reads a sentence that does not say the refusal survives two forces,
  which the shipped force passage says instead.
- One reading the forced path still did not make then:
  the proof's early origin-mark look,
  `judge_the_look` at `lineage_proof.rs` lines 226 to 227.
  It can be made there with the live origin snapshot's reply,
  and the round did not add it,
  because the deferred-origin checks already run on that path before every snapshot request and before the head destroy,
  and because moving the mark's refusal earlier is a behaviour change past the two readings its brief named,
  with its own control to write and its own sentence to read.
  Cost of leaving it out then:
  a forced removal unmounted the clone and wrote its plan before it met a marked origin,
  while the two readings refuse before the unmount.
  Nothing is destroyed on either path either way.

### What a refusal at the second check leaves

Asked:
the second check runs after the clone's own snapshots are destroyed and before the clone is,
so a refusal there finds part of the clone's history already gone.
The project chose "A:
stay pending,
keep records (Recommended)":
the removal is kept pending with its record of which snapshots were destroyed,
the clone stays unmounted,
and the cancel command is the way back.

## What was not chosen

- Cancelling and remounting,
  at the first check.
- Keeping exactly the two decided checks.
- Cancelling and remounting with the record kept,
  and cancelling with the record dropped,
  at the second check.

## The design is accepted

Accepted 2026-11-22 in the question tool,
recorded 2026-11-22T22:08:21-05:00.
The design is `doc/planning/cli-git-zfs-deferred-destroy-checks-design.md` as it stood at commit `56e04f766d`
on its own branch,
for plan step 16 of `doc/planning/cli-git-zfs-worktree-implementation-plan.md`.

The project chose "A:
accept as written (Recommended)":
"All ten choices stand."
The ten choices,
as the project was shown them,
each with the alternative not taken,
and the design's own number for it:

1.  The check runs before every snapshot destroy;
    skipped only in a run that destroys no snapshot.
    Not taken:
    run it even then.
    (V1)
2.  It compares against what the removal's plan recorded.
    Not taken:
    against what the add recorded.
    (V2)
3.  A mark that cannot be read counts as marked:
    refuse.
    Not taken:
    treat unreadable as unmarked.
    (V3)
4.  The check writes nothing.
    Not taken:
    keep a record of each check.
    (V5)
5.  Two small readers move to folders of their own in the code.
    Not taken:
    leave them where they are.
    (V6)
6.  A refusal prints what it read and decided,
    never a destructive command to paste.
    Not taken:
    print the exact `zfs destroy`.
    (V7)
7.  The refusal names the two ZFS counters it read
    (clones of the snapshot,
    holds on it).
    Not taken:
    say only that it is marked.
    (V8)
8.  Three identity reads,
    one of them the origin dataset's own.
    Not taken:
    two reads.
    (V9)
9.  If something the plan names is already gone,
    refuse and let the next attempt settle it.
    Not taken:
    settle it in the same run.
    (V10)
10. The early look runs only on a first removal.
    A retry after a cancel that kept a plan does not look early
    and reports the mark after the worktree is down again.
    Not taken:
    also look in one more state,
    by reading the plan first.
    (V11)

What the project was told with the question:
the design's last four reviews found nothing high;
the coordinator,
and no reviewer,
checked the last review's wording fixes against the diff;
nothing in the design has been run,
every probe being a specification the build step writes and runs;
and it quotes the destruction plan design,
which is unapproved,
keeping the accepted rule where that design disagrees.

Not chosen:
accepting with a veto,
and not accepting yet.

## What this record does not decide

Whether the wrapper may ever finish a removal over a marked origin was not asked:
the decided refusal stands.

## Carried from the questions file on 2026-11-30: the round that revised the two-forces design against its gate read

The heading `The two-forces design, revised against its gate read` left `doc/handover/questions-for-the-owner.md`
on 2026-11-30,
because the design it revised,
`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
is the design this record and `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`
answer,
and the round asked the owner nothing beyond it.

Round:
`zfs-two-forces-design-revised-against-its-gate-read-with-one-table-of-holders-and-the-settling-runs-made`,
branch `docs/planning-zfs-two-forces-design-revised-against-its-gate-read-with-one-table-of-holders-and-the-settling-runs-made`,
merge into `main` `0d8230bed6`.
Its ten numbered decisions stay in the design,
each with what a yes leaves undecided beside it there.

What it chose that its brief did not decide,
each with the way not taken and its cost:

- The detach candidate is recommended first,
  before the unit route.
  The brief asked for it to be designed and put beside the unit route,
  and does not say where it ranks.
  Way not taken:
  the unit route first,
  which costs a manager and lingering on every account and gives back a journal line.
- The unenterable namespace is no longer a refusal.
  The read asked why a locked namespace is passed by ending its tasks while an unenterable one is refused,
  and the same act works on both.
  Way not taken:
  keeping the refusal,
  which costs a removal that could have finished.
- A system unit's task refuses,
  which is question 2's exception.
  Way not taken:
  ending it,
  which costs a machine-wide service on the strength of a typed flag.
- `T_release` is proposed as a new constant with no measured lower bound.
  Way not taken:
  no retry at all,
  which costs a refusal for a removal the kernel has already freed.
- Ten questions rather than five.
  The read's M3 asks for the bundles split.
  Way not taken:
  five questions with the bundles,
  which costs an owner an answer he did not mean to give.
