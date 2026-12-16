# The lifetime of a drawn shadow tree, and the clock that cannot take it during one

Status:
**unapproved and non-final**.
The owner declares completion.
Written by the round on branch
`fix/git-policy-cli-a-drawn-shadow-tree-a-live-command-holds-survives-the-clock-stepping-forward`,
for issue 6445.
The round's record is its commits and this page.

## The question this page answers

The service draws a shadow tree out of the pool and hands it to a commit,
and the commit builds in the tree where it stands
(`src/native/shadow/shadow_drawn.rs`).
A tree is somebody's while the command that took it lives:
that command renews the tree's own time every `SCRATCH_REFRESH_EVERY`
(`src/native/landing/service_scratch_renewal.rs`),
and the sweep removes a drawn tree nothing renewed once it is past `SCRATCH_TREE_ABANDONED_AFTER`
(`shadow_drawn.rs`,
`sweep_drawn`).
No lock is written,
so no lock can be left held,
and the two ends of the question are a command that renews and one that stopped
(`doc/planning/git-policy-cli-shadow-pool-claim-rename-options.md`,
"The sweep,
and how a tree in use is told from an abandoned one").

The owner was asked whether a drawn tree may stand with no end.
The answer of 2026-11-15 to 2026-11-16 was **"A lifetime"**,
and for its span **"Author measures and proposes"**
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:126` to `:128`).
This page is the measurement and the proposal that answer asked for.

## What the sweep read, and why a stepped clock took a live tree

On `main` before this round the sweep judged a drawn tree by one number:
the modification time of the tree's own folder,
read against the wall clock's now (`nothing_holds`).
The figures that decide how much room that leaves are these.

- `SCRATCH_STALE_AFTER` is 86,400 s
  (`src/native/foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs:79`).
- `REFRESHES_PER_STALE_AGE` is 24 (`src/native/foundation/scratch_location.rs:81`),
  so `SCRATCH_REFRESH_EVERY` is 86,400 s / 24 = **3,600 s**
  (`src/native/foundation/scratch_location.rs:90` to `:91`).
- `SCRATCH_TREE_ABANDONED_AFTER` is 2 * 60 * 60 s = **7,200 s**
  (`src/native/landing/service_scratch_abandonment.rs:54`).
- The margin one renewal span leaves under the bound is 7,200 s - 3,600 s = **3,600 s**.

The figures were read from the sources with these commands,
and the division was made as the code makes it:

```sh
rg -n "^pub const SCRATCH_STALE_AFTER|^const REFRESHES_PER_STALE_AGE" \
  package/git-policy/cli/src/native/foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs \
  package/git-policy/cli/src/native/foundation/scratch_location.rs
rg -n "^pub const SCRATCH_TREE_ABANDONED_AFTER" \
  package/git-policy/cli/src/native/landing/service_scratch_abandonment.rs
node --input-type=module -e '
const stale = 24 * 60 * 60;
const perStaleAge = 24;
const span = Math.trunc(stale / perStaleAge);
const bound = 2 * 60 * 60;
console.log(`span ${span} s, bound ${bound} s, margin ${bound - span} s`);
'
```

A tree renewed at one beat is therefore judged against a bound that is one renewal span away from its next beat.
The renewal's wait is a relative timeout
(`service_scratch_renewal.rs`,
`waited.recv_timeout(every)`),
and the kernel counts a relative futex timeout on `CLOCK_MONOTONIC`
(`man 2 futex`,
the `FUTEX_CLOCK_REALTIME` paragraph,
whose words are that the kernel measures the timeout against the `CLOCK_MONOTONIC` clock,
where that option is not set).
So a wall clock that steps forward does not shorten the wait:
the tree's age grows by the whole step,
and the next renewal is still a beat away.

On `main` a wall clock that stepped forward by more than 3,600 s therefore made
a tree a live command was building in read as one nothing renewed,
and the sweep removed it under the commit.
That is what time synchronisation leaves after a machine resumes from a longer suspend,
and issue 6445 records it happening to a live commit.

## What a renewal writes now

A renewal writes a reading of the clocks beside the tree,
in a file named after the tree with `.renewed` on the end,
inside the worktree's drawn folder
(`src/native/shadow/shadow_drawn_renewal_reading.rs`).
The reading is a `ClaimTime` (`src/native/landing/claim_time.rs`):
the machine,
the boot,
the monotonic clock's milliseconds and the wall clock's seconds,
written as one text and published by one rename.
The sweep judges a tree that a reading names by that reading:

- within one boot the monotonic clock says how long the tree went unrenewed,
  whatever the wall clock did;
- a reading of an earlier boot of this machine is a host that restarted,
  which ended every command that could have held the tree,
  so the tree goes at once;
- where neither reading names the boot,
  the wall clock is the fallback `claim_time.rs` already states.

The renewal still writes the tree's own modification time beside the reading,
because that is what a release before this one reads,
and a tree this program holds must be fresh to that sweep too.
The service writes the same reading when drawing a member,
before handing out its path.
The client renews it immediately on taking the tree.
The service also refreshes the member's modification time before moving it into view.
A tree from a release that left no reading or whose reading cannot be written or decoded
still goes by modification time.

No lock is written and no process is asked about,
so the planning page's decision stands word for word:
the reading is the fact that decides,
it is written in one rename,
and the two ends of the question are a command that renews and one that stopped.
A reading whose tree has gone is removed by the sweep that finds it,
however the tree went.

## The measurement: how far a clock step must move to take a live tree

Before this round:
**more than 3,600 s**,
the margin one renewal span leaves under the bound.
The control `a_tree_a_command_holds_is_kept_when_the_wall_clock_steps_forward` was committed alone as `3ba2c8b74b`,
before any change to the sources,
and it was run against `main`'s sources on a rented machine.
It holds a drawn tree and asks the sweep for the moment a machine that resumed from a longer suspend reads,
`SystemTime::now() + nothing_holds_after() + SCRATCH_REFRESH_EVERY`.
It failed there:
the module's run answered `14 tests run: 13 passed, 1 failed`,
with this line.

```text
a tree a live command holds is kept whatever the wall clock reads: [".../monochromatic-git-policy-cli-shadow-drawn/main/drawn-78af1f80-5042-464a-86dd-856684aef424"]
```

After this round the wall clock no longer decides a tree a renewal named,
so no step this machine can be given takes one.
The control states it twice in one run:
the arm that plants the bound plus one renewal span keeps the tree,
and the arm that plants a century of wall clock
(`SCRATCH_STALE_AFTER * (365 * 100)` s = 3,153,600,000 s) keeps it too.

The pair beside it states that the bound still means something.
`a_tree_whose_command_stopped_goes_a_bound_after_its_last_renewal` keeps a tree renewed one bound minus a minute ago,
removes one renewed one bound plus a second ago,
and removes at once a tree whose reading names a boot this machine is no longer in.
The two arms that state an age a control cannot wait out write the reading by hand through the production writer,
with `ClaimTime::from_parts`,
which is the shape `claim_time.rs` gives a control that states what the clocks showed.
Those readings name no boot,
so they are judged by the wall clock,
which is `claim_time.rs`'s own fallback.

## The span proposed

**Two hours**,
which is `SCRATCH_TREE_ABANDONED_AFTER` as it stands,
now measured on a clock a time step cannot move.

The reasons for two hours are the ones the constant already records
(`src/native/landing/service_scratch_abandonment.rs`,
`:43` to `:54`):
the longest whole commit in the commit timing log of 2026-11-03 was 750.6 s,
`ANSWER_CEILING` ends every wait of a commit at 20 minutes,
and two hours is six times that ceiling and about ten times that longest commit.
What this round adds is that the two hours are hours of the machine's own time:
a wall clock that steps forward or back neither shortens nor lengthens them.
So the lifetime a drawn tree may stand un renewed is one bound from its last renewal,
the most a tree can stand past its holder's death is that bound,
and no step of the clock takes a tree inside it.

## What this leaves open, and why

- The sweep can see a tree after the rename and before its first reading is published.
  Until publication the fallback is the modification time the service refreshed before the rename.
  A wall step during that interval can still invalidate the draw.
  The service checks the moved member before offering it.
- A host with no boot ID falls back to the wall clock for a reading,
  which is the limit `claim_time.rs` states.
- A reading that cannot be written leaves the tree judged by its modification time,
  which is the rule this round replaced.
- The two residues the round merged as `782d52e4e4` named stay named there.
  The forward clock step is mended by this round for a tree a command holds.
  The microseconds between a sweep's decision and its removal were mended on 2026-12-16
  by a shared `flock` claim on the tree's own directory
  (`tree_held_by_a_live_process.rs`):
  a sweep takes it exclusively before removing and keeps it through the removal,
  and a commit that cannot take it gives the tree up and builds in another.
  A commit that loses its shadow at any of the three windows before the read-back
  builds once more in a new tree and lands
  (`service_native.rs`,
  `build_with_git`).
- A kill inside the one write of a reading leaves the staging file that write makes beside the tree,
  which keeps the worktree's drawn folder standing until a person removes it.
  The reading itself is unchanged by such a kill,
  and the next sweep of that folder leaves the staging file alone,
  because it is not a name this program writes.
  What that costs is one small file in a folder the wrapper owns;
  what it does not cost is a tree,
  a commit,
  or a reading.

## Checking the offer at 2026-12-13T03:27:50+00:00

Codex tested the period between the service handing out a path and the commit taking that path.
The check in `9c4f0f8d46` first swept at ordinary wall time,
then supplied a wall reading one refresh interval beyond the abandonment bound.
The latter sweep removed the offered tree.
The controls for a tree already held and an abandoned offer both passed.

At `c2aee5e647` the same client obtained the offered tree and built in it.
All 48 selected shadow tests passed.
The expiry checks age both the renewal reading and the tree when a reading exists.
A separate tree without a reading still expires by modification time.
The test supplies a time to the sweep.
It leaves the workstation clock alone.
Owner review is open.

## What the controls rest on

- `a_tree_a_command_holds_is_kept_when_the_wall_clock_steps_forward` rests on `HandedShadow::hold`,
  on `sweep_drawn`,
  and on the constants above.
  It was red on `main`'s sources and it is green here.
- `a_tree_whose_command_stopped_goes_a_bound_after_its_last_renewal` rests on `ClaimTime::from_parts`,
  which states the two readings a control cannot wait out,
  and on `ClaimTime::is_past_the_boot_of`.
- The handoff and expiry checks build on the controls merged as `782d52e4e4`.

Nothing here was run against a real stepped clock:
no test can step this machine's clock,
and every reading is stated as the two numbers the rule is handed.
The claim that a real step no longer takes a live tree therefore rests on the
rule being a function of the reading alone,
which is what the stepped-clock control shows.
