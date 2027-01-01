# monochromatic-time-growth-with-input-size

Fails a test when a function's processor time grows much faster than its input.

A function can answer every test correctly while its time grows with the square of its input,
and then only the person with the largest file meets it.
A limit in seconds cannot tell that apart from a busy computer,
so this compares two input sizes within one run and checks their ratio.

## How a test uses it

```rust
//! Counting lines is timed at two sizes of text.
// tests/time_grows_linearly.rs

/// The measurement that fails the test.
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

assert_time_grows_linearly(
    "a document of many short lines",
    2_000,
    |lines: usize| return "a line\n".repeat(lines),
    |text: &mut String| {
        std::hint::black_box(count_lines(text));
    },
);
```

The arguments are a name for the shape of the input,
a first size,
a function that builds an input of a size,
and the work to time.
`measure_growth` takes the last three and returns the figures without judging them.

## What one measurement does

- The first size is doubled,
  at most nine times,
  until the quickest of three runs takes 250 microseconds.
  Work that never does fails the test,
  so an input the function gives up on early cannot pass.
- The larger input is four times the smaller.
- Two runs at the larger size are thrown away,
  then nine pairs are timed,
  the smaller first in one pair and the larger first in the next.
- The pairs that grew least and most are dropped,
  and the other seven ratios are averaged.
- The clock is the measuring thread's processor time,
  so waiting for a processor on a busy computer is not counted.

## How the assertion judges

- One pass lands near four and work for every pair of items near sixteen,
  so a ratio of eight is the bound.
- A series above the bound is measured again,
  up to two series.
  The next one starts at the larger size of the last.
  From some size on every run gives its memory back to the system and gets it anew,
  and a series with one size on either side of that point can land above the bound for work of one pass
  (5.6 instead of 4.2 on an idle GitHub machine,
  above nine on a busy one).
  From the larger size on that step is behind,
  and work for every pair still lands near sixteen.
- One series within the bound ends the test green,
  so a passing test still takes the time of one series.
- The test fails only when every series is above the bound,
  and the failure prints every series' ratio.

## What it does not do

- A pass says something about the one shape that was built,
  and nothing about another.
  Build the input that reaches the part that could grow faster than the input,
  and see the test fail with that part made quadratic.
- Time spent waiting for a disk,
  on another thread or in another program is not counted.
  Count the operations where that is the cost.
- It compiles to nothing on Windows.
  A test file that uses it starts with `#![cfg(unix)]`.

## Using it from a crate that goes to crates.io

Such a crate cannot list this package among its development dependencies:
`file-enforcer` writes an exact version on every path dependency,
and crates.io takes no crate whose development dependency has a version it does not hold.
Its test reads the one source file instead,
and lists `rustix` with the `time` feature among its development dependencies:

```rust
//! The measurement read in as a module, in place of a dependency.
// tests/time_grows_linearly.rs
#![cfg(unix)]

/// The one source file of the measuring package.
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;
```

A test under `tests/` is left out of the published package by the crate's `include` list,
so the path is only ever read inside this repository.
For that reason `src/lib.rs` names nothing with `crate::`,
declares no module,
and holds no item that `assert_time_grows_linearly` does not reach.
The clock-taking seam `assert_time_grows_linearly_with_clock` is marked `pub(crate)`:
the public call reaches it with no scripted clock,
and this package's own `tests/scripted_series.rs` reads it as a module of its test crate with scripted readings.

## Measured

Ten runs of each package's tests on unchanged code on 2026-12-24,
on a computer of 30 threads at a load average of about 72.
How many times as long the larger input took,
for four times the input,
lowest and highest:

- this package,
  without optimisations:
  - one pass,
    each value put into a set:
    4.23 to 4.46
  - sorting:
    4.30 to 5.23
  - each value searched for in a list of all seen before:
    15.60 to 16.00
- `package/file-enforcer/core-rust`,
  without optimisations:
  3.49 to 4.83
- `package/xml-edit/core-rust`,
  optimised:
  3.96 to 6.26
- `package/dependent-version-bump-check/core-rust`,
  optimised:
  3.31 to 4.59
- `package/jsonc-edit/core-rust`,
  optimised:
  4.17 to 6.24

The limit of eight stands above every one-pass figure and below the lowest pairwise one.
Optimised parsers sit highest,
because their data outgrows the processor's nearer memory.
With 1 millisecond in place of 250 microseconds the XML tests reached 7.94.

## Test

```sh
# from package/time-growth-with-input-size/core-rust
cargo nextest run
```
