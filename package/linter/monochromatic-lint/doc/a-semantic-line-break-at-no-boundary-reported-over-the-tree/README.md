# A semantic line break at no boundary, reported over the tree

Status:
unapproved and non-final.
This folder is a record of one measured run and of one measured cost.
It is not a rule,
nor a fix,
nor a test the crate runs.
The owner declares completion.

The rule it measures is the class at no semantic boundary.
It lives in `package/linter/monochromatic-lint`.
That rule reports a line break inside a paragraph
that stands at no semantic boundary
and that the shipped join's guards can repair within the host line's bound.
The decision behind it is the record named here:
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
whose sections decide it:

- "The hold on the semantic line break findings is lifted".
- "Which kinds of line break may stay unreported".
- "The line-break class:
  seven things the answers left open,
  taken with the veto open".

The proposal it answers is the planning record named here:
`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`.

## What it measured, and the one run

One run of the release build over the whole worktree,
with the repository's Markdown configuration,
in a scope capped at four CPUs and six gibibytes of memory:

- 132,228 findings of the class in 7,733 files.
- 59,363,891 bytes of the run's 60,846,687.
- 449 bytes for each finding.

The survey's row for the same answers is 124,259 findings.
The run is 7,969 more than the survey counted,
or 6.4 percent more.
`counts.txt` gives both figures and the digest of the output.
`command.txt` gives every command.

The output of the whole run is 58 MiB,
so it is not kept here.
The command in `command.txt` prints it again,
and `counts.txt` records its SHA-256.

## The cost

`cost.txt` gives six interleaved rounds of three arms each:

- the installed linter with the configuration before this round;
- the built linter with that same configuration;
- the built linter with the class at `warn`.

Each arm ran in its own capped scope,
and the time and the peak memory are `measure.py`'s.

The class makes the run 2.8 to 3.1 times slower
than the same binary with the class turned off.
Each figure is the arm divided by another arm of the same round,
so the class multiplies the peak memory by 5.40 to 9.49,
the arm with the class against the same binary without it in rounds two to six.
Holding 132,228 more findings before printing them does not account for all of that:
the second-pass read's synthetic tree of 131,461 findings peaked about 190 MiB over its baseline,
which is some 1.4 KiB for each finding,
against the 390 to 770 MiB the class adds in these rounds,
so it is between a quarter and a half of it and the rest has no measured cause.
The built linter with the class off is within the installed linter's own run-to-run spread,
so nothing else in this round is measurable.

## Limits

- The counts are this worktree's at the round's commit.
  The tree moved after the survey commit `bc5b4ca2ba` (2026-11-28T03:19:11-05:00).
  Records were added,
  and this folder is one of them,
  and the tracked corpus grew.
- Four effects move a count of this class against the survey's row,
  and only two of them have a measured size.
  The class walks paragraphs the older rule already reports a break in,
  which is at most the 11,552 breaks the survey counts apart for those paragraphs.
  The host line's bound,
  which the survey's removable counts predate,
  can only take breaks away,
  by at most `B`'s Rust doc share of 21.23 percent.
  A tree that grew since the survey commit adds whatever it holds.
  The overlap pick,
  which reports a break of a reported kind and of a permitted kind at once,
  adds the breaks an earlier reading would have silenced.
  No measurement here separates those four,
  so the 6.4 percent difference is stated and not explained.
- The memory peak of the arm with the class varies between 495,812 and 877,112 KiB
  across rounds two to six,
  while its time runs from 9.988 to 11.091 seconds over the same five rounds,
  about eleven percent,
  so the memory ratio is a range and not a figure.
- The run measured the Markdown rules only.
  The repository configuration's Rust,
  shell and closure blocks decide no Markdown file,
  and the closure check is a step over packages,
  not over files,
  so a run that selected it would measure something else.
- Nothing was measured on a guest,
  in a container,
  or over a network.
