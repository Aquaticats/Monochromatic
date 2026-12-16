# oxlint's autofix rewrote a ternary around `slice(0, (-1),)` into a syntax error

One occurrence,
recorded 2026-11-29T08:00:48-05:00.
It is one run,
so nothing here is a rate.

## Symptom

`mise run //package/config/lfs-r2-worker:format:oxlint` is `oxlint --fix` through
`package/monorepo-task/core-exec` with oxlint 1.95.0,
and `package/config/oxlint`'s stylistic and unicorn rules.
Run over a file that held this line:

```ts
  const kept = cut.endsWith('-',) ? cut.slice(0, (-1),) : cut;
```

it reported `Found 2 warnings and 7 errors`,
and the file it had just rewritten no longer parsed:

```ts
  const kept = cut.endsWith('-',) ? cut.slice(
    0,
    -1
  ),) : cut;
```

The errors were oxlint's own reports against its output:
"Expected :
but found ,"
at the `),)` on the fourth line,
then `TS1005`,
two `TS1134`,
`TS2451` twice for a redeclared `cut`,
and `TS7005` for `cut` becoming `any`.
So the fixer both broke the statement and left the rest of the file's syntax analysis
reading a variable it thought had been declared twice.

## What was asked of that line

Two rules wanted opposite edits:

- `unicorn(prefer-negative-index)` wants `slice(0, -1)` rather than `slice(0, cut.length - 1)`;
- `stylistic(argument-per-line)` wants each call argument on its own line.

The single-line form satisfied the first and broke the second;
the fixer,
splitting the arguments,
dropped the parentheses around `-1`,
and moved the call's closing parenthesis past the ternary's `:`.

## The write-up's evidence

The before and after pair above is copied from the round's own output:
the file's text before `format:oxlint`,
and the same region printed after it by `sed -n '455,495p' src/client-tokens.ts`.
No second run was made:
reproducing it would rewrite a file again,
and one occurrence is enough to state that the fixer can produce invalid syntax here,
which is all the workaround in section `The write-up's evidence` needs.

## The workaround

Spell the negative index so each rule is satisfied before the fixer runs:

```ts
  const kept = cut.endsWith('-',)
    ? cut.slice(
      0,
      (-1),
    )
    : cut;
```

That form passes `lint:oxlint` with zero warnings and zero errors,
so the fixer has nothing left to change there.

Two habits follow,
and they are the general ones:

- after any `format:*` autofix run on TypeScript,
  run `lint:types` or `lint:oxlint`,
  which reports its own TypeScript diagnostics,
  before trusting the file;
- when a fixer's own output is an error,
  repair the line by hand,
  and say so in the commit message:
  a formatter that turned valid code into invalid code was not obeying either rule.

## Not this defect

- `mise run format:oxlint` failing on an unrelated rule is a different report:
  it names the rule and leaves the file parsable.
- The repository's Markdown fixer,
  `mise run format:monochromatic-lint`,
  also rewrites prose;
  its `markdown/semantic-line-breaks-at-no-boundary` warning has no fix at all,
  and nothing in this note is about it.
