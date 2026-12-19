# Closure lint suppressions in the rust-cli-fy command

The Dylint lint `avoidable_closure`,
from `package/linter/monochromatic-lint-closure`,
runs over this crate as the rule `rust/avoidable-closure`.
The owner's decision `doc/decision/rust-closure-lint-dylint.md` reports a closure unless it captures state and is a
direct argument whose callee parameter requires `'static`.

This crate carries one suppression,
in `src/cli.rs`,
through rustc's own attribute on the module:
`#[cfg_attr(dylint_lib = "monochromatic_lint_closure", expect(avoidable_closure, reason = "..."))]`.
`expect` makes rustc report `unfulfilled_lint_expectations`
as soon as it suppresses nothing,
so the suppression cannot outlive its closure.

Configuration cannot replace it:
the rule's settings give a severity and a library path per file pattern,
with no allow-list of callees
(`package/linter/monochromatic-lint/src/rust_rule_settings.rs`),
and lowering the severity would also let a replaceable closure in
(`AGENTS.md` rule `LN7`).

## Clap's derive in `cli.rs`

`#[derive(Parser)]` generates the missing-argument closures of clap's `FromArgMatches` implementation,
with the field type as their span.
The lint reports them at `crate_argument: PathBuf`,
`list: bool`,
`function: Option<String>`,
`words: Vec<String>`,
`expression: Option<String>` and `release: bool`,
although no author-written closure exists there to refactor.
The module-level attribute names the derive as the cause.
`package/fs-id/cli/doc/closure-lint-suppressions.md` and
`package/forbidden-strings/cli/doc/closure-lint-suppressions.md` record the same cause for the same derive.

Replacing the derive with clap's builder API would trade the owner's chosen declaration for hand-written parsing code,
to satisfy a finding about code the author did not write,
so the suppression stays until the lint skips the closures a derive generates.
