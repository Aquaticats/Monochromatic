# Sonnet 5.6 against DeepSeek V4.1 Flash as writers

Measured by Claude on 2026-12-25,
from work both writers had finished in this repository.
Sonnet wrote from 2026-12-23T16:39-05:00 to 2026-12-25,
DeepSeek through Pi's virtual writer before that.

## Result

DeepSeek is slightly better,
and clearly so only on small changes.
It is also faster.

## The blind comparison

Muse Ember 1.1 judged 60 pairs,
one finished change of each writer from the same package and of about the same size.
It saw the brief,
every commit the writer made and the writer's reports,
with the names of the models taken out,
and judged each change twice.
54 pairs count.
The others had a run that was still going,
a verdict that never came back whole,
or a change whose pictures the extraction had left out.

Points of 100,
Sonnet first,
then DeepSeek,
then the difference with its 95 percent range:

- **Overall:**
  72.1 and 74.9,
  -2.8 (-5.1 to -0.4).
- **Does what was asked:**
  76.6 and 80.9,
  -4.3 (-6.7 to -1.7).
- **Correctness:**
  71.9 and 75.1,
  -3.2 (-6.1 to -0.5).
- **Tests,
  simplicity,
  readability and honesty of the report:**
  no difference beyond the range.
- **Should go back to the writer:**
  13.0 and 13.9 percent.

By size:

- **Up to 300 lines outside tests,**
  18 pairs:
  72.3 and 78.5,
  -6.2 (-9.0 to -3.2).
- **Larger,**
  36 pairs:
  72.1 and 73.1,
  -1.0 (-4.3 to 2.4).

## Later fixes in Git

Lines of every 1,000 added that a `fix` commit from elsewhere changed within twelve hours:

- Sonnet:
  9.5 (6.8 to 15.1).
- DeepSeek since 2026-12-09:
  8.8 (4.6 to 15.1).
- DeepSeek in its last three days:
  16.4 (10.7 to 23.1).

This names no winner.

## Time

A run given one prompt took 47 minutes on Sonnet and 30 on DeepSeek at the median.
The tasks were not matched for this.

## What limits it

- One model judged.
  Its two verdicts on the same change were 4.3 points apart on average,
  so a single pair says little.
- The pairs share a package and a size and not a brief.
- Four serious defects it named were read in the code,
  two of each writer,
  and stand there as described.
  None was run.

## Two results that were thrown away

- A first blind round of 24 pairs put DeepSeek 8.5 points ahead.
  It was built from the commit lines in the transcripts.
  Sonnet commits in the background,
  so 16 of its 24 changes lacked commits and were judged unfinished.
  The second round takes the commits from the log Git keeps for each branch.
- The first count of later fixes gave Sonnet 13.7 and DeepSeek 14.6,
  with the same fault.
