# The entry the subvolume carry finds absent is the wrapper's own lock-holder record

UNNAPPROVED AND NON-FINAL.
The owner declares completion.
This round did what is written below and checked it as written below;
"Open" at the end says what is not settled.

Issue 6827:
`subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree`
of the `native_binary` target failed in two whole runs of that target on rented machines on 2026-12-01
and passed in three,
with the migration refusing because one entry of the old tree was absent from the destination.

This doc is the round's report,
one section per step of the brief,
brought up to date after each step.

## What makes an entry absent from the destination and predating the catch-up

The refusal is the `--remove-old` (and the `--rollback`) command's own,
not the migration's:
`subvolume_rollback_removal.rs` runs `carry_late_writes` before it deletes the old tree,
and `subvolume_rollback_carry_back.rs` calls it `late writes (files written to the old tree after the catch-up)`,
which is `Run::pass_late` with `update_only` and `created_since: Some(since)`
(`subvolume_run.rs`).
`since` is the second the migration recorded for its `catchup` step,
`Journal::seconds_of("catchup")`, whole seconds since the epoch
(`subvolume_journal.rs`).

An entry is **absent from the destination** when `symlink_metadata` of that path in the checkout fails,
and **predating the catch-up** when the old tree's `mtime` in whole seconds is less than `since`:

```rust
// subvolume_sync_source_child.rs, Pass::handle_child
let existing: Option<Metadata> = std::fs::symlink_metadata(&destination).ok();
let older_than_since: bool = match self.options.created_since {
    Some(since) => metadata.mtime() < since,
    None => false,
};
if existing.is_none() && self.options.update_only && older_than_since {
    self.stats.left_out.push(relative);
    return Ok(());
}
```

The two conditions exist to protect a person's work:
an entry the checkout lacks that predates the catch-up was deleted in the checkout on purpose,
or was put back into the old tree from a backup,
and no check tells the two apart,
so the command counts it,
writes its relative path to `.cli-git-migrate-<name>.left-out.txt` beside the checkout,
and refuses to delete the old tree until `--discard-left-out` says the loss is meant
(`README.md`, "`--remove-old` first carries into the checkout…").

The comparison is in whole seconds on both sides,
which is where the alternation comes from:
the same two trees refuse when the record's second is earlier than the catch-up's second
and carry it over (one file copied) when both fall in one second.

## The entry, and the run that named it

BOTH RUNS OF THE OLD LOGS AND THIS ROUND'S OWN RUN: TO BE WRITTEN.

## The writer and the moment

TO BE WRITTEN.

## Whether a person's migration meets the same moment

TO BE WRITTEN.

## The cause, and the mend

TO BE WRITTEN.

## The control, red before the mend

TO BE WRITTEN.

## The count afterwards

TO BE WRITTEN.

## What was not verified, and why

TO BE WRITTEN.

## Choices this brief did not decide

TO BE WRITTEN.

## What was not run, and why

TO BE WRITTEN.

## Nothing of this round is left

TO BE WRITTEN.
