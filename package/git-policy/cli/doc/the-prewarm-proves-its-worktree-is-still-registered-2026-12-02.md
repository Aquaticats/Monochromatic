# The prewarm proves its worktree is still a registration before it writes there

Unapproved and non-final:
the owner declares completion.
Written 2026-12-02T09:00:11-05:00 by the round that answered issue 6298.

## What the round found

`git worktree remove` reports success only for a folder that is gone,
and the copy,
the relink and the filling are the three programs of this wrapper that write into a new worktree after its add
returned.
Two of them proved the directory they write into;
the Cargo prewarm proved nothing.
`prewarm_awaiting_with` walked its record's workspaces and called the filling for each
(`src/native/repair/package_repair_prewarm_job.rs`),
and the filling's first write made the destination's own directory
(`make_the_destinations_own_directory`,
`src/native/repair/package_repair_prewarm_job_names.rs`).
With the default layout the destination is `<worktree>/target`,
so that one `create_dir_all` made the worktree folder again at the name a removal had freed,
which is the state issue 6298 reports after a removal that answered success.

## The change

Each workspace the record names is now preceded by the proof the relink already makes,
that the directory the record names is still a registration of this repository:
the worktree's `.git` is a pointer to a directory directly below `<common>/worktrees`,
that registration's back-link names the pointer,
and its common directory is this repository
(`src/native/worktree/worktree_registration_proof.rs`).
A refusal is worded by the relink's own answer
(`src/native/repair/package_repair_relink_job_worktree_proof.rs`):
a directory that is no worktree of this repository any more settles the item as skipped,
and one whose registration could not be read now keeps its claim and is tried again,
and nothing of the job is written when the proof refuses.
The proof is made again before every workspace,
because the filling of one workspace can take minutes.

## The controls

Both live in `src/native/repair/package_repair_prewarm_job_tests.rs`,
and both drain a record through the job's own entry point,
in a fixture repository with one linked worktree made by real Git and no mount of its own:

- `a_prewarm_whose_worktree_was_removed_before_the_drain_leaves_its_name_absent`
  runs a real `git worktree remove --force` between the queue and the drain,
  and reads the filesystem from outside the job:
  neither the build directory's name nor the worktree folder is there afterwards,
  and the verdict is the job's skipped answer naming the worktree the record carries.
- `a_prewarm_whose_worktree_still_stands_fills_it`
  drains the same record without the removal and publishes the copy under the worktree's build directory name,
  so the first control cannot pass by filling nothing.

Before the change the first failed,
with the folder the removal freed made again and the clean then failing on the program that went with it:

```text
and the folder the removal freed is not made again: Failed("the copy of /home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-27329/native-unit-27329-0-prewarm-worktree-removed/source-build could not be cleaned (/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-27329/native-unit-27329-0-prewarm-worktree-removed/bin/cargo could not start: No such file or directory (os error 2)), so nothing was published and everything staged for it was removed. The clean itself never writes the worktree's Cargo.lock (`--locked`): a lock it refuses is resolved by Cargo first, and the checked-out bytes go back over bytes only that resolution wrote, so a write of yours stays yours. The reason above names what to fix, and the next add fills the copy.")
```

After it,
both pass,
and so do the other controls of the module,
three of which now write the three records Git leaves for a linked worktree first
(`register_the_worktree`),
because the record they drain has to be one an add could write.

## What the measurement needed

`src/native/binary/binary_housekeeping_beside_a_commit_tests.rs`
plants a queue of prewarm records to measure a person's commit beside it.
It named the main checkout,
whose `.git` is a directory rather than a registration's pointer,
so the proof skipped every record and the lane cloned nothing.
Its queue names a linked worktree now,
which is what an add's own record names.

## What the documents say

`SPEC.md`,
in the paragraph that begins "The writer's own answer is the other half",
and `README.md` after the sentence about the installation,
name the prewarm among the writers that prove their destination.

## What was run

On a rented machine of this round,
with the size the decision fixes,
and again after the last merge of `origin/main`:

- `native:rented:check` passed,
  exit 0.
- `native:rented:clippy` passed,
  exit 0.
- `native:rented:test` with the prewarm job's module as its filter passed,
  exit 0.
- `native:rented:test` with `source_guard::` as its filter passed,
  exit 0.
- `native:rented:test:binary` with the housekeeping measurement as its filter passed,
  exit 0.
- `mise run //package/git-policy/cli:format:rust -- --check` exited 0.

The three checks ran again on a second machine of the round's prefix after the last merge,
because that merge brought another round's Rust files:
each passed,
exit 0,
and that machine was destroyed too.

The calls before those failed only on the provider's own answers:
its instance listing answered 500 while the machine stood,
and each such call was run again.
A create in `DE1` reached the provider's `ERROR` status twice,
and the same size was made in `GRA11` on the next call.
The branch scan of `package/mvm/cli` named six findings on one file this round did not change,
`package/git-policy/cli/doc/the-five-controls-of-the-executables-target-where-the-fixture-root-can-snapshot-or-reflink.md`,
whose lines name machines of other rounds that stand now;
nothing this round added was named by it.

## What is open

- The proof is made before every workspace,
  and the filling of one workspace can take minutes,
  so a removal that lands inside a filling is seen only by the next proof:
  the folder can be made and then taken with the worktree,
  and the copy published into a folder that is gone is lost with it.
  Closing that window needs the worktree held open the way the relink holds it,
  which this task's controls did not ask for.
- Issue 6298's own sighting was the ignored-state copy (`node_modules/.pnpm-store`),
  and its reproducer,
  a script that adds,
  applies a patch and removes three worktrees in a row,
  was not run by this round.
  What this round proves is the Cargo prewarm,
  which was the one writer left that proved nothing.
