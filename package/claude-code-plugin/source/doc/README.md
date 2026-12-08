# What this folder holds: the reading a hook's cost rests on

Unapproved and non-final:
the owner declares completion.
This index was written by the docs run of 2026-12-07T17:06:52-05:00,
on branch `docs/git-policy-cli-the-four-reports-of-2026-12-04-that-a-decision-or-a-merge-rests-on-move-into-the-records`,
whose work is moving the reports of 2026-12-04 from the coordinating session's scratch folder
into the repository's records
(`AGENTS.md`,
rule `SXD`;
`doc/decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md`).

It stands beside this package's `README.md`,
which describes the plugin the hooks belong to.
What it indexes is not a requirement:
it is another round's reading,
and it keeps the text its round wrote.

## The one file here

- `briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-report-2026-12-04.txt`:
  the report of the read-only survey round of 2026-12-03,
  which measured what the cost-dismissal hook's read of its shadow log cost
  and wrote six briefs from it.
  Its subject is this package's code:
  the writer of the shadow log,
  `src/handler/cost-dismissal/shadow-record.ts`,
  the dedup read that keeps the log's last 512 records,
  and the hook that pays that read at every event.
  It is kept as `.txt` because it fails the repository's prose rule on its own text,
  which the 2026-12-04 batch also did with the files it kept that way.

A reader should know that the report describes the state of 2026-12-03:
the read it asks to be bounded is bounded on `main` now
(`readRecordedKeys` reads the tail of the log within a named byte count),
and what the report holds is the measurement that sized the change,
not a description of the code as it stands.

## What a reader should know is not here

- `briefs.json`,
  the six briefs the round wrote,
  is not here:
  each brief became the prompt of a round,
  and what those rounds did is in their merges,
  so a briefs file is not a second record of it.
- The measurements and logs the report cites,
  and the lists it counted,
  are not here:
  they stood in the round's own scratch folder,
  and each fact the report itself states is what this folder keeps.
