# How Sonnet 5.6 does as a writer

The owner made Sonnet the writer on 2026-12-23,
partly to test it
([the decision](../decision/sonnet-writes-and-deepseek-reviews.md)).
This page collects what each finished run showed,
from every session that starts one.

## What to write down for a run

Add a section when the run has ended,
named after its task,
with the date.
Say:

- the package and what was asked;
- the minutes it took,
  and whether it ended by itself or was stopped at its hour;
- whether everything that was asked is there,
  checked in the diff and not in its report;
- what its report said that the diff or a check did not bear out;
- what the session found when it read the diff,
  and what a review at a gate found later;
- how often the work went back before it landed.

A run that went badly belongs here as much as one that went well.

## Runs

### The daily update renews the CachyOS container, 2026-12-23

- **Asked:**
  `mvm --backend podman update` treats the baked CachyOS image like the Ubuntu one
  (`package/mvm/cli`),
  only when one stands,
  and a failure of one system does not stop the other.
- **Time:**
  7 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  in one new file of its own and six tests that run the real command.
  It wrote the tests first and committed them red.
- **Report against diff:**
  every claim that was checked held.
  It took each of six guards out and kept a log of the test that failed.
  It named what the stand-in made up,
  and that the tests need an x86-64 host.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The release wait starts a build without a machine again, 2026-12-23

- **Asked:**
  issue 7263,
  in `package/crate-release/cli`:
  start the failed part of a run again when GitHub had no machine for a job,
  and leave every other failure alone.
- **Time:**
  14 minutes,
  ended by itself.
- **Done:**
  everything that was asked.
  It works from GitHub's recorded answer about the real run
  and not from an invented one,
  and goes by the number of the attempt,
  so an old answer is never taken for the new one.
- **Report against diff:**
  every claim that was checked held.
  It listed sixteen guards with the test that fails without each,
  and said which case it had never seen
  (a person who cancels a job that still waits for a machine)
  and what it only knew from memory.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.
