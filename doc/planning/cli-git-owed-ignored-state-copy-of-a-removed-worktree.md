# What the wrapper should do with an ignored-state copy owed to a worktree that is gone

Status:
a proposal,
unapproved and non-final,
and no code,
test or `SPEC.md` text is changed by it.
Written by the Pi round on branch
`docs/planning-issue-6557-proposal-for-an-owed-copy-whose-worktree-is-gone` on 2026-11-27T04:00:00-05:00,
and revised on 2026-11-29T07:40:33-05:00 by the round on branch
`docs/planning-cli-git-owed-ignored-state-copy-of-a-removed-worktree-revised-against-its-gate-read-with-what-changed-since-and-questions-that-stand-alone`.
Read at `09fec67cb8`,
whose lines this worktree still holds after merging `62ae383950`,
for issue 6557.
Its readings are in `doc/planning/cli-git-owed-ignored-state-copy-of-a-removed-worktree-evidence.md`.

A gate read of the first writing came back on 2026-11-29.
It was a second pass by a reader of the same vendor as this project's coordinating session,
so not an independent review.
Its folder expires a day after its last change.
Its findings are carried here in the reader's own words,
with this round's verdict on each,
and this round checked every one against the page,
the source in its worktree and the records it cites.

## The order these questions are answered in

1.  **Question 1 comes first,
    before any work starts on the rule.**
    It asks what happens to a stage folder whose maker is proved gone.
    The rule for that is built in `main` and published in `0.6.1-alpha.56`.
    This checkout still runs `0.6.1-alpha.55`,
    so the folders here stand.
    Nothing is built for a later folder until the answer is given.
2.  **Question 2 can be answered in the same breath,
    and its second half follows from Question 1.**
    It asks what the command says about a worktree that is gone.
    Its recommended answer deletes no record while a stage stands,
    so it stands whichever way Question 1 goes.
    Its third answer keeps the folder and drops the only record that names it,
    which is worse the more of Question 1's first answer the owner keeps.
3.  **Questions 3 and 4 can wait.**
    Question 3 changes words only.
    Question 4 asks about folders of a kind no command has seen standing.
4.  **Five things are not questions at all,
    and this page treats them as work.**
    Four are this page's own to correct or file.
    They are the owed line for a destination no registration names,
    the wording that turned "settle" into a deletion of the folder,
    the README's summary of the stage rule,
    and the owner's handover entry for this proposal.
    The fifth is the launcher's killed adds,
    and they belong to issue 6563.

## What changed since 2026-11-27

This section is new on 2026-11-29,
and every line of it was checked against the worktree's own `main`.

### Merge `0f31ac0d9f`, 2026-11-28T21:24:57-05:00, closing issue 6699

A stage folder of an add that has no `.made` record is no longer kept for ever.
`Provenance::Unrecorded`
(`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_reaping_proof_and_words.rs:157`)
hands the folder to `maker_standing`
(`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_maker_standing.rs`).
`reap_the_stage_of_one_claim`
(`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim_reaping_of_a_claim.rs:183`)
removes it whole once the process that made it is proved gone,
with anything written into it since.

The `.maker` record a release writes beside the claim names that process by its number,
its start,
its boot,
its PID namespace and its machine
(`worktree_copy_stage_claim.rs:266`).
A claim an older release wrote has no `.maker` file,
and the process number,
start and namespace in its own owner line decide it
(`worktree_copy_stage_maker_standing.rs:262`).

The pick is recorded with the veto open in `doc/handover/questions-for-the-owner.md:11368` to `:11427`.
That record says the round asked the owner nothing.
So the rule was put to nobody when it merged.

What it does to the options of the first writing:

- Option 1's "today" is wrong.
  The folder is not kept for ever,
  so the sentence that its recommended guard would replace has no subject.
  The guard would now sit on top of a rule that already deletes unguarded.
- Option 2's promise to keep the folder is a change to a rule that removes it,
  not a keep of the present one.
- Option 5's stage half describes a rule `main` no longer has.
- Options 3 and 4 are unaffected by this merge.
  Both now start from a wrapper that deletes the folder anyway.

### Merge `6ca683b1f9`, 2026-11-28T23:41:08-05:00, closing issue 6703

A stage folder a live command is filling is never removed,
whoever the claim's owner line names.
The `.taking` marker names that command,
and a marker whose command died holds nothing
(`worktree_copy_stage_claim_reaping_of_a_claim.rs:125`).
Every removal first checks that the name holds a private directory of this account at its own canonical path
(`worktree_copy_stage_claim_reaping_of_a_claim.rs:188`).
Pending journals are read at each claim,
and an orphan record is swept only when its claim is truly absent.

What it does to the options:

- Every option that removes a folder,
  which is 1,
  2 and 4,
  must go through these two rules.
  The first writing does not say so,
  because it was written before them.

### The release that carries both, published 2026-11-29T11:22:18Z

`monochromatic-git-policy-cli-v0.6.1-alpha.56` names `1a5a5db0a8`,
and both merges are ancestors of it.
Its GitHub release says `"isDraft":false` and `"isPrerelease":false`.
`toolchain.lock.json` still pins `0.6.1-alpha.55` for `cargo:monochromatic-git-policy-cli`,
whose commit contains neither merge.
So the rule is published,
and this checkout does not yet run it.
The gate read,
written before the release,
called the rule unreleased.
That half of its finding is now overtaken,
and its substance is not.

### The owner's answer about the fourteen folders, 2026-11-29

