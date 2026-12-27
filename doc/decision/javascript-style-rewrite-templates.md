# JavaScript-style rewrite templates

## Capture references and length, 2026-12-27T03:41:51-05:00

The owner approved the change to `rewrite.with` in [before-enter][before] and [async-prompt][prompt].
The direction was "Follow js semantics where possible but avoid overcomplicating anything."
Codex implemented and checked [one Rust parser][library] for both programs in `2b4f08b21bc`.

For `(?<animal>cat) eats (fish)` in `My cat eats fish today`,
`${match[0]}` is `cat eats fish`,
`${match[1]}` and `${animal}` are `cat`,
and `${match[2]}` is `fish`.
The index follows [JavaScript regex results][exec].
It selects a capture directly.
There is no array value in the template.
A group skipped by the match contributes empty text and length `0`.
An undeclared group is a configuration error.

The owner asked that "the .length should look and work like `${meow.length}`".
Both `${meow.length}` and `${match[1].length}` count [UTF-16 code units][length].
This replaces the Unicode scalar count in the [previous decision][old].
For `a🐈b` the default account mask changes from `a*(x1)b` to `a*(x2)b`.
The owner said "No need to be completely behavior preserving."

Use `${name}` for `$name`,
`${match[1]}` for `$1` or `${1}`,
and `${name.length}` for `${len:name}`.
The old forms are rejected when the configuration is read.
`$$` remains a literal dollar sign.
Capture substitution leaves the separate configuration-time `string` and `concat` operations intact.

## Project limits

The owner said "And make ids that can't be js ids not eligible as capture names,
our own limit."
We require names accepted by [Rust regex][rust] and permitted as [JavaScript identifiers][names]
for variable declarations in modules.
This excludes [reserved words][reserved] and strict-mode binding restrictions such as `eval` and `arguments`.
For example,
Rust accepts `meow.length` and `match[1]` as literal group names.
Both installed programs expanded those names to the second capture when it carried that name in the old grammar.
Rejecting those declarations prevents silently giving their references another meaning.

**Arrays,
spread syntax and `Intl.Segmenter` were rejected because we have no use for them.**
The owner requested that rationale explicitly.
The earlier idea of spreading a string to preserve the old count was dropped.
The parser accepts the listed lookups and runs no JavaScript.
The [JavaScript named capture proposal][proposal] uses `$<name>` in replacement strings
to distinguish captures from variables in the calling JavaScript.
There is no calling JavaScript in these rule files.

## Release verification, 2026-12-27T04:12:17-05:00

Codex released [before-enter 0.1.0-alpha.14][before-release] and [async-prompt 0.1.0-alpha.13][prompt-release]
from `98caa44957b` and installed both through the account's `chromapm` plan.
Only their lock entries changed.
With both hooks loaded in a fresh Bash session in a disposable home,
`echo cat eats fish` became `echo cat likes fish length 4`
using `${animal}`,
`${match[2]}` and `${match[2].length}`.
The prompt showed `a*(x2)b` for the test account `a🐈b`.
`before-enter info` read all 17 local rules in 12 files without a diagnostic.

The Pants `test` targets passed 7 shared library tests and 472 prompt tests.
The prompt speed workflow separately passed all 5 timing tests.
The test of the unavailable PowerShell hook for `before-enter` stayed skipped.
Four interactive tests failed in the first `before-enter` suite.
The full suite passed all 183 on a rerun with the same source.
The [investigation][timing] reproduced those failures by delaying correct replies to the shells.
The original run did not record where the delay occurred or whether each command eventually ran.

[before-release]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-before-enter-v0.1.0-alpha.14
[timing]: ../../package/before-enter/cli/doc/when-the-shell-tests-time-out-after-a-question.md
[prompt-release]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-async-prompt-v0.1.0-alpha.13
[before]: ../../package/before-enter/cli/README.md#rewrite-templates
[prompt]: ../../package/async-prompt/cli/README.md#the-account-mask-and-how-to-change-it
[library]: ../../package/rewrite-template/core-rust/README.md
[exec]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp/exec#return_value
[length]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/length#description
[old]: owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md#how-the-configuration-writes-the-count-in-the-masked-account
[rust]: https://docs.rs/regex/1.13.2/regex/#grouping-and-flags
[names]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar#identifiers
[reserved]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar#reserved_words
[proposal]: https://github.com/tc39/proposal-regexp-named-groups#replacement-targets
