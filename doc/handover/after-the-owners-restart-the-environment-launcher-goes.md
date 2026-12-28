# After the owner's restart: the environment launcher goes

Written by Claude on 2026-12-28T03:35:00-05:00.
This page holds only what is open.
Why it is done:
[the decision on folders after `cd` and the launcher](../decision/chromapm-adds-folders-to-path-after-cd-and-the-environment-launcher-goes.md)
and [every tool with a hook in every shell](../decision/every-tool-of-ours-works-in-fish-bash-zsh-and-pwsh-and-installs-its-own-hook.md).

## What is open

Look at the first nightly update without the launcher,
the run of `toolchain-daily-update.service` in the night to 2026-12-29:
its steps find every program,
and nothing in its journal names `launcher`.
Then delete this page.

A failure of the step "update the Cargo locks" is not the launcher's:
on 2026-12-28 no release of `field-offset` was both allowed and a day old
([issue 7335](https://github.com/Aquaticats/Monochromatic/issues/7335)).

## Questions that wait for the owner

They are in [questions for the owner](questions-for-the-owner.md):
`async-prompt` in fish and zsh,
the tools of a project in the commands of agents,
and copies of fresh files on ZFS.
