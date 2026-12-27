# monochromatic-waiting-in-tests

Holds the hang limit Rust tests wait under,
the waits that give up at it,
and the one place a measured time is held to a limit.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

The tests of the music player and its packages follow D184
(`package/music-player/design/decisions.md`):
a time decides nothing in the ordinary tests.
A test that waits for another thread or a started program gives up only at `A_HANG`,
so a busy computer does not fail work that would still finish,
and a measured time prints in the ordinary suite and fails only in an optimized build.
Those rules and waits stood as copies in several crates;
this crate is their one home,
as AGENTS.md rule XPK asks.

## What it holds

- `A_HANG`:
  the hang limit,
  with the reasons that stood beside it in the copies:
  on two processors with eight tests at once,
  waits of five and of sixty seconds ended before the work they waited for did.
  A test that checks that nothing comes has a short wait of its own.
- `wait_until`:
  waits until a state holds,
  gives up at `A_HANG`,
  and says what it waited for.
- `wait_for`:
  looks until an answer appears,
  gives up at `A_HANG`,
  and says what it waited for.
- `returns_within_a_hang`:
  runs an action on a thread of its own and fails when it has not returned by `A_HANG`.
- `returns_while_held`:
  runs an action while a stand-in stays held,
  calls the release only after the action returned,
  and calls it at `A_HANG` and fails when the action has not returned by then.
- `hold_to_the_limit`:
  prints a measured time and,
  in an optimized build only,
  fails when it reached its limit.

A crate that keeps its own check of its speed tests' limits profile wraps `hold_to_the_limit`
in a thin function of its own,
as the desktop app's `src/time_limits_for_tests.rs` does.

## How a crate uses it

Add it as a dev-dependency,
never as an ordinary dependency:

```toml
// package/<name>/<crate>/Cargo.toml
[dev-dependencies]
monochromatic-waiting-in-tests = { path = "../../waiting-in-tests/core-rust", version = "=0.1.0-alpha.1" }
```

A local wait that also pumps a controller or polls events stays where it is
and takes `A_HANG` from this crate.
Nothing a user runs depends on this crate.

## Tests

Each wait and limit is tested on both sides.
The failing side calls a crate-internal form with a short limit the test hands in,
so no test waits five minutes:
the ordinary build's over-limit time passes,
the optimized build's fails,
and a wait that never sees its state fails naming what it waited for.

## Closure lint suppressions

`rust/avoidable-closure` runs over this crate.
The two waits that start a thread keep the action,
channel or release past the call in `std::thread::spawn`,
so each closure carries
`#[cfg_attr(dylint_lib = "monochromatic_lint_closure", expect(avoidable_closure, reason = "..."))]`.
The manifest declares the cfg name that the attribute uses.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
