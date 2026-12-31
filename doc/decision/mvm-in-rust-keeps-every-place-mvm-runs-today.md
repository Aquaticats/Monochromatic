# The Rust version of mvm runs at every place mvm runs today

Decided by the owner on 2026-12-31 at about 12:35 -05:00,
in the question tool.
The page was **written by Claude**.

## The question and the answer

The question was which of three unused places the Rust version should leave out:
OVHcloud,
Hetzner and Google Cloud Run.
Several could be chosen,
and leaving out all three was recommended,
because no recorded run had used one of them
and everything unused has to be rewritten,
tested and kept working.

The owner chose:

> Keep all three

So nothing that `mvm` can do today is dropped by the rewrite.
A part is not carried over later,
or tested less,
because it is little used.

## What was known when it was asked

- `mvm` had 5,593 recorded runs from 2026-12-25 to 2026-12-31 at 12:29 -05:00:
  3,040 at Beam's virtual machines,
  2,484 at Google's,
  48 at Amazon,
  7 on the Mac,
  5 with libvirt,
  5 on the Windows computer and 4 in Beam's containers.
  The records hold `run` and `run-commit` only,
  not machines made with `create`.
- OVHcloud,
  Hetzner and Google Cloud Run are together 10,144 of 130,276 code lines of the program
  and 13,648 of 144,773 of its tests and stand-ins
  (code lines without blank lines and comments).
- Nothing in the repository rents at one of the three except tests that name them.
  `auto` can pick Google Cloud Run for a container.

## Where the rest stands

- When the rewrite starts:
  [the tests of mvm start their helpers under Bun until mvm is written in Rust](mvm-tests-start-their-helpers-under-bun-until-mvm-is-written-in-rust.md)
- How it goes:
  [mvm in Rust](../planning/mvm-in-rust.md)