The owner chose "Let them go (Recommended)" for the fourteen stage folders that stood in this checkout.
The record is `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.
The section is "The fourteen leftover stage folders go with the wrapper's next install".

That yes covers those fourteen folders and nothing else.
The record says so itself,
and says the rule for a later folder is still the owner's.
So the fourteen are settled here,
by that answer,
and the question of the rule stands open with the built rule as the incumbent.

What it does to the options:

- The count of folders and the megabytes the first writing argued with are no longer the question.
  Whatever the owner answers about the rule,
  these fourteen go at the next install.
- Option 1 and Option 2 lose their headline figure.
  Their argument now rests only on a later folder.

### The owner's answer as it was measured after the review

The session compared every file in the fourteen against the main checkout before it asked.
Outside `node_modules` and `target`,
the only entries the main checkout holds nothing of are build output under `dist/` folders and cache marks under
`.cache/cargo-shadow/verified/`.
Four files stand in the folders in older versions than the main checkout holds.
They are `.env.local.json`,
`.config/mise/conf.d/30-toolchain-env.local.toml`,
and the two generated copies of `skills/pi-as-subagent/SKILL.md`.
Every note ending `.local.md` in the folder whose source worktree is gone is byte-identical in the main checkout.

This round did not repeat that comparison.
It opened no file in those folders.
Its own readings are of names,
kinds,
sizes,
modes and times,
and they are in the evidence file.

### Merges that moved code without changing what the cited passages do

`1c1d4dc611` moved `RecoveryDestinations`,
`finishes_destination` and `destination_registration`,
into `worktree_copy_recovery_destinations.rs`.
`6be2af0080` split `worktree_copy_owed_copy.rs` into `_making_it` and `_records`.
`beb61ec46b` and `17cb8febaf` changed a few lines of `worktree_copy_forward.rs` and of the settlement file.
`559e163abc`,
`7c4962988d`,
`e5e097e4c9`,
`1964c038f1` and `75f2a0e009` changed `worktree_copy_forward.rs` only for the ZFS bound-clone removal.
`e3f475541a` and `55b3f25e7c` touch the subject only in the maker record's control.

The conditions of `finish_owed_worktree_copies`,
the pass that prints the owed line,
are the same
(`worktree_copy_owed_copy.rs:173` to `:181`).
No file of the removal path names a claim or a destination record,
so what `git worktree remove` does with an owed record is unchanged.
These merges moved most of the `path:line` references the first writing gives.
Every citation below was checked against this worktree's files.

### What became of the first writing's five options

- Its Option 1,
  that the worktree's absence settles the claim and the source settles the stage,
  is split in two.
  The claim half is the base change below,
  which is work and not a question.
  The stage half is Question 1's second answer.
- Its Option 2,
  that the claim settles and the stage stays with one line and one command,
  is split too.
  The line is Question 2's first answer,
  and the command is Question 1's third answer.
- Its Option 3,
  that the obligation lives where Git deletes it,
  is withdrawn.
  It loses the only record that names the stage,
  and the reason it was ranked last is now measured:
  a claim whose destination record goes while a folder stands leaves the folder to be removed as a copy's own.
- Its Option 4,
  that what nothing has claimed expires after a bound,
  is withdrawn.
  It is the first or the second answer with a wait in front of it,
  and the wait would hold a folder that the built rule already proves removable on the first command.
- Its Option 5,
  that both lines say less,
  is split as Option 1 was.
  Its claim half is the base change.
  Its stage half is Question 2 as it now stands,
  whose first answer keeps the stage line and ends the owed one.

### What the first writing says that is still true at `09fec67cb8`

- The owed pass asks only whether the destination is this command's own worktree,
  never whether it exists.
- In `recover_pending_worktree_copies` the owed pass runs first and the reaping after it
  (`worktree_copy_recovery.rs:440` to `:449`).
  A command that reaps a claim still prints the owed line once more before the claim goes.
- A claim stays while its stage stands
  (`worktree_copy_stage_claim_reaping_of_a_claim.rs:274` to `:278`).
- `.made` is still written by the snapshot rung alone
  (`package/git-policy/cli/src/native/worktree/worktree_snapshot.rs:149` and `:200`).
- The main checkout runs no recovery for a command that is not a creating or served `git worktree` one
  (`worktree_copy_forward.rs:91`).
- The unfilled record still settles when its worktree is gone
  (`worktree_copy_unfilled_record.rs:496`).
- Issues 6296,
  6339,
  6418 and 6563 are open.
  The launcher's killed adds are on record in issue 6563.

## What the wrapper does now

### The two lines

The wrapper names one interrupted add with two lines.

The first says the copy is still owed:

```text
// package/git-policy/cli/src/native/worktree_copying/worktree_copy_owed_copy_notices.rs:36
pub fn owed_in_another_worktree_notice(destination: &Path) -> String {
    let shown: String = quote(destination.to_string_lossy().as_ref());
    return format!(
        "monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed {shown} is still owed; the first command run in that worktree makes it, and this command does not wait for it."
    );
}
```

The second names the stage folder the add left:

```text
// package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_reaping_proof_and_words.rs:216
pub(crate) fn kept_stage_words(
    container: &Path,
    reason: &str,
) -> String {
    let quoted: String = crate::stale_ref_lock_message::shell_quote(container);
    return format!(
        "monochromatic-git-policy-cli: the stage {} was left by an interrupted `git worktree add` and was not changed: {reason}; when no `git` command of this repository is finishing a copy into that worktree, make its directories writable and remove it yourself: `chmod -R u+w -- {quoted}` and then `rm -r -- {quoted}`, or `btrfs subvolume delete -- {quoted}` when it is a snapshot.",
        quote(container.to_string_lossy().as_ref())
    );
}
```

The first line is printed by the pass that finishes an owed copy,
which decides it only against the worktree the command runs in:

```text
// package/git-policy/cli/src/native/worktree_copying/worktree_copy_owed_copy.rs:173
        // The copy fills one worktree, and the command that runs in it is the one that waits: a command in another
        // worktree does not pay for the source's ignored state, and is told which worktree does.
        if !crate::worktree_copy_recovery_destinations::finishes_destination(
            destinations,
            add.destination.as_path(),
        ) {
            notices.push(owed_in_another_worktree_notice(add.destination.as_path()));
            continue;
        }
