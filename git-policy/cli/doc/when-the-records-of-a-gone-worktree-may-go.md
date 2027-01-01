# When the records of a gone worktree may go

The folder `.git/monochromatic-git-policy-cli/worktree-clones/v1` holds two
kinds of file that outlived their worktree:
the slot's numbered owner claim,
`<slot>.claim.<n>`,
and its retired mount receipt,
`<slot>.retired`.
Each kind has a reader,
and deleting one while that reader still needs it
breaks one of three things:
a removal that runs again,
a name used again while an old process holds the earlier claim,
or a mount that outlives its worktree.

## The claim, and what its reader needs

`take_claim` in `src/converting_the_main_checkout/single_owner_claim.rs`
reads the newest `<slot>.claim.<n>` before it publishes the next generation
by one exclusive `link` (`single_owner_claim.rs:271-339`,
`src/converting_the_main_checkout/single_owner_claim_files.rs:172-180`).
While that newest file names a live process,
a second add or removal for the slot stops with that process and changes nothing
(`single_owner_claim.rs:289-295`,
`src/converting_the_main_checkout/single_owner_claim_liveness.rs:110-130`).
A removal that waited for another holder reads the same claim again before
it unmounts (`worktree_removal_checking_under_the_claim.rs:102-140`),
and the worktree removal guard refuses a worktree whose slot still has a live
claim owner (`worktree_removal_hidden_edits.rs:477-501`).
`doctor` and the route report list the folder and name the live claim's process
(`printing_the_zfs_route_section_from_one_gather_of_facts/the_names_in_the_clone_record_folder.rs:263-268,319-330`).

Without the newest claim file,
two processes can both believe they own one slot name:
one command that read the old generation can publish generation `n + 1`
after the file it read is gone,
while another command that read the empty folder publishes generation `1`.
The claim module says the same at `single_owner_claim.rs:25-28`:
the newest generation was never removed because removing it let a command
that read an older generation create the same number again.
So the guarantee is kept in two places once this sweep removes a settled
slot's newest claim:
the collector takes the slot's own claim and holds it through the deletion,
and `take_claim` withdraws a published generation when the folder holds any
generation that was not in its earlier listing.

## The retired mount receipt, and what its reader needs

The receipt is published by a fully settled removal at
`retired_clone_mount.rs:105-140`:
`git-zfs-v1 <boot> <checkout-mount-id> <clone-mount-id> <binding-sha256> <path>`
(`retired_clone_mount.rs:70-85`).
Cargo shadow's `the_mount_git_confirmed.rs` reads it in `confirmed`
(`package/cargo-shadow/cli/src/lean_mounts/the_mount_git_confirmed.rs:226-269`).
It matches only while the receipt's boot is this boot (`:237`),
the current checkout mount number is the receipt's checkout (`:234`),
the receipt names the exact live observation (`:263-264`),
the binding,
registration,
path and mount are absent (`:265-267`)
and the checkout mount still answers the same number (`:268`).
When it matches,
Cargo forgets the remembered mount point
(`the_mount_git_confirmed.rs:321-365`).

Without the receipt a mount that outlived its worktree stays remembered:
`confirmed` returns false,
so Cargo keeps protecting the path and the toolchain cleanup waits on it
(`doc/troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md`,
"What a confirmed removal changes").
Deleting a receipt before its question can no longer be asked has the same
effect:
Cargo cannot match the observation any more.
Its question can no longer be asked when the receipt's boot is not the current
boot or its checkout mount number is not the current checkout's,
because `confirmed` compares those two fields with this boot and this
checkout (`the_mount_git_confirmed.rs:234-240`).
An older boot or an older checkout mount can never come back with the same
observation,
so the receipt has nothing left to answer.

## When each file goes

The service's collection runs beside a landing
(`src/the_background_commit_helper/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/service_repository_scratch_sweep.rs:191-214`).
For each slot with a claim or a receipt it checks,
under the slot's own claim:

- no other record of the slot stands:
  no binding,
  capture,
  inventory,
  attempt or leave-out list,
  the same set the cut-off add sweep reads;
- no Git registration stands at `<common>/worktrees/<slot>`;
- no mount stands at `<checkout>/.claude/worktrees/<slot>`,
  read through the mount table with `slot_mount_of`;
- if the checkout is the design's ZFS dataset,
  the pool answers that the slot's clone dataset is absent;
- a receipt goes only when its receipt's question cannot be asked any more,
  which is the boot or checkout mount mismatch at
  `the_mount_git_confirmed.rs:234-240`.

All five facts are asked again after the collector holds the slot's claim and
before anything is deleted.
No file is judged by its age.
A slot whose worktree stands or whose records still need settling keeps its
files.
A slot whose receipt still answers an observation in this boot and checkout
loses only its released claim:
the receipt stays until a later boot or with another checkout mount number
can no longer be asked.
One pass removes at most eight slots,
the same bound and thread the scratch sweep uses (`SCRATCH_TREES_REMOVED_PER_COMMAND`),
so what is there from before drains over several passes and no landing waits
for the whole folder.

## The order of a claim deletion and why two owners cannot both remain

1. The collector lists the folder and takes the slot's claim with `take_claim`.
   `take_claim` reads the newest generation and publishes the next one by one
   exclusive `hard_link` (`single_owner_claim_files.rs:172-180`):
   the kernel gives that name to exactly one caller.
2. While that claim file names this live collector process,
   `take_claim` of every add,
   removal or second collector answers Busy
   (`single_owner_claim.rs:289-295`).
   So no other writer can begin between the collector's checks and its
   deletion.
3. A claimant that listed the folder before the collector deleted the files
   may publish its planned generation after the deletion.
   `take_claim` lists the folder again after publishing;
   any generation that was not in its first listing,
   including a lower
   generation published by a fresh claimant that started after the deletion,
   makes the stale claimant withdraw and retry (`single_owner_claim.rs:319-339`).
   The fresh claimant either returned before the stale publish and sees the
   stale generation as newer,
   or sees it as unexpected on its own check.
   In both orders only one publication remains the newest live claim.
4. Under the held claim the collector deletes the older generations first and
   its own claim file last,
   so a stale publisher that arrives while any claim
   file stands meets a newer generation and withdraws.
