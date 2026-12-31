# Closure lint suppressions in the forbidden-strings scanner

The Dylint lint `avoidable_closure` (`package/linter/monochromatic-lint-closure`) runs over this crate as the rule
`rust/avoidable-closure`.
The owner's decision `doc/decision/rust-closure-lint-dylint.md` reports a closure unless it captures state and is a
direct argument whose callee parameter requires `'static`.
The only suppression is rustc's own attribute on the statement (or module) that holds the closure:
`#[cfg_attr(dylint_lib = "monochromatic_lint_closure", expect(avoidable_closure, reason = "..."))]`.
`expect` makes rustc report `unfulfilled_lint_expectations` as soon as it suppresses nothing,
so a suppression cannot outlive its closure.
Configuration cannot do it instead:
the rule's settings give a severity and a library path per file pattern and no allow-list of callees
(`package/linter/monochromatic-lint/src/rust_rule_settings.rs`),
and lowering the severity would also let a replaceable closure in (`AGENTS.md` LN7).

This crate carries one suppression,
the clap derive below.
The rule leaves the two `catch_unwind` closures of `frx_scan.rs` and `path_scan.rs` alone,
because `catch_unwind` accepts only a callable;
they carry no attribute.
Every other closure that the rule found was replaced by a named function,
a loop,
a `match`,
a value passed as data to a named function (`map_with`),
or the visitor API of the `ignore` crate.

## Clap's derive in `cli.rs`

`#[derive(Parser)]` and `#[derive(Subcommand)]` generate the missing-argument closures of clap's `FromArgMatches`
implementation,
with the field type as their span.
The lint reports them at the fields (`rules_path: String` and its siblings),
although no author-written closure exists there to refactor.
The module-level attribute names the derive as the cause.
`package/file-enforcer/cli/src/args.rs` records the same cause for the same derive.
Replacing the derive with clap's builder API would trade the declaration for hand-written parsing code to satisfy a
finding about code the author did not write,
so the suppression stays until the lint skips the closures a derive generates.
