# Every test gets an empty home by default

Decided by the owner on 2026-12-31 at about 04:03 -05:00,
in the question tool,
for [issue 7374](https://github.com/Aquaticats/Monochromatic/issues/7374).
The page was **written by Claude**.

## The answer

> Empty home by default (Recommended)

The option said:

> Each test file gets an empty home and its own temporary folder before anything else loads.
> A test that needs something real must name it.
> I start with mvm,
> then chromapm and the wrappers.
> For:
> a forgetful test can do no harm there.
> Against:
> some tests need adjusting.

## Limits the owner was told

- An empty home does not catch everything:
  a test can still start a real machine or talk to a system service.
- On 2026-12-30,
  of about 16,500 Rust tests of the Git program only 4 failed because their home was empty
  ([the reading](../audit/which-rust-tests-of-the-git-program-write-into-the-home-of-their-runner-2026-12-30.md)).

Not chosen were a run that turns red after a test wrote into the real home,
and leaving it to each test.
