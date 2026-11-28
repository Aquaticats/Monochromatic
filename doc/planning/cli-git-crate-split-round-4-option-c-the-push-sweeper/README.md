# Question 4's option C drawing: the `push/` sweeper, as compiled and linted

Status:
unapproved and non-final,
a record of one run on 2026-11-28 and nothing more.
This folder is the evidence bench of
`doc/planning/cli-git-crate-split-round-4-the-five-changed-signatures.md`,
question 4's option C,
which the proposal recommends for the after-stop action.

## What it holds

- `drawing.diff`:
  the patch,
  produced by `git diff` in the worktree after the drawing was in place.
- `new-file-sweeping_the_locks_a_stopped_step_left.rs`:
  the one file the patch adds,
  copied whole because `git diff` of an untracked file is empty.
  The copy carries doc comments the package's linter requires on every `use`,
  `impl` and function,
  which the tree that compiled did not have;
  those comment lines are the only difference between this copy and the compiled file.
- `cargo-check.txt`:
  the whole output of the compiler run on the drawing.
- `linter-the-unedited-tree.jsonl`:
  the linter's findings on the tree without the drawing,
  one JSON object per line.
- `linter-with-option-c.jsonl`:
  the linter's findings on the tree with the drawing.
- `linter-the-unedited-tree.stderr.txt` and `linter-with-option-c.stderr.txt`:
  what the linter wrote to standard error,
  96 bytes of it.

## The two runs, and what they printed

Both ran in the worktree
`/home/user/Monochromatic/.claude/worktrees/pi-crate-split-round-4-proposal-third-revision-one-mechanism-per-option-what-compiled-and-the-merge-red-question`,
each in its own `systemd-run --user --scope --slice=agent-work.slice`
with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight` and `RuntimeMaxSec`.

The compiler:
`cargo check --locked --offline --all-targets` in `package/git-policy/cli`,
whose output is in `cargo-check.txt`,
and whose last line reads
``Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.66s``,
with no warning.

The linter:
`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint package/git-policy/cli`
from the worktree's root,
once without the drawing and once with it.
Both printed 26 findings,
and the two files here are identical by rule and severity:
12 `rust/folder-uses-links`,
13 `rust/max-lines`,
and one `rust/avoidable-closure` warning,
which is the rule the linter says it cannot run
because the Dylint driver for this toolchain is absent.
None of the 26 names a file the drawing changes,
and the drawing adds no `rust/file-order-in-folder` finding,
which option A's tree did print.

## How to read the drawing

It replaces the watcher's `locks: LockLedger` parameter with
`after: Option<Arc<dyn AfterTheStop>>`,
declares `trait AfterTheStop: Send + Sync` in
`child_watch_clock_marks_and_stopping.rs` (the lowest of the three watcher files),
adds `push/sweeping_the_locks_a_stopped_step_left.rs`,
and has the three call sites build the sweeper instead of a ledger.
The lock folder is then named only inside `push`,
which already uses it (`layout-allow-list/folder-rule.txt:867`),
and `transaction` and `repo_read` already name `push`
(lines 954 and 898),
so no folder's `uses/` list changes today.

## What it does not show

It does not show behaviour:
no test ran,
no watcher was stopped,
and nothing counted a swept lock.
The two folder uses option A would add are absent here,
and that absence is what the two linter files are for.
