# Closure lint suppressions in the MP3 decoder

The Dylint lint `avoidable_closure`,
from `package/linter/monochromatic-lint-closure`,
runs over this crate as the rule `rust/avoidable-closure`.
The rule reports a closure unless it captures state and is a direct argument whose callee parameter requires `'static`,
as recorded in `doc/decision/rust-closure-lint-dylint.md`.

`src/decode/synthesis/dct32.rs` carries three expectations,
on the generated stage functions `dct4`,
`dct8`,
`dct16` and `dct32`,
and on `four` and `layer1`,
through rustc's own attribute on the enclosing items:
`#[cfg_attr(dylint_lib = "monochromatic_lint_closure", expect(avoidable_closure, reason = "..."))]`.
`expect` makes rustc report `unfulfilled_lint_expectations`
as soon as an expectation suppresses nothing,
so a suppression cannot outlive its closure.

Configuration cannot replace the attribute:
the rule's settings give a severity and a library path per file pattern,
with no allow-list of callees
(`package/linter/monochromatic-lint/src/rust_rule_settings.rs`),
and lowering the severity would also let a replaceable closure in
(`AGENTS.md` rule `LN7`).

## Fixed-size array builders in `dct32.rs`

The closures are the pair folds `x[i] + x[N - 1 - i]` and
`(x[i] - x[N - 1 - i]) * SCALE[i]` passed to `std::array::from_fn` in the `stage!` macro,
and the band gathers passed to `std::array::from_fn` in `four` and `layer1`.
They capture the input arrays the array builder reads,
which `std::array::from_fn` only borrows for the call.
Each builder runs over a compile-time fixed length and is meant to unroll entirely into
register operations inside an `#[inline(always)]` transform stage.
Replacing the builder with a loop or a named function was not measured as fast on AArch64,
where these transforms are the Layer III fast path the owner's speed decision requires to
match or beat the previous player
(`package/music-player/design/decisions.md` D203).
