# repository-move-cli

One-off tools for moving the repository and its worktree subvolumes to the 860 drive.
The design and the reasons are in `doc/planning/repository-on-the-860-drive.md`;
the manual for running them is `doc/runbook/repository-on-the-860-drive-guided-runner.md`.

## What it does

The commands typed in these recordings are `repository-move-scan` and `repository-move-copy`,
the package's bin names for `node package/repository-move/cli/src/list-uncommitted-work.ts`
and `node package/repository-move/cli/src/move-repository.ts`.
Before the first prompt,
each scenario's shell start-up prepares its sample Git repository under `~/Projects/demo`.

Show the uncommitted work that a move would strand in the repository and its worktrees:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-move/cli/asset/readme/list-dirty-worktrees.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/list-dirty-worktrees-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/list-dirty-worktrees-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/list-dirty-worktrees-still-light.svg">
<img src="asset/readme/list-dirty-worktrees-animated-light.svg" width="1024" height="420" alt="Terminal recording: repository-move-scan shows a changed and an untracked file in worktree a of an invented repository, then prints a table listing three worktrees with worktree a marked as having one changed and one untracked file.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

The scan writes a tab-separated table with the columns `path`,
`state`,
`changed`,
`untracked`,
`unfinished`,
`indexLock`,
`head` and `indexSha256`;
the recording shows the first six for the three worktrees.

A stopped merge and a held `index.lock` are listed in `unfinished` and `indexLock`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-move/cli/asset/readme/unfinished-merge-and-index-lock.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/unfinished-merge-and-index-lock-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/unfinished-merge-and-index-lock-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/unfinished-merge-and-index-lock-still-light.svg">
<img src="asset/readme/unfinished-merge-and-index-lock-animated-light.svg" width="1024" height="486" alt="Terminal recording: repository-move-scan shows a merge conflict in app.js, the held index.lock and the MERGE_HEAD marker file, then prints a table listing the main checkout with its held index lock and worktree a with the unfinished MERGE_HEAD.">
</picture>
</a>

Without `--run`,
the copy tool prints every step and runs nothing:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-move/cli/asset/readme/preview-copy-steps.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-copy-steps-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-copy-steps-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-copy-steps-still-light.svg">
<img src="asset/readme/preview-copy-steps-animated-light.svg" width="1024" height="552" alt="Terminal recording: repository-move-copy is given a small repository and empty move folders, prints the btrfs and systemd-run steps of a first pass, and ends with the line print mode: nothing was run.">
</picture>
</a>

## Tools

- `src/move-repository.ts` (bin `repository-move-copy`):
  the fail-closed copy by `btrfs send` and `btrfs receive`.
  Without `--run` it prints every step and runs nothing.
  Passes:
  `first` and `final` (copy),
  `freeze` and `thaw` (read-only flag with a manifest),
  `external-first` and `external-final` (plain folders by `rsync`).
- `src/list-uncommitted-work.ts` (bin `repository-move-scan`):
  a table of what a move would strand in every worktree.
- `src/run-repository-move.ts` (bin `repository-move-run`):
  the guided runner the coordinator runs:
  `prepare`,
  `cutover`,
  `thaw`,
  `rollback` and `status`.

The tools import only node's own modules,
so they run from the TypeScript source (`node src/move-repository.ts`),
with the absolute path of node when a root step runs them
(`sudo node` fails when node comes from the version manager).
Run `pants --no-pantsd export-codegen //package/repository-move/cli:build` and `pants --no-pantsd export-codegen //package/repository-move/cli:test.unit` for the built
bins and the tests.

## Records

Every record is keyed by the subvolume's UUID plus its path.
A resume after worktrees were added,
removed,
moved or replaced continues each subvolume's own records and prints what changed;
a copy name (`s000`,
`f000`) is never reused.
The UUIDs come from `btrfs subvolume list -u` (root only).
Its `path` column is relative to the parent named by `top level`,
so the tool rebuilds each full path from the parent chain.

## Deadlines

Each transfer has a deadline,
the whole run has a total deadline,
and every quick command has its own.
A transfer gets the smaller of its deadline and what remains of the total.

## Unverified

The real `btrfs send` and `receive`,
and the output of `btrfs subvolume list -u` for a subvolume nested in another nested subvolume,
were not run here (they need root).
The tests use a btrfs test double (`src/btrfs-test-double.ts`).
