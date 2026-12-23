# Automatic rollback of an untouched mounted clone

## Owner answer recorded at 2026-12-20T21:37:22-05:00

For [issue 7138](https://github.com/Aquaticats/Monochromatic/issues/7138)
the owner answered the [choice about interrupted adds][choice] in the question tool.

> B.
> Keep automatic rollback of untouched clones.
> Retain the current scans and their cost while looking for a cheaper way to prove no files changed.

This keeps automatic cleanup after the clone was mounted but before the replacement Git pointer was ready.
An unproved tree stays intact.
The wrapper must still protect edits and refuse to run Git against a copy of the checkout's administration.
The proposal to require manual cleanup even for an untouched clone was declined.

Codex recorded the answer.
It accepts the [measured cost][timing] while the search continues.
It does not change ZFS permissions or authorize dropping the checks.

## Owner answer recorded at 2026-12-22T22:50:21-05:00

Claude Code asked,
in the text of a report:

> May the root-owned helper take a short-lived snapshot of each new worktree?
> Creating a worktree usually takes one to three minutes,
> much of it spent recording every file so an interrupted creation can't lose work (#7138).
> In a test,
> a snapshot took 11 ms and caught all 12 kinds of change I tried.
> I'd still measure it under real load before building it.
> The catch is that the helper gets a new job:
> creating and deleting those snapshots.

The owner answered:

> yes

So the root handler may create such snapshots of a new worktree's clone and delete them,
once the measurement under real load is made.
The account gets no new ZFS permission by this.
Automatic rollback stays,
and an unproved tree stays intact as before.
The [measurement][snapshot-proof] says what is known and what is not.

[snapshot-proof]: ../planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md#a-snapshot-after-each-phase-as-the-cheaper-proof-at-2026-12-22t222605-0500
[choice]: ../planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md
[timing]: https://github.com/Aquaticats/Monochromatic/issues/7133#issuecomment-7899639124
