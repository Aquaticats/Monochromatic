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
