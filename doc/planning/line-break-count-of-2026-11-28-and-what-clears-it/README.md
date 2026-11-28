# The count of `markdown/semantic-line-breaks` on 2026-11-28, and what clears it

Status:
written by an agent on 2026-11-28;
unapproved and non-final;
the owner declares completion.
This folder holds measurements and the commands that made them.
It clears no finding,
and it changes no file the rule reports.

## What was run

One run of the installed linter,
`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint`
at version `0.5.2-alpha.25`,
with no path argument and so over `.`,
from the root of a worktree of `main` at commit
`c20340be962cd9bee011f0dc8f89248e37fce2af`
(2026-11-28T17:19:19-05:00).
It started 2026-11-28T17:24:06-05:00 and exited `1` at 17:24:12,
in a scope capped at 12 GiB of memory,
six CPUs,
512 tasks and `IOWeight=1`.
It reports `34,623` findings of every rule,
`34,365` of them `markdown/semantic-line-breaks`,
in `274` files,
every one at `error`.

The command,
its scope,
what it left out and every count the record quotes are in
`commands.txt`,
`counts.txt` and `left-out-paths.txt`.

## What each file holds

`semantic-line-breaks.findings.tsv`:
the rule's findings as plain text,
one row per finding,
with the file,
the line and the column of the place a break belongs,
so the table can be checked against any later run.

`whole-repository-run.by-rule.txt`:
the same run's findings of every rule,
with each rule's count and how many files it touches.

The run's own JSONL output is not kept here:
this repository tracks no archive (owner decision of 2026-11-13),
and its `*.gz` ignores keep one out.
The two tables above are that output's substance,
the message and severity of every finding included,
and `commands.txt` reruns the command that makes the JSONL again.

A second run restricted to `doc` reported this rule's `doc/` subset exactly,
so the walk provably reached that tree;
its own output is not kept for the same reason.

`counts.txt`:
the counts of this rule,
by top folder,
by package,
by kind of file,
and by file,
with the ten largest files and the files above a tenth of their lines.

`findings-per-file.tsv`:
one row per file that holds a finding,
with its findings,
its lines and the ratio.

`by-folder-and-kind.tsv`:
the split of findings and files by folder and by Markdown against rustdoc.

`by-folder-with-open-branches.txt`:
each folder's findings and files,
and how much of each sits in a file an open branch changes.

`branch-survey.tsv`,
`branch-survey.reported-files-per-branch.txt`:
every branch on the remote,
its date,
how many files it changes against `main`,
how many of those the rule reports,
and which ones.

`fixer-effect.txt`,
`fixer-effect-per-file.tsv`:
what `--fix` did on copies of the `274` files.

`fixer-prose-words.txt`:
which copies keep the same prose word stream once `///` markers are folded away.

`render-check.txt`:
the `pandoc` render comparison of the `212` Markdown copies,
its result,
and the positive control that shows the comparison can see a change.

`findings-inside-a-fence.txt`:
how many findings sit on a line inside a fenced code block,
and in which files.

`defect-shapes-in-the-reported-files.txt`:
which copies hold the shapes the fixer's recorded defects describe.

`left-out-paths.txt`:
what the walk did not read,
by ignore source.

`quotation-check.txt`:
the check that every passage the record quotes from another file matches that file,
with whitespace normalised,
because rule MD1 breaks a quotation across lines.

The `.ts` files are the scripts that produced the tables,
run as `node <script> <arguments>`;
`commands.txt` gives each invocation.
They sit beside their output as the scripts of
`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`
do,
which is where this repository keeps 119 `.ts` scripts beside their evidence.
The Markdown linter that judges the two `.md` files here reads no TypeScript at all
(`package/linter/monochromatic-lint/src/run_paths.rs`).
Neither Oxlint nor dprint was run over these scripts,
because no task in this repository takes a path under `doc/`.

## What these figures are, and are not

A finding is one place a line break belongs,
not one line:
`labels[0].span` names the place,
and one line can hold several,
so three of the files show more findings than lines.

The count is of the files the walk read,
not of the repository:
`.gitignore` and the configuration's `ignored-trees` decide that,
and `left-out-paths.txt` lists what they removed.

The fixer's result is measured on copies in a scratch folder,
with the repository's configuration at the copies' root,
and a control run on the untouched copies reproduced the tree's `34,365`,
so the copies are the tree for this purpose.

Nothing here is a forecast:
the rounds the record describes are a plan,
and no round has run.
