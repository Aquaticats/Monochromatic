# The order an unmount turn reads every holder namespace before its first mount call

Status:
unapproved and non-final.
The owner declares completion.
This page holds what two rounds built,
what they rest on,
and what they left open.

The first round's own commit timestamp named this page;
the second round renamed it,
because the read it describes is no longer a forced removal's alone.
The file name's timestamp is that first commit's:
`git log --format=%cI -1 2d53522769` names it,
and the round that moved the trigger to every removal is
`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`,
"The owner's answer of 2026-12-07: root scans at every removal".
The design it serves is `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`
("The preflight",
its step list's third step,
and V1 to V4).

## The departure this read closes

The design puts a read-only preflight over every holder namespace before the first structural act,
the first signal and the first unmount,
and its step 3 does the scan first.
The root handler's unmount turn made none of it:
it verified the slot,
wrote the staging record,
and took the bind,
so the unmount was the first change a two-force removal made.

A person therefore met this:
a two-force removal whose clone a holder kept in another mount namespace learned of it only after
the handler had unmounted the clone from its slot and the entry had published the destruction plan,
and then stood with a worktree out of use,
a plan where one was written,
and a snapshot history whose destroyed part no cancellation restores
(`doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first.md`).

An ordinary removal met a quieter half of the same gap:
its clone could be held in a namespace only root can read,
and the wrapper's own in-process scan named nothing,
so the destroy went on to meet the holder as a kernel busy answer.

## The order that stands now

`unmount_the_clone` asks the read before it verifies the slot,
writes the staging record,
or makes any mount call:

```text
the read every removal asks (unmount_turn_preflight.rs)
the slot's checks
the staging folder and its record
the bind, and the propagation change
the move and the placement proof
the pair's two unmounts
```

A refusal from the read leaves the clone at its slot,
the snapshots,
bookmarks and registration as they were,
and no destruction plan on disk.

The read itself is `the_holders_before_the_first_mount_call.rs`'s:

```text
one scan_holders of the clone's dataset, under the request's nonce
the scan's own text published as the dataset's scan file beside the receipt
at two forces, the handler's own mount table and every holder namespace the scan named:
  each namespace's table, read from inside it by one single-threaded child,
  that namespace's tasks, weighed by the act's own weighing, without the never-end set,
  and the readings handed to plan_the_forced_removal
at one force and none, one refusal when the scan named a holder, and nothing when it named none
```

## The count, and what it decides

The turn asks the read at every removal,
because the owner answered on 2026-12-07 that root reads every holder namespace at every removal:

- the handler reads the clone's force property under the slot's claim it already takes,
  with `caller_property::the_force_word_a_clone_carries`,
  which asks the mount protocol's own `read_local_property` for
  `forced_removal_words::FORCE_PROPERTY` and then `caller_property::parse_force_property`;
- the turn asks the read with whether that word's nonce is the request's,
  and the read files the scan under the request's own nonce at both counts;
- at two forces the read is the design's read-only preflight and its refusals;
- at one force and none the read ends no holder and alters no holder namespace,
  so a holder the scan named stops the removal before its first mount call.

The property's name,
its version word and its value come from the functions that build them,
never from a spelling written again here.
The wrapper writes the property before the intent,
all with one nonce,
so a matching nonce proves the three belong to one request
(the design,
step 1,
and V3).
A stale property left on a clone is an ordinary removal and is scanned and refused as one.

## The scan, and the file it publishes

One `scan_holders` of the clone's dataset,
under the request's nonce,
with this process's own mount namespace and root,
answers the holders and every read it could not complete.
The scan is root's:
it lists every mount namespace on the machine,
reads one mount table per namespace,
and matches the dataset's own source,
so a holder in another account's namespace,
or a system unit's,
is named exactly as a mount of this account's is.

A scan whose own reads fell short refuses nothing.
The owner answered on 2026-12-01 that no unfinished read of the holder scan stops a two-force removal
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"One answer of 2026-12-01:
no unfinished read of the holder scan stops a two-force removal"),
and this round keeps that rule at the smaller counts too,
so the read reports how many reads the scan could not complete and goes on,
and the missing facts travel where the wrapper can read them:
the scan's own text already names every one of them.

That text is published as the design's second root-owned file beside the receipt:

- the name `/run/git-worktree-clone-mount-results/<guid>.holder-scan`,
  with the dataset's canonical numeric GUID as the whole name before the suffix,
  which `ScanFile::entry_name` derives for the reader as well as for the writer;
- root-owned `0644` in the root-owned `0755` folder,
  made and proved through `root_owned_directory::make_and_prove`;
- written under a staging name of its own and renamed over the record's name,
  with the staging sibling removed on every way out,
  which is the write the design's A5 fixes;
- published where the scan ran and before the read,
  so a receipt that says a scan happened is never read beside an older scan,
  and a removal the read refused still leaves the file standing for the wrapper;
- proved back through the route's own parser before a byte is written,
  so the file root writes is one the wrapper's reader accepts,
  bound to the dataset and the nonce it was made for.

That reader,
`ScanFile::read_the_scan_file`,
is beside the writer in `worktree_clone_forced_removal/holder_scan_file.rs`,
and a control publishes a scan and reads it back through it.

## The refusal an ordinary removal answers

An ordinary removal that met a holder answers the turn's own `UnmountOutcome::Refused`:

- the step is `holder-held`,
  the word for a holder the scan named to a removal that ends no holder;
- the sentence says the removal stopped before it changed anything,
  that fewer than two forces were given,
  and one line per mount the scan named:
  the namespace,
  the mount point,
  the mount's number,
  and the task the scan read it through;
- it names how many reads the scan could not complete,
  and it says what the removal had changed,
  which is nothing;
