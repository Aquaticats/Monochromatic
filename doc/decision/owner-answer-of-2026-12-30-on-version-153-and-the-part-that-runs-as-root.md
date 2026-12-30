# Owner answer of 2026-12-30 on version 153 and the part that runs as root

This page was **written by Claude**.
The question was asked in the question tool on 2026-12-30 shortly after 03:03 (-05:00)
and answered before 04:01.

## The question and the answer

Asked:
"Should I release version 153 of the Git program and install it?",
with the choices to install it for the account and for root (recommended),
for the account only,
or to wait.

Answer,
in the owner's own words:
"Realse,
install.
But why is this even necessary to install for root?
Are we missing something?"

## Why root takes part

Each worktree on ZFS is a file system of its own,
and on Linux only root can mount one.
The manual page `zfs-allow(8)` says that the permissions for mounting
"cannot be delegated because the Linux mount(8) command restricts modifications of the global namespace to the root user".
Root runs its own copy of the program,
because a program in the account's home folder can be replaced by anything that runs as the account.

## What was missed

Root's copy was replaced because the version number had changed.
The program is one file
([One program only](cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md)),
so root's copy differs in every version,
also when nothing root runs has changed.

Measured on 2026-12-30 by following the `use` lines from the folder root's code starts in,
tests left out:

- From `0.6.1-alpha.149` to `.150`,
  20 changed files are reached.
- From `.150` to `.151`,
  6.
- From `.151` to `.152`,
  7.
- From `.152` to `.153`,
  none of 62 changed files.

The reading covers this package's own source.
It does not cover `Cargo.lock`,
the compiler,
or whether root reaches a change in another package it names.
Until the evening of 2026-12-29 root had `0.6.1-alpha.149` while the account had `.151`,
and worktrees were made and removed.

## What follows

Asked in the question tool at 04:42 when root's copy should be replaced,
with the choices "Only when its part changed",
"With every version" and "A small program of its own",
the owner chose
`Only when its part changed (Recommended)`,
with no words added.
The option said that the version numbers of root and the account can differ then,
and that the comparison does not cover outside libraries or the compiler.

- Root's copy stays at `0.6.1-alpha.152`.
- Root's copy is replaced,
  and the owner asked for a touch of the security key,
  only when a release changes something root's code reaches.
- Nineteen older copies of root's program stand in `/usr/libexec/monochromatic-git-policy-cli/`,
  about 456 MB on the disk.
  They go with the next replacement,
  because deleting them needs the key too.

## How it went

The release was out at 04:22 and installed for the account at 04:34:58.
Its ZFS suite and its release check were green at 04:39
([52717816734](https://github.com/Aquaticats/Monochromatic/actions/runs/52717816734)).
The first two worktrees made with it took 3.9 and 3.2 seconds;
with `0.6.1-alpha.152` the median of 43 was 6.1 seconds and the fastest took 5.2.
Both were made while root still had `0.6.1-alpha.152`.
