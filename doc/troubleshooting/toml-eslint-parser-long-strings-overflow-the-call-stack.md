# `toml-eslint-parser` 1.0.3 fails on a string of about 150,000 characters with a full call stack

Found and written by Claude on 2026-12-24,
while adding speed tests for `package/toml-edit/core`.
Nothing is filed upstream.

## Symptom

`parseTOML` throws `RangeError: Maximum call stack size exceeded`
on a valid document holding one long string.
`parseTomlEdit` of `@monochromatic-dev/toml-edit-core` reports it as
`Failed to parse TOML: Maximum call stack size exceeded`.

All four string forms fail:
basic (`"..."`),
multi-line basic (`"""..."""`),
literal (`'...'`)
and multi-line literal (`'''...'''`).
A comment or a bare key of 1,000,000 characters parses.

## Root cause

The tokenizer collects a string's code points into an array
and passes the whole array to one call as arguments,
which live on the stack.
At tag `v1.0.3`:

- [basic string, line 542](https://github.com/ota-meshi/toml-eslint-parser/blob/6008e35499342f1116262162d16dbcab0c84760c/src/tokenizer/tokenizer.ts#L542)
- [multi-line basic string, line 576](https://github.com/ota-meshi/toml-eslint-parser/blob/6008e35499342f1116262162d16dbcab0c84760c/src/tokenizer/tokenizer.ts#L574-L578)
- [literal string, line 672](https://github.com/ota-meshi/toml-eslint-parser/blob/6008e35499342f1116262162d16dbcab0c84760c/src/tokenizer/tokenizer.ts#L672)
- [multi-line literal string, line 706](https://github.com/ota-meshi/toml-eslint-parser/blob/6008e35499342f1116262162d16dbcab0c84760c/src/tokenizer/tokenizer.ts#L704-L708)

```ts
// src/tokenizer/tokenizer.ts, line 542
this.endToken("BasicString", "end", String.fromCodePoint(...out));
```

The other three sites pass `String.fromCodePoint(...out)` the same way.
Number tokens are converted the same way too,
and were not tried with a number that long.

## Verification

Version under test:
`toml-eslint-parser` 1.0.3,
the latest release on 2026-12-24,
tag commit `6008e35499342f1116262162d16dbcab0c84760c`,
on Node 26.15.1.

```js
// harness.mjs, beside a clone of the parser in repo/
import { parseTOML } from './repo/src/index.ts';

for (const length of [100_000, 150_000, 1_000_000]) {
  try {
    parseTOML('a = "' + 'x'.repeat(length) + '"\n');
    console.log(length, 'parsed');
  } catch (error) {
    console.log(length, error.constructor.name, error.message);
  }
}
```

```bash
# repo/node_modules needs eslint-visitor-keys, the parser's one runtime dependency.
node harness.mjs
```

Every one of the four string forms parsed at 100,000 characters
and threw at 150,000 and 1,000,000.
Comments and bare keys parsed at all three lengths.
The exact length that fails depends on the stack left when the parser is called.

The code of `v0.12.0` has the same calls,
read and not run.

## Workaround

None at our boundary keeps such a document:
`parseTomlEdit` cannot shorten a string before the parser reads it.
It already reports the failure as `TomlEditError` rather than crashing.
The tradeoff of leaving it is that a TOML file with a string of that size cannot be read at all.

## What does not work

A larger stack (`node --stack-size`) was not tried:
it moves the limit and leaves it,
and it is not ours to set for a library's caller.

## Prototyped fix

[The patch](toml-eslint-parser-long-strings-overflow-the-call-stack.patch)
converts the code points of the four string tokens in parts of 32,768.
It was applied to a disposable clone at `v1.0.3`.
With it,
all four string forms parsed at 100,000,
150,000 and 1,000,000 characters
and returned strings of those lengths.
The parser's own test suite was not run,
since its development dependencies were not installed.

## Upstream filing decision

No `.out-of-scope/` entry names this parser.
Filing is the owner's decision.
A report written by an agent that a maintainer judges low in effort can put the poster's account
on a trust or block list that follows it to other projects.
No recommendation is made,
since the readiness items listed here as not run are not done.

1. Upstream's fault:
   yes,
   TOML sets no limit on a string's length.
2. Fixable upstream:
   yes,
   see the prototype.
3. Supported use:
   yes,
   the parser reads TOML 1.0 and 1.1,
   where such a document is valid.
4. Contributions welcome:
   no contribution policy,
   issue template,
   AI rule or trust list was found
   in `.github/` or `README.md` at `v1.0.3`.
5. Likely to be fixed:
   no sign against.
6. Prototype:
   yes,
   see "Prototyped fix".

Searched on 2026-12-24,
with no matching report or work in progress:
`gh search issues` for `call stack` and `RangeError`,
`gh search prs` for `fromCodePoint`,
`gh pr list --state all` for `fromCodePoint OR tokenizer string stack`,
and the titles of open issues.

Readiness items not run:
a reproduction repository with a CI workflow,
running the draft's reproduction exactly as written,
and a run of the 0.x line.

### Draft issue, do not file as-is

~~~markdown
Title: String tokens over about 150,000 characters throw RangeError: Maximum call stack size exceeded

`parseTOML` of 1.0.3 throws `RangeError: Maximum call stack size exceeded`
for a basic, multi-line basic, literal or multi-line literal string of 150,000 characters.
100,000 characters parse. Comments of 1,000,000 characters parse.

```js
import { parseTOML } from 'toml-eslint-parser';

parseTOML('a = "' + 'x'.repeat(150_000) + '"\n');
```

The string tokens pass every code point as an argument:
[tokenizer.ts line 542](https://github.com/ota-meshi/toml-eslint-parser/blob/6008e35499342f1116262162d16dbcab0c84760c/src/tokenizer/tokenizer.ts#L542),
and likewise at [576](https://github.com/ota-meshi/toml-eslint-parser/blob/6008e35499342f1116262162d16dbcab0c84760c/src/tokenizer/tokenizer.ts#L574-L578), [672](https://github.com/ota-meshi/toml-eslint-parser/blob/6008e35499342f1116262162d16dbcab0c84760c/src/tokenizer/tokenizer.ts#L672) and [706](https://github.com/ota-meshi/toml-eslint-parser/blob/6008e35499342f1116262162d16dbcab0c84760c/src/tokenizer/tokenizer.ts#L704-L708).

Suggested fix: convert the code points in parts, for example 32,768 at a time,
in a helper used by the four string states.

This report was prepared with an AI assistant (Claude).
~~~