- it names the two ways forward:
  end the process or unit it names and run the removal again,
  or run the removal with two forces,
  which hands the holders a fresh all-namespace scan names to the forced arm,
  apart from the processes no force count ends.

The wrapper prints its own sentence for a failed unmount,
and the one for this step says the same two ways forward,
that the clone stays at its slot,
and that the scan file beside the receipt holds the namespaces,
the mount points and the tasks.

## The preflight over every holder namespace, at two forces

For each holder namespace the scan named:

- the namespace is opened from the task the scan kept as evidence,
  and one single-threaded child enters it and reads `/proc/self/mountinfo` there,
  because `setns(CLONE_NEWNS)` from a thread of a multithreaded process is refused `EINVAL`;
- the child also answers the mount number of the topmost mount at the slot,
  which is the row a later read compares;
- the namespace's tasks are listed and each is weighed by `the_tasks_the_act_weighs`:
  which of them something shows to hold the clone,
  which kind each is,
  and which reads were refused;
- the readings travel into `PreflightReads` and `plan_the_forced_removal` decides.

The handler's own mount namespace is read where this process stands,
as the acting namespace,
and its copy is the row the clone has at the slot there;
a table read from a fixture,
or from the machine,
stands in the same place.

What this read does not carry is the never-end set:
which half spares the requester,
its unit and the groups above it is the act's own read after the plan,
and the decision refuses a holder of that set
(`ForcedRefusal::ProtectedHolds`) only where a read hands it one,
which this one does not.
The account's own read before the unmount
(`worktree_clone_removal_proof_and_plan/the_holder_refusals_before_the_unmount.rs`)
is unchanged and still makes those refusals.

What it also does not carry is a plan or an ending:
nothing here signals,
stops or unmounts,
and the tasks a namespace's copy is freed by travel no further than the decision.

The design's structural bullets (exactly one own-root copy,
no child mount below the copy,
a parent that is the checkout's own mount,
a destination for way 7) belong to the act's structural stage,
which stands after the plan;
this read hands the decision none of them,
and the act's own stage still refuses them.

## The refusals of a forced removal's read

Each refusal is the turn's own `UnmountOutcome::Refused`,
whose step is the design's word and whose sentence is the one the refusal file already prints:

- a holder namespace this read cannot enter or read a table of,
  with `holder-blind` and the design's third sentence,
  because a read the handler cannot make is a blind spot and refuses before any act;
- a namespace whose tasks the weighing cannot read,
  with `holder-unendable` and the same sentence;
- a locked namespace with no task this act may end,
  with `holder-locked` and the design's fourth sentence,
  because the kernel locked every mount such a namespace received and its tasks are the one thing
  that frees the copy;
- a scan file that could not be published,
  with `holder-blind`,
  because the finding could not reach the wrapper at all.

Every one of them is printed before anything is bound or moved,
and the sentence says what the removal had changed,
which is nothing.

## What a guest arm would add

The seams these controls drive are the turn's own and the read's own:
which calls the turn made,
what a stated namespace table answered,
what a stated task list weighed.
They cannot show that a real `setns` into a real holder namespace answers the table this read expects,
nor that a real holder of another account is named by a root scan of a running machine,
nor that a real ordinary removal meets a holder and stops before its first mount call.
A guest arm of `e2e/` would add exactly those,
and it is a round of its own.

## The files these rounds touched

- `src/native/worktree_clone_unmount/unmount_turn.rs`:
  the read stands before the slot's checks at every removal,
  and the module doc names it.
- `src/native/worktree_clone_unmount/unmount_turn_request.rs`:
  the request carries the request's nonce,
  the force word,
  and the preflight seam.
- `src/native/worktree_clone_unmount/unmount_turn_preflight.rs` (new):
  the question,
  the seam,
  and the count the read is asked with.
- `src/native/worktree_clone_unmount/unmount_turn_tests.rs`:
  the order and the count,
  red and green.
- `src/native/worktree_clone_unmount/mod.rs`:
  the new file's line.
- `src/native/worktree_clone_forced_removal/the_holders_before_the_first_mount_call.rs` (new):
  the read and its refusals.
- `src/native/worktree_clone_forced_removal/the_holders_before_the_first_mount_call_tests.rs` (new):
  the carrier,
  the scan that fell short,
  the refusing turn that still files the scan,
  the weighing's refusal,
  the locked namespace's,
  and the two answers an ordinary removal gets.
- `src/native/worktree_clone_forced_removal/holder_scan_file.rs`:
  the publisher beside the reader.
- `src/native/worktree_clone_forced_removal/caller_property.rs`:
  the force word a clone carries.
- `src/native/worktree_clone_forced_removal/forced_removal_words.rs`:
  the word `holder-held`.
- `src/native/worktree_clone_forced_removal/the_sentence_of_a_refusal_of_the_read.rs`:
  the sentence an ordinary removal prints.
- `src/native/worktree_clone_forced_removal/mod.rs`:
  the new file's line and the folder's own list.
- `src/native/worktree_clone_forced_removal/the_refusal_sentences.rs`:
  which of the sentences answer a caller now.
- `src/native/worktree_clone_mount_handler/sweep_unmount_under_the_claim.rs`:
  the force word read under the claim,
  and the arm handed to the turn.
- `src/native/worktree_clone_mount_handler/sweep_one_clone.rs`:
  the clone's properties reach the unmount arm.
- `src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs`
  and `removal_stop_sentences_for_the_holders.rs`:
  the sentence a failed unmount prints for a holder the handler named.
- the two `uses/` links the new code needs.
- `SPEC.md`:
  the passage that said no command reaches the preflight,
  the locked holder's two refusals,
  and the count the read is asked at.
