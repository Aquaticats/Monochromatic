# What the round of 2026-12-01 measured, and how to repeat it

These files are the selection's measurement of 2026-12-01 on a rented `c3-16-flex` machine,
with the one-pass selection of branch
`perf/git-policy-cli-issue-6831-a-landing-selects-its-index-entries-in-one-pass-over-entries-and-names`
beside the rule it mends,
both in one round.
Every file here is unapproved and non-final.

- `select-measure.py` is the measurement.
The page's own script is TypeScript and a rented machine has no Node,
so the shapes,
the opt-outs,
the two repositories an arm,
one service an arm and the alternating passes are written again in the image's own Python,
as the walk's round of 2026-12-01 wrote its own.
It runs four shapes:
the three issue 6744 used (`a` is one `git commit -a` of 4,096 rewritten paths,
`b` is a commit of 4,097 paths a native `git add --all` staged first,
`c` is the record's shape of 4,200 paths,
4,196 of them new),
and `d`,
whose change list is ten times the plain fixture's (`GONE_MANY` is `PLAIN_MANY * 10`),
because every pass deletes `gone/` and the index it lands into keeps the plain fixture's entries.
That shape's landing is refused before the scan,
by the walk and not by this round's file,
and `measured-2026-12-01-the-ten-times-shape-refused.out` holds the decline.
It prints each landing's `scan_ms`,
`entries`,
`names` and `questions`,
which both builds carry for this measurement only,
beside the two commits' own times.
- `write-the-two-measurement-patches.py` writes the two patches below.
The old rule's file is read from the branch's first commit with `git show`,
so nothing here is typed twice.
- `measurement-one-pass.patch` and `measurement-every-entry.patch` turn one checkout of the branch into a measurement
build that prints one `SCRATCH-MEASURE` line a landing on the service's standard error,
with the entries the scan read,
the names it asked about them,
the questions it asked and its own milliseconds.
The first keeps the one-pass selection;
the second puts back the rule of every entry against every name,
which is the control arm.
Both carry the same measurement code,
so the two builds differ in the selection alone,
and the run prints `diff -u` of the two instrumented selection files to show exactly that.
The measurement build is never committed.
- `run-the-measurement-on-the-rented-machine.sh` is what the machine ran,
from the pushed tree's own copy of this folder:
it applies each patch to its own copy of the pushed snapshot,
builds both with `cargo build --locked --offline --release --bin monochromatic-git-policy-cli`,
prints `diff -u` of the two instrumented selection files,
runs the measurement once with one build on both arms (the spread of a build against itself,
three passes a shape),
and then once with the two builds,
three passes a shape,
alternating which goes first.
Its whole output is kept as `measured-2026-12-01-select-run.out`.
- `read-the-measurement-log.py` reads one measurement log and prints each shape's scan range,
  its questions and the paired ratio of the one-pass arm to the every-entry arm,
  because a number typed out of a 3,000-line log by hand is how an error reaches a page.
  It reads the questions as the running total one service process prints:
  a landing's own figure is the difference from the landing before it.
- `measure-the-long-shape-on-the-rented-machine.sh`,
  `start-the-long-shape-detached.sh`,
  `read-why-a-ten-times-change-list-declines.sh` and
  `diagnose-the-decline-in-a-measurement-build.py` run the long shape alone against the two builds that are already there,
  and make the build that names the step which refused it.
- `measured-2026-12-01-the-ten-times-shape-refused.out` is that shape's own lines and the four declines it printed.
- `measured-2026-12-01-select-spread.out` is the first run's output:
one build against itself,
so every ratio in it is the machine's own spread.
- `measured-2026-12-01-select-two-builds.out` is the second run's output:
every pass's two times,
and every landing's `scan_ms`,
`questions`,
`entries` and `names`.
- `measured-2026-12-01-select-red-and-green.out` is the counting control's own two runs:
red against the rule of every entry against every name,
green against the one-pass selection,
in one call on the machine.

No host name,
machine identifier,
address or identifier of the machine stands in any of them:
the traces were searched for the 8-4-4-4-12 hexadecimal shape and for an address before they were committed.

## What the two builds were

Both were `0.6.1-alpha.59` of this crate at the branch's commit,
built by the same cargo line on the same machine,
the second with the selection's body from the branch's first commit in place of the branch's.
The fixture,
the commits either arm makes and the opt-outs are the walk round's own,
taken from `landing-cost-beside-native-git.ts`.

## What a reader cannot get from these files

The scan's own attribution between the byte comparisons and the pointer bookkeeping:
`questions` counts one name asked about one entry's path,
and `scan_ms` says what the whole scan cost on this machine,
but nothing here separates the two.
A shape whose names share longer prefixes would,
and none was measured.