```

That test asks whether the recorded destination is this command's own worktree.
It never asks whether the destination still exists.

The same sentence is also pushed for a dead journal into another worktree,
and that branch asks the destination's registration first:

```text
// package/git-policy/cli/src/native/worktree_copying/worktree_copy_recovery.rs:332
        // first command run there finishes it. A destination no registration names has no command left to run in it, so
        // its transaction is settled here like any other.
        if !finishes_destination(destinations, journal.journal.destination_root.as_path())
            && destination_registration(common_dir, journal.journal.destination_root.as_path())
                != Registration::Unregistered
        {
            notices.push(
                crate::worktree_copy_owed_copy::owed_in_another_worktree_notice(
                    journal.journal.destination_root.as_path(),
```

So the repository already ends one of these two lines on a gone destination,
and the owed pass does not.

### The stage a dead maker left

A stage a plain copy fills has no `.made` record.
`provenance_of` answers `Unrecorded` for it
(`worktree_copy_stage_reaping_proof_and_words.rs:146` to `:158`).
The reaping then asks the maker,
and removes the folder whole when the maker is proved gone
(`worktree_copy_stage_claim_reaping_of_a_claim.rs:183` to `:223`).
The line it prints names the process and what proved it gone:

```text
// package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_reaping_proof_and_words.rs:381
pub(crate) fn removed_stage_of_a_gone_maker_words(
    container: &Path,
    pid: i64,
    why: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: removed the stage {} that an interrupted `git worktree add` left behind: the process that made it, process {pid}, is not running ({why}).",
        quote(container.to_string_lossy().as_ref())
    );
}
```

`SPEC.md` states the rule and what it costs a person:

```markdown
// package/git-policy/cli/SPEC.md:7077
A process proved gone removes the folder whole,
in the words that name the process and say the boot or the start that proved it;
anything a person put there since goes with it,
which the notice says.
```

### The record that still holds the line

A claim stays for as long as its stage stands,
and it is what keeps the owed line coming for a worktree that is gone.

```text
// package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim_reaping_of_a_claim.rs:274
    // While the stage stands its claim is what names it, so the record, the marker and the claim stay and the next
    //  command reports them again; a settled worktree keeps its records for the same reason.
    if settled.keep || stage_stays {
        return Ok(());
    }
    remove_made(claim)?;
    remove_maker(claim)?;
    remove_file_if_present(record.as_path())?;
    remove_file_if_present(claim.with_extension(&COMPLETE_SUFFIX[1..]).as_path())?;
    remove_file_if_present(claim)?;
```

`settled.keep` is the settlement of the add's destination record,
and it answers `false` for a worktree that is gone
(`worktree_copy_interrupted_add_settlement.rs:506` for a planned record and `:553` for a bound one).
`stage_stays` is what keeps the claim after that.

A claim that still owes a copy into another registered worktree is left whole too
(`worktree_copy_stage_claim_owed_copy_elsewhere.rs:87` to `:93`).
That test asks the destination's registration,
so a claim whose destination is unregistered does settle.

### What `git worktree remove` does with an owed record today

The wrapper's removal takes the linked-worktree lifecycle,
because the ladder serves a removal from any checkout
(`worktree_copy_forward.rs:71`).
So a `git worktree remove` in the main checkout prints the lines first,
removes the worktree,
and changes no copy record itself.
Every other command in the main checkout runs no recovery at all
(`worktree_copy_forward.rs:91`).
That is why the checkout where a person removed the worktree is silent from then on,
and why a linked worktree prints the pair.

Measured,
not read,
in the evidence file:
the next command in a linked worktree after the removal prints the owed line once and settles every record,
on a build of `main`.

### What a person sees, from a run of 2026-11-29

On a build of `main` at `7935651326`,
in a disposable repository,
after a `git worktree add` was killed while it staged:

```text
$ git -C checkouts/other status --porcelain
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: removed the stage "…/checkouts/.cli-git-worktree-copy-0f7b8482-d340-40ca-a0f5-7574084f4005" that an interrupted `git worktree add` left behind: the process that made it, process 1631667, is not running (no process of this boot carries its number and the start time its identity names).
```

And after the worktree was removed,
the same command printed one line and left nothing:

```text
$ git -C checkouts/other status --porcelain
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
```

On the release this checkout runs,
the same two scenarios print the pair on every command,
and the folder stands after all of them.
The evidence file holds both arms' lines whole.

## What the gate read found

Each finding is in the reader's own words,
followed by this round's verdict.
The reader's word for its own confidence is kept.
`3487c07d65` is the commit it read the proposal at.

### High 1: `main` already removes a copy-route stage on a weaker proof than the proposal asks the owner to approve

The reader's words:
it named the heading "The stage is never provable for the route that copies files" at line 98,
the Status lines 16 to 17,
Question 1 and Question 4,
and the ranking reason "1 also ends the folders".
It cited merge `0f31ac0d9f` and `worktree_copy_stage_claim_reaping_of_a_claim.rs:183` to `:240`,
a pick "with the veto open" in `doc/handover/questions-for-the-owner.md:11368` to `:11427`,
and its own reading that the first command in a linked worktree after a release carrying that tree removes all
fourteen folders.
It said that reading of its own was of the source and not of a run.

Verdict:
**held,
and the release half is now overtaken.**
The rule is in `main`,
and it is published in `0.6.1-alpha.56`,
which is an ancestor of nothing this checkout installs:
`toolchain.lock.json` pins `0.6.1-alpha.55`.
This round ran the scenarios the reader could not.
On a build of `main`,
a stage whose maker is gone is removed whole on the first command in another worktree,
with a file written into its payload going with it.
The fourteen folders here are settled by the owner's answer of 2026-11-29.
The page now states the rule as the incumbent and as the baseline of every option,
and Question 1 asks whether to keep it.

### High 2: Option 1 as written would remove none of this checkout's fourteen stages

The reader's words:
it named Option 1's rule,
its Pros,
where the option says "a stale stage is removed a day later as easily as a minute later",
and the ranking reason for 1 over 2.
Its probes found one stage with a gone source,
eight with an entry that differs or is absent,
and every directory of every stage at mode `0700` against `0755` in the source.
That is what its clause "the same mode" asks for.

Verdict:
**held.**
This round measured the same population by name and metadata,
with no file opened:
six of the thirteen stages beside a live source hold entries the source no longer holds at the same kind and size,
and all thirteen have directories whose mode differs.
Seven pass if directory modes are ignored,
and they are 802.6 MiB of 26 654.8 MiB.
So Option 1,
as worded,
removes none of the fourteen,
and it would remove seven if a directory's mode were not compared.
The page states that beside the option,
and the question asks the owner to choose a guard knowing it.

### Medium 1: "settle" is worded as a deletion, which would turn a kept stage into a copy's own

The reader's words:
it named Option 5's phrase "exactly as the unfilled record already settles",
Option 1's promise that it "settles that claim,
its destination record,
its marker and its stage",
and Option 2's "The claim settles".
It cited the reaping's test of whether the `.add` record stands beside the claim,
and the branch that removes a stage with no such record on the private-directory check alone.

Verdict:
**held.**
The page now says in the words of each answer that it deletes no record while a stage stands.
The base change this page recommends skips the owed line and deletes nothing.
The reader's reading of the code is right:
a claim whose `.add` record goes while its stage stands
makes the next command read the folder as a copy's own and remove it whole.

### Medium 2: the options bundle separable decisions, and two ranked pairs use different criteria

The reader's words:
it named the sentence "Each option is one answer to both questions",
Option 4,
and two ranked pairs.
It said the two questions are independent,
that Options 1 and 2 are complements rather than alternatives,
and that a comparison plus a once-per-folder line is the natural "both,
in this order".

Verdict:
**held.**
The options are re-cut.
There is one answer per question,
and "both,
in this order" is reachable for the stage:
Question 1's second answer is a guard on top of the built rule,
and Question 3 adds the line's frequency.
The first writing's Options 3 and 4 are withdrawn,
and the reasons they carried are kept as things a later proposal would have to answer.

### Medium 3: the owed line has a second emitter, and the closer precedent is in the same recovery file

The reader's words:
it named the proposal's claim that "both come from the recovery",
its sentence "The owed copy's pass has no such step",
and its "the same code path" for the installation kill.
It cited `worktree_copy_recovery.rs:339`,
then `:567`,
which asks `destination_registration` first and settles the journal when the destination is `Unregistered`.

Verdict:
**held.**
The page quotes that branch,
and the recommended change is the one it points at:
skip the owed line when the destination is unregistered,
as the journal branch does.
The order of the two passes is stated too.

### Medium 4: the population the proposal sized has changed, and one of its arguments reverses

The reader's words:
it named the proposal's count of seventeen claims whose worktree still stood,
Option 2's "20 lines for 20 folders",
and the ranking's twenty folders.
It found all fourteen claims naming a gone,
unregistered worktree.

Verdict:
**held.**
This round's reading agrees:
14 claims,
14 destination records,
14 stage folders,
and every destination gone and unregistered,
at 2026-11-29T07:05:34-05:00.
The first writing's seventeen are no longer a set of standing worktrees.
The page counts at an instant and says the count moves.

### Medium 5: Option 1's cost sits on a path the owner ruled against, and its size figure is the fixture's

The reader's words:
it named Option 1's Cons,
where the option says "this host's stages hold up to 20 000 entries,
so it is seconds".
It gave this host's stages at up to 39 471 entries and 5 335 MiB,
recorded the owner's rules from `doc/planning/cli-git-owed-copy-off-other-commands-path.md`,
and said the option puts a walk of a stage on every command's recovery path.

Verdict:
**held.**
The number 20 000 was the fixture's.
This host's largest stage holds 39 472 entries and takes 5 334.9 MiB.
The page states the owner's rule,
asks where a comparison would run,
and names the walk's measured cost on this checkout's stages.
The evidence file records the walk's own figures.

### Medium 6: Option 2's command cannot work by the proposal's own premise, and does not exist

The reader's words:
it named Option 2's promise that "it refuses a folder it cannot prove the wrapper's own",
and its sample.
It found `git monochromatic-git-policy-cli worktree-copy --list` absent from the README,
and the sample's figures invented.

Verdict:
**held.**
Option 2 is re-cut as Question 1's third answer,
and the page says its command needs a proof,
and names the three proofs that exist:
the `.made` record,
the maker record and the `registration` binding.
The invented sample is gone.

### Medium 7: Option 3's decisive con rests on a choice the option does not state

The reader's words:
it named Option 3's "the stage's name goes with it",
and the ranking reason "deletes the only name of the stage".
It showed the stage is named by the claim in the journal root,
a file separate from the destination record.

Verdict:
**held.**
Option 3 is withdrawn,
and the reason is stronger than the reader put it:
the option as written would lose the stage's only name,
and an option that keeps the claim would end the owed line without losing the name,
which is what Question 2's recommended answer does with far less.

### Medium 8: the measurements cannot be re-checked from the repository, and two of them mix builds or dates

The reader's words:
it named the proposal's "The listings before and after are kept",
its listing of 2026-11-27T03:42:38-05:00,
its line "One `git status --porcelain` in a linked worktree here printed 62 notice lines",
and two Status lines.
It found the listings unkept,
and the 62 lines printed on `0.6.1-alpha.44` while every other measurement was of a fresh build.

Verdict:
**held.**
Every figure the page now rests on is in the evidence file,
with the commit and the instant,
and the 62 lines are gone from the page.
The 210.9 s command is named as a one-time reading of another build.
The explanation the reader guessed for the issue's silence is now a measured fact:
a command in the main checkout prints neither line,
and every one of this round's commands there printed nothing.

### Medium 9: the proposal's questions do not stand alone, and three of five need replacing

The reader's words:
it named the heading "What only the owner can answer" and the five questions under it.
It found Question 1 overtaken,
the attribution in Question 2 unsupported,
Question 3's quoted sentence about another folder,
Question 4 answered in code,
and Question 5 a fact.

Verdict:
**held.**
All five are replaced.
Each of the four questions below says what it asks in plain words,
and each names the record it rests on.
Question 2 of the first writing is gone,
because the line's frequency now turns on a stage the wrapper keeps.
Question 3 of the first writing quoted `SPEC.md`,
at what is now `:7294`,
which is about the `unreadable` folder;
this page quotes the same sentence and says what it is about.
Question 5 is work,
not a question,
and it belongs to issue 6563.

### Low 1: every `path:line` moved, one was off before it moved, and quoted text changed

The reader's words:
it said "the quoted block starts at `:142`" for the citation the proposal gave as `:145`,
and listed the old and new number of every citation that moved.

Verdict:
**held.**
Every citation was re-read in this worktree at `09fec67cb8`,
and a script checks each `path:line` this page cites against its file.
The quoted block that started at `:146` is quoted from the line it starts on.

### Low 2: sample lines and an advice use words `main` no longer says

The reader's words:
it said the sample lines of Options 1 and 5 tell a person that `rm -r` removes a stage,
and that `rm -r` "can fail on a stage's read-only directories".

Verdict:
**held.**
The lines are quoted from the source that prints them,
and the page's advice is `chmod -R u+w --` then `rm -r --`,
or `btrfs subvolume delete`,
which is what the wrapper's own line now says.
The README's summary passage still omits the maker rule,
which the next finding covers as work.

### Low 3: figures that do not agree with each other

The reader's words:
it named figures that disagree,
among them "The 42 GB become invisible",
"Two questions,
asked as three",
and "The effort to build each is stated".

Verdict:
**held.**
The figures are replaced by one reading with its instant,
which is 14 folders and 26 654.8 MiB allocated,
and every number the page uses is a count or a size a command printed.
No figure is described in words any more.

### Low 4: "477 pending journals" is not journals

The reader's words:
it said the entries the proposal called journals are directories named `settlement.lock.<uuid>.pending`,
and that no journal stood at its listing.

Verdict:
**held.**
The page calls them directories named `settlement.lock.<identifier>.pending`,
and the evidence file records that no journal stood.

### Low 5: Option 3's Git facts are incomplete

The reader's words:
it named Option 3's sentence that a worktree removed by `rm -rf` "leaves its administrative directory behind until
`git worktree prune`".

Verdict:
**held.**
`git help worktree` on this machine,
Git 2.56.1,
says a working tree deleted without `git worktree remove` has its administrative files removed automatically after
the grace `gc.worktreePruneExpire` names,
or by `git worktree prune`.
Option 3 is withdrawn,
so the fact is recorded here rather than standing in an option's argument.

### Low 6: one run stands as a diagnosis

The reader's words:
it said the 210.9 s run,
which the proposal called "the shape of the same pass under load",
is one run with no control arm.

Verdict:
**held.**
The page keeps the reading as what it is,
a one-time reading on `0.6.1-alpha.47`,
and this round's runs of the same shape on two arms did not reproduce it:
the re-add copied 20 201 entries in 1.869 s and every later command was silent.

### Low 7: invented sample content

The reader's words:
it named Option 1's second sample,
which mixes a real identifier with "an entry of the disposable fixture".

Verdict:
**held.**
Every block the page shows as a command's output is copied from a run of 2026-11-29 in a disposable repository,
with `…` standing for the fixture root.
No sample names a folder of this checkout beside content from the fixture.

## The decisions that already bind the answer

Each quotation below was copied from its file and is checked against that file by a script.
The commit the citations were read at is `09fec67cb8`.

### The owner's rule about a person's data

From
`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:27`:

```markdown
  a command that could destroy a person's data is refused,
  and the person runs it anyway with the guard's `--no-enforce-*` option.
  It does not mean that the wrapper saves a copy of everything and lets the command run.
```

Which option it bears on:
the built rule removes a folder whole,
with no comparison and no refusal.
That is a command that destroys what the folder holds.
Question 1's first answer keeps it as built,
and therefore amends this rule's reach,
or rests on a reading that a stage folder is not a person's data.
The owner is the one who can say which.
Question 1's second and third answers both sit inside the rule.

### The owner's rule that agents never wait on each other

From `doc/decision/cli-git-concurrent-commits.md:117`:

```markdown
  Agents should never wait on each other on commits or merges.
```

Which option it bears on:
a source comparison run on every command's recovery path puts a walk of a stage in front of a command in
another worktree.
The first writing's Option 1 did that and did not say so.
Question 1's second answer therefore has to say where the walk runs.

### The promise `SPEC.md` makes about the records

From `package/git-policy/cli/SPEC.md:3399`:

```markdown
and keeps the record,
the marker and the claim while the worktree is
not proven whole and while that stage still stands:
so every later command that runs the recovery prints the same report again,
```

From `package/git-policy/cli/SPEC.md:3409`:

```markdown
and the records go in the command that finds the worktree whole or gone.
```

Which option it bears on:
the second sentence is the promise the recommended change keeps.
The first is the state the built rule and the recommended change both leave behind for a stage the wrapper keeps.
Question 2's third answer breaks the second sentence,
and its first answer keeps it.

### The proof `SPEC.md` describes for a container a copy made

From `package/git-policy/cli/SPEC.md:3483`:

```markdown
A copy's own container is not held to that record,
because a copy creates one and records the registration it fills as the step after it:
a container whose binding names the destination it fills is the copy's own and goes,
```

Which option it bears on:
this is a third proof no option of the first writing used.
The stage a plain copy fills always holds a `registration` naming the destination it was made for,
so this sentence alone would remove every stage a killed add left.
Question 1 does not offer it as an answer,
because it says nothing about what the folder holds,
and because a stage whose `registration` was cut short would keep its folder.

### The rule `main` holds for a stage whose maker is gone

From `package/git-policy/cli/SPEC.md:7077`:

```markdown
A process proved gone removes the folder whole,
in the words that name the process and say the boot or the start that proved it;
anything a person put there since goes with it,
which the notice says.
```

Which option it bears on:
this is the incumbent,
and Question 1's first answer is to keep it.
The second answer amends it by keeping a folder this rule removes.
The third answer amends it by asking a person first.

### What each question amends

- Question 1's first answer amends
  `doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:27`
  or is read as outside it.
- Question 1's second answer amends `package/git-policy/cli/SPEC.md:7077` and puts a walk on a path
  `doc/decision/cli-git-concurrent-commits.md:117` governs.
- Question 1's third answer amends `package/git-policy/cli/SPEC.md:7077`.
- Question 2's first answer keeps `package/git-policy/cli/SPEC.md:3409`.
- Question 2's third answer breaks it.
- Question 3 changes words the README states,
  and no decision.
- Question 4 adds a sweep `package/git-policy/cli/SPEC.md:7294` says a command does not make.

## What was measured here

The readings are in `doc/planning/cli-git-owed-ignored-state-copy-of-a-removed-worktree-evidence.md`,
with the commit and the instant of each.

The fixture was a repository of two commits,
20 000 ignored files of 1 024 bytes in 200 directories,
and a second linked worktree.
Every add and removal ran through a wrapper built from this worktree,
or through the release this checkout runs as the control,
in a repository of its own,
with its own `HOME` and XDG directories and no session bus.

On the build of `main`:

- A whole add took 1.975 s and copied 20 201 entries,
  and its removal 0.551 s.
  Neither left a record or a stage.
- A kill during staging left the `.add`,
  `.maker` and `.stage` records and a stage folder.
  The first command in another worktree removed the folder whole in 0.017 s,
  and a file written into its payload went with it.
  The owed line came from 20 commands of 20 while the worktree stood.
- With the worktree removed,
  1 command of 20 printed the owed line and settled all three records,
  and one after that printed nothing.
- A kill during installation left a journal and an unfilled record,
  and the stage stood while the worktree stood.
- The same add line again settled the older claim before Git ran,
  copied 20 201 entries in 1.869 s,
  and every later command was silent.

On the release this checkout runs,
the same scenarios printed the pair on 20 commands of 20,
and the folder stood at the end,
with the file in it.

This checkout itself held 14 claims,
14 destination records and 14 stage folders at 2026-11-29T07:05:34-05:00,
and every destination was gone and unregistered.
The folders take 221 396 entries and 26 654.8 MiB allocated.
The walk of each stage against the source its record names is in the evidence file.

## The questions

### Question 1: what happens to a stage folder whose maker is proved gone

**In plain words.**
The wrapper records the process that makes a stage folder.
When that process is gone and no marker says another command is filling the folder,
`main` deletes the whole folder.
It does not compare the folder with the source it was copied from.
Anything written into the folder since goes with it.
This checkout's fourteen folders are settled already by the owner's answer.
The question is what should happen to the next one.

Every answer here is about a later folder.
Nothing is built,
and no folder of this checkout is touched,
until the owner answers.

#### Answer 1a: keep the rule as built

**How it works.**
The reaping removes a stage whole when the maker is proved gone.
It reads the `.maker` record,
or the claim's own owner line for a claim an older release wrote,
and judges that process with the rule every holder of this wrapper is judged by.
A marker of a live command keeps the folder.
A name that is not a private directory of this account keeps the folder.
The line names the process and what proved it gone.

**What it stores or changes for good.**
Nothing new.
The folder and everything in it is gone,
and the records that named it go after it.
The rule is published in `0.6.1-alpha.56`.

**What it gives up.**
A file that exists only in a stage folder,
when the source worktree is gone or has changed since.
And a file a person put into a folder after its maker died.

**An example from this repository's own history.**
The fourteen folders in this checkout,
and the one the issue is about.
`e34a3581`,
whose source worktree is gone,
holds 30 932 entries,
among them an `.env.local.json` and notes ending `.local.md`.
By this round's metadata walk every one of those entries is absent from its source.
The session's byte comparison found every `.local.md` note of that folder byte-identical in the main checkout,
and four files older there than in the main checkout.
The owner's answer of 2026-11-29 chose this answer for those fourteen.

#### Answer 1b: keep it, and compare the stage with its source first

**How it works.**
Before the folder goes,
every entry of its `payload` must stand at the same path in the source with the same kind and the same bytes.
One entry that differs keeps the folder,
and the line names it.
A source that cannot be read,
or that is gone,
keeps the folder and says so.
The walk runs when the claim is already orphaned,
not on every command's path.
This proposal recommends that a directory's mode is not compared,
because a stage's directories are private until installed and the source's are not,
and that a stage over the copy's own ceiling is left alone and named.
Both of those are this proposal's picks,
and the owner may veto either.

**What it stores or changes for good.**
Nothing durable.
The folder goes only when every byte in it is in the source too,
so a later folder that holds something unique stays and is named.

**What it gives up.**
Space.
On this checkout's real population the answer removes none of the fourteen as the first writing worded it,
and seven if directory modes are ignored:
802.6 MiB of 26 654.8 MiB.
A source that keeps moving,
by builds and caches,
makes a folder fail the comparison more as time passes.

**An example from this repository's own history.**
The same fourteen,
measured:
six of the thirteen beside a live source have entries the source no longer holds at the same kind and size,
and all thirteen have directories whose mode differs.
The one whose source is gone would be kept by this answer,
and it is the folder issue 6557 was opened about.

#### Answer 1c: delete only at a person's command

**How it works.**
The reaping keeps every stage folder and only names it.
One management command lists the folders,
with their size,
their age and the entries the wrapper cannot account for,
and removes one only when the person names it.
The command needs a proof that the folder is the wrapper's own,
which is the `registration` record the copy writes before its first file,
or the `.maker` record,
or the `.made` record.

**What it stores or changes for good.**
A durable "already said" mark if the line is to be said once.
The folder stays until a person acts,
and the person's word is the only deletion.

**What it gives up.**
Automatic reclamation.
On this machine that is 26 654.8 MiB that stood from 2026-11-27 until 2026-11-29,
and a machine nobody reads keeps every folder for ever.

**An example from this repository's own history.**
This checkout kept its fourteen folders from 2026-11-27 until the owner's answer of 2026-11-29.
The release it runs prints the pair on every command in a linked worktree,
as this round measured on that same checkout's folders in a disposable repository.
That is the state this answer makes permanent until somebody runs the command.

#### Ranking: 1a > 1b > 1c, by what each delivers for a folder nobody watched

**1a above 1b.**
1a reclaims every folder without a person's step,
which is the half a person who did not watch the add cannot do for themselves.
1b reclaims seven of this checkout's fourteen as measured and loads the first command after a removal with a walk.
It buys safety only where a folder holds something the source lacks,
and on this checkout that was build output and four older file versions.

**1b above 1c.**
Both keep what the source lacks.
1b reclaims what it can prove without a person,
and 1c leaves 26 654.8 MiB standing on a machine nobody reads,
which is the state the issue was opened about.

**A note the ranking has to carry.**
The owner's rule about a person's data says a command that could destroy it is refused,
with an opt-out.
1a destroys what a folder holds without a refusal.
1b and 1c sit inside that rule.
The ranking above is by what each delivers for space and for nothing lost.
It is not this round's claim about which the owner's own rule requires.

### Question 2: what the command says about a worktree that is gone

**In plain words.**
The owed line names a worktree that no longer exists,
and it comes again from every command in every linked worktree for as long as the claim stands.
On `main` the claim stands while the stage stands,
and the stage stands when its maker is not proved gone,
or when the name is not the wrapper's own,
or when the filesystem refuses the removal,
or when a journal names it.
What should the wrapper say then?

#### Answer 2a: stop the owed line when the destination is gone and unregistered

**How it works.**
The owed pass asks the destination's registration,
as the journal branch of the same file already does.
`Unregistered` settles the journal's line and would settle this one.
No record is deleted while a stage stands.
The stage's own line stays,
and the folder keeps its claim and its name.

**What it stores or changes for good.**
Nothing durable.
The person reads one line about the folder instead of two lines about a worktree that is not there.

**What it gives up.**
The worktree's name in the owed line.
A reader no longer learns which worktree a kept folder was made for from that line,
and the folder's name carries the identifier instead.

**An example from this repository's own history.**
Measured on `main`:
after the removal,
one command of 20 printed the owed line,
and the records went as it ran.
On the release this checkout runs,
20 commands of 20 printed the pair,
and nothing settled.

#### Answer 2b: leave both lines as they are

**How it works.**
Nothing changes.
The owed line and the stage line both come again from every command in a linked worktree,
for as long as the claim and the stage stand.

**What it stores or changes for good.**
Nothing.

**What it gives up.**
The end of a line about a worktree that is gone,
for every folder the reaping keeps.
Both days this checkout kept its fourteen folders,
that was the pair on every command.

**An example from this repository's own history.**
The control arm of this round's runs:
20 commands of 20 printed both lines,
and the last one printed them as the first did.

#### Answer 2c: settle the claim and delete its record while the folder stays

**How it works.**
The claim,
its destination record and its marker go,
and the folder is left where it is.
The line stops because nothing names the folder any more.

**What it stores or changes for good.**
The folder becomes a folder nothing names.
The next command cannot report it,
list it or account for it.

**What it gives up.**
The only record that names the folder.
This is the con that sank the first writing's Option 3,
and the code agrees:
a stage with no destination record beside its claim is read as a copy's own,
so the next command removes it whole on the private-directory check alone.

**An example from this repository's own history.**
`e34a3581` holds an `.env.local.json` among 30 932 entries.
A folder that nothing names is a folder nobody finds.

#### Ranking: 2a > 2b > 2c, by what each delivers for a reader who did not watch the add

**2a above 2b.**
Both keep every folder and every record that names one.
2a ends a line about something that is not there,
and for a folder the reaping keeps that is the only thing it changes.

**2b above 2c.**
2b leaves the line,
and the folder stays named and findable.
2c stops the line by losing the only name the folder has,
and then the next command removes the folder on a proof nobody asked for.

### Question 3: a line that repeats for a stage the wrapper keeps

**In plain words.**
For a folder the reaping keeps,
which is a folder whose maker still runs,
or a maker nothing can judge,
or a name that is not the wrapper's own,
the stage line comes again from every command.
Should it be said once,
with a marker recording that it was said,
or every time,
as it is now?

#### Answer 3a: say it once per folder

**How it works.**
A marker beside the claim records that the line was said.
The line names the folder and what kept it,
and it does not come again until something changes.

**What it stores or changes for good.**
One durable mark per kept folder,
which has to be kept in step with the claim it describes.

**What it gives up.**
The repetition that tells a person the folder is still there.
A machine left alone shows the line once,
in whatever command happened to run.

**An example from this repository's own history.**
This checkout holds fourteen folders.
Were all fourteen kept,
this answer would spare a reader thirteen of the fourteen lines a command in a linked worktree now prints.

#### Answer 3b: say it every time, as now

**How it works.**
Nothing changes.

**What it stores or changes for good.**
Nothing.

**What it gives up.**
One extra line per kept folder per command.
With this checkout's fourteen,
that would be fourteen lines in every command run in a linked worktree.

**An example from this repository's own history.**
`SPEC.md:3399` states that repetition as the promise the recovery keeps.
This round's control arm printed the pair in 20 commands of 20 for one folder,
and the last command printed what the first did.

#### Ranking: 3b > 3a, by what each delivers for a reader

3b keeps the one signal a person has that a folder still stands,
at the cost of a line per folder per command.
3a trades that signal for quiet,
and adds a record that can fall out of step with the claim it describes.
This question changes words only.
It can wait behind Question 1.

### Question 4: a folder that no claim and no journal names

**In plain words.**
Today nothing sweeps for a folder of the stage kind that no record names.
Should the wrapper look for one?

#### Answer 4a: do not sweep

**How it works.**
Nothing changes.
A folder is reported only while a claim or a journal names it.

**What it stores or changes for good.**
Nothing.

**What it gives up.**
A folder whose claim was settled while a journal named it stays until a person finds it.

**An example from this repository's own history.**
No such folder stood at this round's readings:
14 claims,
14 destination records and 14 folders.
The sentence the first writing quoted for this,
`package/git-policy/cli/SPEC.md:7294`,
is about the `unreadable` folder,
where a command does not sweep by design.

#### Answer 4b: sweep for the stage prefix

**How it works.**
A pass lists the names beside the worktrees that start with the stage prefix,
and reports or removes each one nothing names.
Every removal goes through the private-path check.

**What it stores or changes for good.**
A pass that reads a folder no record tells it about,
and one more reason to keep the private-path check strict.

**What it gives up.**
The guarantee that only a record can cause a folder to be removed.
A folder a person made with that prefix is a folder the pass has to judge.

**An example from this repository's own history.**
No instance stands.
The prefix is `.cli-git-worktree-copy-`,
which a person can type.

#### Ranking: 4a > 4b, by what each delivers for a folder nothing names

4a removes nothing on a name alone,
and no such folder stood at any of this round's readings.
4b would find one,
at the risk of acting on a folder no record vouches for.
This question can wait until such a folder is seen.

## What is not a question, and what this proposal will do

### The owed line stops for a destination no registration names

This follows from `SPEC.md:3409`,
which says the records go in the command that finds the worktree whole or gone,
and from the journal branch beside the owed pass,
which already does it.
The change is to ask the destination's registration in the owed pass,
and to print no owed line when the answer is `Unregistered`.
It deletes nothing.
It is a field and a test,
not a new command.

### "Settle" must never delete a record while a stage stands

A claim whose destination record goes while its stage stands is read as a copy's own,
and the next command removes the folder on the private-directory check alone.
This host held a folder of that shape once,
recorded in issue 6296.
So every sentence this proposal writes about a claim says what it deletes,
and no answer deletes a record while a folder stands.

### The README's summary of the stage rule contradicts its own fuller passage

The passage at `package/git-policy/cli/README.md:762` says a stage nothing proves is named,
left whole and kept.
`package/git-policy/cli/README.md:7431` says a stage a plain copy fills is decided by its maker,
and `:7445` says that is what removes a stage whose add was killed long ago.
A reader who stops at the first passage reads the opposite of what the code does.
This is a defect of the package's own documentation,
and it is work,
not a question.

### The owner's handover entry for this proposal says the folders stay

`doc/handover/questions-for-the-owner.md:816` names this proposal and its ranking.
The entry now carries the coordinator's note of the owner's answer of 2026-11-29.
The replacement text for that entry is in the round's report,
which the coordinating session carries over,
because a round does not write in that file.

### The launcher's add is killed before it records its binding

The first writing asked this as its fifth question.
It is a fact rather than a preference,
and issue 6563 records it:
adds were killed at their bound while many were in flight.
So it is not in the owner's list.

## What could not be measured

- A stage the snapshot rung made.
  A btrfs subvolume and its `.made` record need a btrfs fixture root or a guest,
  and this home is ZFS.
  This is the one route where the folder's own record proves it and the reaping removes it without the maker.
- The ZFS clone route,
  and any removal the wrapper serves with a subvolume destroy.
  Both need `/dev/zfs` on this host's pool,
  which is not a run's to open.
- A worktree removed with `rm -rf` rather than `git worktree remove`.
- The byte comparison of the seven stages whose entries the source still holds at the same kind and size.
- The 210.9 s command of the first writing.
  It was one run with no control arm on `0.6.1-alpha.47`,
  and this round did not reproduce it on either arm.

## Where the readings are

`doc/planning/cli-git-owed-ignored-state-copy-of-a-removed-worktree-evidence.md` holds:

- the fixture's shape and the exact command lines that ran,
- each scenario's output,
  with `…` for the fixture root,
- this checkout's counts,
  sizes and times,
  with the instant of each,
- each standing stage's entries against the source its record names,
- the release and tag facts,
  with the commands that answer them,
- what cannot be measured again.

The runs themselves stood in the round's scratch folder,
which expires a day after its last change.
Nothing the page rests on is only there.
