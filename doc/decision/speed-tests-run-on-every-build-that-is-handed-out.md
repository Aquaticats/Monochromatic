# Speed tests run on every build that is handed out

A test that measures how fast one of our Rust programs is runs when an optimized program is built for somebody:
at each release,
and when a build from `main` is made for the owner's computer
([our own programs are installed from `main`](our-own-programs-are-installed-from-main-on-the-owners-computer.md)).
It does not run in the ordinary test run.

A test of growth stays in the ordinary run:
it asks whether ten times the input takes about ten times as long and not a hundred times,
and that shows without an optimized build too.

## Who decided

On 2026-12-31 the ordinary Rust tests were being moved off `--release`,
because compiling them that way costs far more and no reason for it is recorded.
The plan was to leave `--release` on the tests that measure speed.
The owner asked:

> are we going at this the wrong way?
> Shouldn't these be checked only on releases?

Claude agreed and named one gap:
programs of ours also reach the owner's computer from `main` without a release,
so "only on releases" would install those unmeasured.
The owner chose "Every build handed out" from four options in the question tool that day at 16:49 -05:00.

## Why

- The optimized program exists at that moment anyway,
  so measuring it costs no further build.
- It is the very program that somebody gets.
- In the ordinary run an optimized build was made for these tests alone.
- Alphas are measured too,
  as `async-prompt` already was:
  a release that is slower than the one before it is not made.

What it costs:
a slowdown shows at the next such build and not at the change that made it,
so every change since the last one is a possible cause.

## Options that were not chosen

- The same,
  and one run every night:
  finds a slowdown within a day,
  for one optimized build of each such program a night,
  also when nothing about its speed changed.
- Releases only:
  the simplest rule,
  with the gap named under "Who decided".
- As before,
  in the ordinary run:
  names the change at once,
  and keeps the builds that serve these tests alone.

## How a speed test is recognised

By the name of its task in the package's `BUILD` file:
one of its words is `speed`,
`bench`,
`limits` or `timing`,
or the package is a `.bench` sidecar.
The check `package-test-kinds` holds that list of words.

A release starts those of them that judge what they measure:
a test task with such a word in its name,
and in a `.bench` package beside the crate each test task that is compiled with optimizations.
A task named `measure.…` or `bench.…` prints numbers for a person,
so no release starts it.
A speed test that no job can run,
such as one that needs the screen of the owner's computer,
stands with its reason in the list of tasks no job runs,
and no release starts it either.

A time limit that only keeps a test from hanging is no measurement of speed.
Where such a limit no longer fits a build that is not optimized,
it is raised.
The owner said on the same day:

> On the time limits in tests - you can ask for a higher time limit to offset the cost of not being optimized build.

## What is still to be done

Written on 2026-12-31;
delete this section when both are on `main`.

1.  The release runs,
    and the shorter build from `main`,
    start each program's speed tests on the optimized build they make.
2.  After that the speed tests leave the ordinary run.
    Until then they stay there with `--release`,
    so that speed is never left unchecked in between.
