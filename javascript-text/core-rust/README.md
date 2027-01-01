# monochromatic-javascript-text

The text rules of ECMAScript,
as a Rust library:
whitespace trimming,
the `Number(text)` conversion,
UTF-16 code-unit order,
JSON string quoting,
and `Math.min` and `Math.max`.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it:
the four libraries round 11 lifts are registered together by the round after the last lift,
and this crate stays off the registry until the owner registers it.

## What it holds

Its one source folder is `src/`,
and each file states one rule:

- `whitespace.rs`:
  the `WhiteSpace` and `LineTerminator` set `String.prototype.trim`,
  `trimStart` and `trimEnd` remove,
  which includes U+FEFF and excludes U+0085.
- `number.rs`:
  `Number(text)` with JavaScript's whitespace,
  decimal grammar,
  radix prefixes and `Infinity` spellings,
  and the safe-integer predicates a caller applies to its answer.
- `json_string.rs`:
  the JSON string literal `JSON.stringify` writes,
  escaping quotes,
  backslashes and control characters under U+0020 and leaving every other character literal.
- `utf16_order.rs`:
  the UTF-16 code-unit order JavaScript compares and sorts strings in.
- `math.rs`:
  `Math.min` and `Math.max`,
  including NaN and negative zero.

## Answers from Node

The tests pin answers taken from a real Node run.
Node.js v26.15.1 printed these on 2026-12-30:

- `"\u0085".trim()` is `"\u0085"`,
  and `"\uFEFF".trim()` is `""`.
- `Number("\u0085 1 \u0085")` is `NaN`,
  `Number("\uFEFF1\uFEFF")` is `1`,
  `Number("inf")` is `NaN`,
  `Number("Infinity")` is `Infinity`,
  and `Number("0b1")` is `1`.
- `JSON.stringify` escapes quotes,
  backslashes and control characters under U+0020 and leaves U+0085,
  U+FEFF,
  U+2028 and U+2029 literal.
- `["\uFFFD", "\u{1F600}", "a", "b"].sort()` answers `a, b, 😀, �`,
  so U+FFFD sorts after U+1F600.
- `Math.min(NaN, 1)` and `Math.max(NaN, 1)` are `NaN`,
  and the signed-zero answers keep negative zero as `Math.min`'s answer and positive zero as `Math.max`'s.

## Standing alone

The crate uses only the standard library.
`cargo tree --depth 1` lists no dependency.
