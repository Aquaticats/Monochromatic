# monochromatic-nearest-vectors

Finds each vector's nearest other vectors by cosine similarity,
with one signed byte kept for each number in one shared block of memory.
The library is `monochromatic_nearest_vectors`.

Its first user is `package/duplicate-prose/cli`,
and it is its own crate because the search is useful without that command.
The accepted plan is
[`doc/planning/finding-prose-that-says-the-same-thing-twice.md`](../../../doc/planning/finding-prose-that-says-the-same-thing-twice.md),
and its "Memory and time of the neighbour search" section describes the measurements this crate follows.

## What holds

The tests in `src/*_tests.rs` check each statement below.

- A `Vectors` collection holds vectors of one width in one `Vec<i8>` block.
  Its `new(width)` and `with_capacity(width, vector_count)` refuse a width of zero.
- `add_f32` takes one vector of `f32` numbers,
  divides each number by that vector's largest absolute number,
  multiplies by 127,
  rounds with `f32::round` (half away from zero),
  stores one signed byte per number and returns the vector's index.
- `add_bytes` takes signed bytes made that way before and stores them unchanged,
  so a caller that keeps a vector's bytes can reload them without quantizing again.
- `bytes_of(index)` borrows the stored bytes of one vector,
  or returns `None` when no vector has that index.
- `nearest_chosen(&queries, k, rule, threads)` returns one answer list per chosen query;
  `nearest_all(k, rule, threads)` returns one for every stored vector in index order.
- Each answer names the `k` nearest other vectors,
  highest cosine similarity first.
  Equal similarities are ordered by index,
  so the answer is the same on every run and with any number of threads.
  A vector is never its own neighbour.
- The caller's `rule(query, candidate)` decides whether a pair may be compared;
  a false answer leaves the candidate out.
  The first user leaves out passages of the same file.
- The caller chooses the number of worker threads.
  Search refuses zero threads.
- Memory is the byte block,
  one `f32` inverse length per vector,
  and the answers with one small heap per worker.
  No vector is copied for each thread,
  nothing is read from disk,
  and no temporary vector collection is allocated during the search.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use monochromatic_nearest_vectors::{Neighbour, Vectors};

let mut vectors = Vectors::with_capacity(3, 3).expect("width three is nonzero");
vectors.add_f32(&[1.0, 0.0, 0.0]).expect("a finite nonzero vector");
vectors.add_f32(&[0.8, 0.2, 0.0]).expect("a finite nonzero vector");
vectors.add_f32(&[-1.0, 0.0, 0.0]).expect("a finite nonzero vector");

let stored = vectors.bytes_of(0).expect("index zero exists");
let mut reloaded = Vectors::new(3).expect("width three is nonzero");
reloaded.add_bytes(stored).expect("the stored bytes are nonzero and have width three");

let answers: Vec<Vec<Neighbour>> = reloaded
    .nearest_chosen(&[0], 5, |_query, _candidate| true, 1)
    .expect("query zero exists");
assert_eq!(answers.len(), 1);
```

## Refusals

Each refusal is one case of `Error`,
with a sentence that names the width,
position or index that was wrong.

- `ZeroWidth`:
  `new(0)` or `with_capacity(0, count)`.
- `WrongWidth`:
  `add_f32` or `add_bytes` with another number of values than the collection's width.
- `NotFinite`:
  `add_f32` with NaN or an infinite number,
  naming its position.
- `AllZero`:
  a vector whose numbers or bytes are all zero,
  so it has no direction.
- `UnknownQuery`:
  `nearest_chosen` naming an index the collection does not hold.
- `ZeroThreads`:
  either search with zero threads.
- `TooLarge`:
  a width times a vector count that does not fit in one address space.

## Memory and speed tests

`src/memory_bound_tests.rs` builds 104969 vectors of 1024 bytes in a fresh child process with `with_capacity`,
searches two chosen queries with four threads,
and asserts that the growth of the process's peak resident memory (`VmHWM`) is at most the vector block,
the inverse lengths,
the answers,
and two mebibytes for the row buffer,
worker stacks,
heaps and allocator rounding.
It prints the measured baseline,
peak and every term of the bound.

`src/speed_tests.rs` compares the byte search against a plain `f32` search of the same vectors in turns in one run,
through `monochromatic-speed-comparison-in-turns`,
and never against a fixed time.
The test prints the ratio and fails above its measured bound.

The full-size test measured on 2026-12-26 `full-size-peak-before-kib=3440`,
`full-size-peak-after-kib=109036` (about 106.5 MiB),
and `full-size-growth-kib=105596` (about 103.1 MiB) against the derived growth bound of
`bound-bytes=110005492` (about 104.9 MiB),
with the absolute bound printed beside it.
The speed test measured `ratio 0.047` on 2026-12-26
(0.11 ms for the byte search against 2.26 ms for the plain `f32` search),
against its bound of 0.5.

## Closure lint suppressions

`rust/avoidable-closure` (`package/linter/monochromatic-lint-closure`)
reports a closure unless it captures state and is passed straight to a callee whose parameter requires `'static`;
[the lint's criterion](../../linter/monochromatic-lint-closure/README.md#criterion)
names the callee forms it recognises and the wrappers it looks through.
The search calls `std::thread::scope` and `Scope::spawn`,
whose callbacks are bounded by the scope
(`F: for<'scope> FnOnce(&'scope Scope<'scope, 'env>) -> T` and `F: FnOnce() -> T + Send + 'scope` in the standard library source),
so each closure carries the worker state and no named function can receive it.
Each such closure carries
`#[cfg_attr(dylint_lib = "monochromatic_lint_closure", expect(avoidable_closure, reason = "..."))]`.
Configuration cannot replace those attributes:
`monochromatic-lint.config.jsonc` and the rule's reader in
`package/linter/monochromatic-lint/src/rust_rule_settings.rs` carry only `severity` and `library`,
with no allow-list of callees,
and lowering the severity would also let a replaceable closure in
(`AGENTS.md` LN7).

## Limits

- The product function is exact over signed bytes.
  The AVX2 version runs on x86-64 processors that report AVX2,
  and the plain version runs on every other processor.
- Similarities are `f32` cosine similarities of the quantized bytes,
  not of the original `f32` numbers.
  On clustered test vectors the answer found `true-neighbour-share=1.000` of the plain `f32` five nearest.
- Searching all vectors returns one `Vec` per query,
  so answer memory grows with the number of queries chosen.
  A caller that needs a fixed bound can search chosen queries in batches.

Status:
unapproved and non-final;
the crate,
its tests and its README were written in one run,
its tests check the behaviour above,
and the first user `package/duplicate-prose/cli` is not wired to it yet and no release was made.
