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

const forms = [
  ['basic', (n) => 'a = "' + 'x'.repeat(n) + '"\n'],
  ['multi-line basic', (n) => 'a = """' + 'x'.repeat(n) + '"""\n'],
  ['literal', (n) => "a = '" + 'x'.repeat(n) + "'\n"],
  ['multi-line literal', (n) => "a = '''" + 'x'.repeat(n) + "'''\n"],
  ['comment', (n) => '# ' + 'x'.repeat(n) + '\n'],
  ['bare key', (n) => 'x'.repeat(n) + ' = 1\n'],
];
for (const [name, source] of forms) {
  for (const length of [100_000, 150_000, 1_000_000]) {
    try {
      parseTOML(source(length));
      console.log(name, length, 'parsed');
    } catch (error) {
      console.log(name, length, error.constructor.name, error.message);
    }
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

The published `toml-eslint-parser` 0.12.0,
run with `eslint-visitor-keys` 3.4.3,
gave the same results for the four string forms at the same three lengths.

## Workaround

None at our boundary keeps such a document:
`parseTomlEdit` cannot shorten a string before the parser reads it.
It already reports the failure as `TomlEditError` rather than crashing.
The tradeoff of leaving it is that a TOML file with a string of that size cannot be read at all.

## What does not work

A larger stack moves the limit and leaves it:
with `node --stack-size=4000`,
the unpatched parser read a basic string of 150,000 characters
and still threw at 1,000,000.
The stack size is also not ours to set for a library's caller.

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
What was still open on 2026-12-24 was done on 2026-12-25
("Checked again on 2026-12-25").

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

Readiness,
checked on 2026-12-24:

- The draft's reproduction,
  run as written against the installed 1.0.3,
  threw the `RangeError`.
- The patch applied with `git apply` to a fresh clone at `v1.0.3`.
  The harness under "Verification" threw for the four string forms at 150,000 and 1,000,000 characters
  without it,
  and parsed all of its cases with it.
- The 0.x line was run,
  as recorded under "Verification".
- Not run:
  a reproduction repository with a CI workflow,
  which would be a new repository under the owner's account.
- Not checked:
  the permalinks in `agent-browser`.
  Their line numbers were compared with the raw file at that commit,
  fetched with `curl`.

### Checked again on 2026-12-25

- 1.0.3 is still the newest release.
  On Node.js 24.24.0 all four kinds of string parse with 100,000 characters and throw with 150,000.
- [The patch](toml-eslint-parser-long-strings-overflow-the-call-stack.patch) applies to `main` at `12bf5dade5`.
  The project's own tests pass with it and without it.
  They need `js-yaml` 4.1.0:
  a newer one refuses a deeply nested file of the test data,
  with our patch or without it.
- The searches of that day found no report of this and no pull request,
  and the project still has no rule for reports or about AI.
- [The reproduction](https://github.com/Aquaticat/toml-eslint-parser-long-string-overflows-the-stack-reproduction) fails in two runs at the step "Expected" and nowhere else.
- A DeepSeek model,
  another vendor than the writer's,
  looked for rules the text breaks;
  what it found was weighed and worked in.

### Text to post

**Posted on 2026-12-26** as [ota-meshi/toml-eslint-parser#306](https://github.com/ota-meshi/toml-eslint-parser/issues/306),
word for word.

~~~md
Title: A string of 150,000 characters throws `RangeError: Maximum call stack size exceeded`

`parseTOML` throws when a string is long. The exact length depends on how much of the stack is in use; here 100,000 characters still parse:

```js
import { parseTOML } from 'toml-eslint-parser';

parseTOML('a = "' + 'x'.repeat(100_000) + '"\n');

// RangeError: Maximum call stack size exceeded
parseTOML('a = "' + 'x'.repeat(150_000) + '"\n');
```

Multi-line basic strings, literal strings and multi-line literal strings do the same. I ran this with `toml-eslint-parser` 1.0.3 on Node.js 24.24.0.

For these strings the tokenizer passes every code point to `String.fromCodePoint` as an argument of its own: [basic](https://github.com/ota-meshi/toml-eslint-parser/blob/12bf5dade5/src/tokenizer/tokenizer.ts#L542), [multi-line basic](https://github.com/ota-meshi/toml-eslint-parser/blob/12bf5dade5/src/tokenizer/tokenizer.ts#L576), [literal](https://github.com/ota-meshi/toml-eslint-parser/blob/12bf5dade5/src/tokenizer/tokenizer.ts#L672) and [multi-line literal](https://github.com/ota-meshi/toml-eslint-parser/blob/12bf5dade5/src/tokenizer/tokenizer.ts#L706) strings. Converting 32,768 of them at a time and joining the parts fixes it, and all tests pass with that change.

Workflow that shows it: https://github.com/Aquaticat/toml-eslint-parser-long-string-overflows-the-stack-reproduction/actions/runs/51877153858

Written by an agent (Claude Code, claude-opus-5-6).
~~~
