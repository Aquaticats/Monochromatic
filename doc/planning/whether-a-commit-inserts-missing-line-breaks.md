# Whether a commit inserts missing line breaks itself

Status:
unapproved and non-final.
Written 2026-12-16T12:13:46-05:00 by the round that ran the trials.
No review by another vendor has read it.
Nothing here is decided and no program was changed.
This page updates the options of `doc/planning/repository-linter-stays-at-zero.md`.
Behaviour claims rest on real invocations in throwaway copies unless a source file or run 49823707806 is named.

## What is on record
`package/git-policy/cli/SPEC.md` in "Merges and commits never fail" (lines 12154 to 12161)
records the owner's rules of 2026-11-03:
"Auto merging should never fail."
"Manual merge should never fail too."
"Commits should never fail."

## What happens today
`markdown/autofix` in `monochromatic-git-policy-cli.config.jsonc` runs `lfs-image-url` at `warn` over staged Markdown.
`markdown_rule_from_name` in `typed_settings.rs` of `package/git-policy/cli` accepts no other rule.
The wrapper runs the embedded linter in process and puts corrections into the commit's private index.
In a throwaway clone today a commit with a missing line break succeeded and its committed file kept the long line.
A Markdown file with bytes that are not UTF-8 is skipped and its commit succeeds unchanged.
`monochromatic-lint` on it exits 2 with `core/processing-failure`.
Since 2026-12-16 a push runs the whole linter on the files it changes.
`.github/workflows/push-checks.yml` runs `ci-push-checks-lint-changed.ts` marked `ci-push-checks-static-changed-v3`.
`c929fed479a` bumped that marker on 2026-12-15T22:09:41-05:00.
With no record under it the first push run 49823707806 on 2026-12-16 linted the whole tree.
It reported 3,835 errors of `markdown/semantic-line-breaks` in 85 files.
3,726 were in 52 Markdown files and 109 in 33 Rust doc comments.
`doc/handover/cli-git-rust-implementation.md` held 1,628 of them.
The check failed and a failed check writes no record so later pushes lint the whole tree again until a pass.
Covers Markdown and MDX and Rust and workflow and action YAML and fails outside the wrapper's layout exemption.
It runs after auto-push has made the commit public.

## Options

### The commit applies the fixer
How it works:
Add `semantic-line-breaks` to the rule set and run the embedded fixer on the Markdown bytes the commit will save.
A linter crash or timeout must become a skipped file with a warning.
The source has that path end the stage failed with exit 2 even at `warn`.
What it changes for good:
Every Markdown commit through the wrapper carries the breaks with no command to remember.
What it gives up:
Rust doc comments and workflow YAML stay with the push check.
Commits outside the wrapper or under `--no-enforce-markdown/autofix` bypass it.
With `--no-only` a partly staged file is fixed only in its staged bytes and the worktree keeps its old words.
The repository's `commit-only` rule requires named paths and a named path commits the whole worktree file.
A file the fixer cannot read is skipped and its commit lands unchanged.
Tried in a throwaway clone with its own home folder.
A release build of the patched wrapper ran five alternating rounds against the same commit with `markdown/autofix` off.
One 14 KB document with two findings took 0.84 to 1.31 times the control.
That is 541 to 904 ms off and 644 to 870 ms on and it stayed inside the control's own spread.
Fifty documents took 1.40 to 1.53 times the control (614 to 715 ms off and 922 to 1003 ms on).
The fifty were the smallest fifty of the 52 Markdown files in that run.
All fifty rendered the same HTML with pandoc before and after and only line breaks and blockquote markers changed.

