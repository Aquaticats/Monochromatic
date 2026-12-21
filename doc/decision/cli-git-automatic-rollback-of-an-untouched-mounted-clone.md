# Automatic rollback of an untouched mounted clone

## Owner answer recorded at 2026-12-20T21:37:22-05:00

For [issue 7138](https://github.com/Aquaticats/Monochromatic/issues/7138)
the owner answered the [choice about interrupted adds][choice] in the question tool.

> B. Keep automatic rollback of untouched clones.
> Retain the current scans and their cost while looking for a cheaper way to prove no files changed.

This keeps automatic cleanup after the clone was mounted but before the replacement Git pointer was ready.
An unproved tree stays intact.
The wrapper must still protect edits and refuse to run Git against a copy of the checkout's administration.
The proposal to require manual cleanup even for an untouched clone was declined.

Codex recorded the answer.
It accepts the [measured cost][timing] while the search continues.
It does not change ZFS permissions or authorize dropping the checks.

[choice]: ../planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md
[timing]: https://github.com/Aquaticats/Monochromatic/issues/7133#issuecomment-7899639124
