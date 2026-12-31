# The tests of mvm start their helpers under Bun until mvm is written in Rust

Decided by the owner on 2026-12-31 at about 04:03 -05:00,
in the question tool.
The page was **written by Claude**.

## The answer

> Bun,
> but rewrite mvm in Rust whenever it gets more stable.
> We cannot depend on Bun in the long term.
> The reason is simple:
> Bun hasn't proven its stability yet unlike 20 (?)
> years of Node/Rust.

- The small programs that play `ssh`,
  Google and the like in the tests of `mvm` start under Bun,
  and under Node where Bun is missing.
  `mvm` itself keeps running under Node.
- This is for the time until `mvm` is written in Rust.
  The rewrite comes when `mvm` has become more stable;
  no date was given.
- Nothing else takes this as a reason to depend on Bun.

## When mvm is stable enough for the rewrite

Asked what "more stable" should mean,
the owner answered on 2026-12-31 at about 11:30 -05:00:

> That is,
> nothing can be said to be wrong with it at a glance.

And right after:

> Yes I know that's a very loose definition,
> and that's intentional.

Later the same day,
at about 12:10 -05:00,
the owner made it looser still:

> I'm loosening the condition even more:
> "Wrong" -> "Has to be wrong".
> "Uncertain if good" -> not a concern.

And a few minutes after that:

> I'm now also excluding perf issues from "wrong".

And about how long the two hold:

> These conditions (last 2 things I just said) only apply before we start the Rust rewrite.

So until the rewrite starts,
a thing that has seen little use is no reason to call mvm unstable,
and neither is a slow one;
only something that is certainly wrong is.
From the start of the rewrite on,
both count again.

So no count of runs,
no number of days and no list of conditions is derived from it.

## What differs between Bun and Node here

The first whole run under Bun had one red test of 289 files:
`a-gcloud-listing-starts-the-processes-it-needs.unit.test.ts` counts programs through `NODE_OPTIONS=--import=…`,
which Bun does not load.
Its stand-in stays under Node.
Told that this is a feature only Node has,
the owner answered on 2026-12-31 at about 04:12:

> yes,
> I was talking about things like this.

A test that only sees less under Bun could also stay green and prove nothing.
So the suite is to run with its helpers under Node every night as well,
which also keeps the way back to Node open.

## What it rests on

One start of the `ssh` helper on the owner's computer,
thirty runs each in turns:
Node 71 to 79 ms,
Node with the helper bundled into one file 34 ms,
Bun 13 to 14 ms.

The thirty test files that are slowest at GitHub,
one run each,
four at once:
with Node 1,680 seconds of computing time,
over after 274 seconds;
with Bun 741 seconds of computing time,
over after 149.

Not chosen were bundled helpers under Node (about half the gain,
and a forgotten build tests an old helper) and staying as it was.

Calculated from the number of programs those files start,
all of `mvm` in Rust would save about 840 of 1,442 seconds,
and Bun for the helpers alone about 620.
The Rust number is not measured,
because no such program exists.

## What JavaScript itself costs

The owner asked on 2026-12-31 at about 06:20:

> I feel like at some point you're just working around js limitations.
> Is that right?

The answer was:
partly.
Of the faults and slow places worked on that morning,
these come from the language and its runtimes:

- A helper program pays for loading its modules at every start.
  The tests of `run-commit` start the program that plays Google's command line about 1,700 times,
  at 8 to 12 ms each.
  Loading modules only where they are used,
  and leaving out calls no test needs,
  took that file from 58 to 63 seconds to 27 to 30,
  in four rounds that took turns.
- A module can read the home folder while it is being loaded.
  So the module that gives a test its empty home has to be imported first,
  and 89 test files had to be put in order for it.

These would meet `mvm` in any language:

- the SSH server of Windows that sometimes never says that the input ended,
- the length limit of a socket path on Linux,
- eleven calls to a Windows host where two are enough,
- addresses that are valid only together with a network card.

Until the rewrite,
faults of the first kind are mended,
and no more work goes into shortening the start of JavaScript programs,
because the rewrite throws that work away.
**This last sentence is Claude's choice**,
told to the owner in the same answer.