### The driver fixes a run's Markdown when it ends
How it works:
When a Pi run's unit ends the driver finds Markdown changed since the run's base.
It runs `monochromatic-lint --fix` in the worktree and adds one commit with the fixed files to the run's branch.
A failure reports and lets the run end.
What it changes for good:
Documents written by Pi runs are fixed before review or merge and a branch that later lands fast-forward is covered too.
What it gives up:
Commits by other authors and outside Pi runs bypass it.
It adds a commit to every branch that wrote a document after the agent's last turn.
Tried in a throwaway clone with its own home folder using a script for the end step in three alternating rounds.
One document took 2.65 to 3.97 times the same end step without the fixer (218 to 232 ms against 615 to 902 ms).
Fifty documents took 3.35 to 5.00 times (259 to 394 ms against 1157 to 1320 ms).
The added commit is most of that time.

### The merge applies the fixer
How it works:
Before the wrapper writes a merge commit from Git objects it runs the fixer over the Markdown files the merge changes.
A file it cannot read or a failure leaves the merged bytes as they are and the merge lands.
What it changes for good:
A branch from any author arrives on main with fixed Markdown and no extra branch commit.
What it gives up:
It only sees merges that make a merge commit.
Of the last 200 first-parent commits on main this branch started from 54 have one parent and no merge commit to rewrite.
A fast-forward merge tried in a throwaway clone landed its long line unchanged.
Direct pushes and commits on main bypass it.
Tried in a throwaway clone with its own home folder using native `merge --no-commit`.
The option is not built so a script stood in for the fixer in three alternating rounds of the same merge sequence.
One document took 1.31 to 1.43 times the control (691 to 762 ms against 982 to 999 ms).
Fifty documents took 1.38 to 1.99 times (809 to 907 ms against 1253 to 1738 ms).
The option arm's merge commits held inserted breaks in all fifty files and the control arm's did not.
The prototype's `git add` step is part of its time.

### The push check covers the whole tree and is required
How it works:
Make the existing push check required and run it over the whole tree on every push.
The closure check runs in the same job or in a second one.
What it changes for good:
It covers Rust doc comments and workflow shell rules and commits outside the wrapper.
The first run already found all 3,835 breaks.
What it gives up:
It reports after auto-push has published the commit and it fixes nothing.
Marking it required is the owner's branch-protection setting.
A failed run writes no record so every push until a pass lints the whole tree.
Tried in a throwaway clone with its own home folder in three alternating rounds of the same program.
The whole-tree arm took 14,153 to 23,641 ms and the changed-files arm took 70 to 102 ms.
The ratio was 186 to 233 times per round.
Both arms ended with status 1 on findings.

### The daily update runs the whole linter and opens an issue
How it works:
Add a whole-tree linter run to the existing daily update and have it open or update one issue with counts by rule.
What it changes for good:
No author acts and one place measures the count and it covers Rust doc comments and bypassed commits.
What it gives up:
Findings can stand for up to a day and nothing inserts the breaks and it adds the whole-tree run to the daily job.
Tried in a throwaway clone:
The whole-linter command took 14,153 to 23,641 ms and failed with the same findings as the push check.
The issue-opening step was not run because this run may not post to GitHub.

## Left out
Option A refuses a commit whose staged Markdown has a finding.
It cannot work because the owner's recorded rule is "Commits should never fail."
Option E installs the linter in the advisory workflow.
It cannot work because `.github/workflows/advisory-core.yml` was deleted on 2026-12-06 in `23344eba5e3`.

## Ranking
Ranking:
B > driver > merge > C > D,
because:
- B over driver:
  B fixes at the commit for every author through the wrapper and adds no commit.
  Driver fixes only Pi runs and adds one follow-up commit to their branch.
- driver over merge:
  Driver fixes a branch before any merge.
  A merge-only fixer cannot touch the 54 single-parent landings of the last 200 on main
  or the fast-forward merge that was tried.
- merge over C:
  Merge inserts breaks before the commit reaches main.
  C reports only after auto-push has published it and fixes nothing.
  C is still the only option that covers Rust doc comments and workflow shell rules.
- C over D:
  C reports on the push itself and D waits for the daily run and only opens an issue.

The options combine and B with C covers the commit path and the gaps of Rust doc comments and bypassed commits.
