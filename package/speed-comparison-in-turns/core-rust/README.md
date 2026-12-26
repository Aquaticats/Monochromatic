# Comparing how long programs take, by turns

Lets programs take turns,
and judges how many times a subject took what a control took,
or says that the run says nothing.
For tests that hold a program's speed to a bound.
The library is `monochromatic_speed_comparison_in_turns`.

A time alone says nothing on a computer that other work shares.
So the subject takes turns with a control in the same run,
in an order that changes every round,
and the control also runs against itself:
when two runs of one program differ by more than the caller allows
and the bound lies between what the one and the other say of the subject,
the verdict is `SaysNothing`,
never a pass or a failure.
A subject within its bound against the quickest run of the control is within it whatever the control did.

```rust
//! Holds a program to 1.25 times another (`tests/example.rs`).
/// Starts the programs.
use std::process::Command;
/// The clock and the spans it gives.
use std::time::{Duration, Instant};

/// The comparison and what it asks of the caller.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds, Side, TimeASide, compare_two_programs,
};
/// What the new build is held to, and the verdicts.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{Bounds, Figure, Verdict};

/// The new build and the last release.
struct Programs;

/// Each turn starts the program of its side and times it on the clock.
impl TimeASide for Programs {
    /// Runs one of the two programs to its end.
    fn time(&mut self, side: Side) -> Duration {
        let program = if side == Side::Subject { "new-build" } else { "last-release" };
        let started = Instant::now();
        assert!(Command::new(program).status().expect("start it").success());
        return started.elapsed();
    }
}

/// Fails unless the new build takes at most a quarter longer than the last release.
fn main() {
    let judged = compare_two_programs(
        &mut Programs,
        Rounds { warm_up: 1, at_least: 5, at_most: 15 },
        Bounds { figure: Figure::NearFastest, most_times: 1.25, most_control_spread: 1.1 },
    );
    assert_eq!(judged.verdict, Verdict::Within, "{}", judged.line("new-build"));
}
```

## What a caller chooses

- **The figure** that stands for an arm:
  the turn a tenth of the way in from the fastest,
  near what the program itself takes,
  which one turn read as far too short does not move once there are ten,
  or the middle turn,
  which one held-up turn does not move.
- **The bound** (`most_times`) and **the control's spread** (`most_control_spread`),
  each from what the caller measured.
- **What a run that says nothing does**:
  a Rust test can only pass or fail.
  `Judgement::expect_within` stops the test,
  in words that say nothing was learned about the program;
  a caller that wants something else reads `verdict` itself.
- **Rounds**:
  a comparison that is not within its bound takes more rounds,
  up to `at_most`.

One turn can time several things:
implement `TakeATurn` with any number of arms,
keep the times with `Turns` and judge each measure with `judge`.

## Limits

- Times are the caller's:
  the clock,
  or the processor time it reads for itself.
- A spread within the allowed one does not prove a quiet computer:
  it only shows that two runs of the control agreed.
