# Why the brief headers turn two line-break rules off

Status:
unapproved and non-final,
written 2026-11-30 by the round that wrote the briefs in this folder,
which may be wrong about the format and has said in its report where it chose.

## What the briefs are

Each `*.brief.md` here is read by a script,
one field to a line,
in the form the coordinating session gave.
Each field is its label,
a colon and its value,
in this order:

- `NAME`:
  kebab case,
  a clause true when the work is done;
- `KIND`:
  one of `fix`,
  `feat`,
  `docs`,
  `test` and `refactor`;
- `ISSUES`:
  issue numbers;
- `TITLE`:
  one sentence;
- `CPU`:
  a percentage;
- `MEMORY`:
  a size;
- `QUOTE`:
  a path,
  then ` :: `,
  then a sentence copied from that file;
- `REPORT`:
  one line;
- `BODY`:
  nothing more on its line,
  and from the next line the brief,
  from "## What this is" on.

This list replaced a fenced block on 2026-12-04T19:16:24-05:00,
written by the coordinating session:
the block began a line with the fifth field's label and its colon,
which the rule `ncd-reserved-shortcodes` of `forbidden-strings.append.txt` reserves,
and the `forbidden-strings` workflow had failed on `main` for that line since this page's commit `fe1526d92b`.
The briefs themselves carry no such line.

A field's value is prose,
so the line holds a break point character,
and the repository's Markdown rules ask for a line break after each one.
That is the whole of the conflict this page records.

## What the two rules say

`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint --rules` lists both:

```text
{"id":"markdown/semantic-line-breaks","fixable":true,"fixClass":"whitespace",...,"suppressible":true}
{"id":"markdown/semantic-line-breaks-at-no-boundary","fixable":false,"fixClass":null,...,"suppressible":true}
```

The first reports each break point that holds no line break after it,
so `NAME: git-policy-cli-a-brief` is one finding at its colon and another at every comma in its value;
the second reports a line break that stands where no break point does,
which the header's own wrapped form would otherwise raise.

`monochromatic-lint --fix` acts on the first rule,
and on a header it does this,
measured on `6424-one-look-at-a-held-index-lock-walks-the-processes-once.brief.md`:

```text
NAME:
git-policy-cli-one-look-at-a-held-index-lock-walks-the-processes-once KIND:
fix ISSUES:
6424 TITLE:
A look at a held index.lock walks the process table once,
```

That is no longer the format:
`NAME`'s value now ends a line that holds `KIND:`,
and a script reading a field per line reads neither.

## Why the configuration cannot carry this

A configuration entry selects files and rules,
nothing narrower:

```jsonc
// monochromatic-lint.config.jsonc, the shape every entry has
{ "name": "...", "files": ["**/*.md"], "rules": { "<rule id>": { "severity": "..." } } }
```

So the narrowest exclusion that reaches a header,
`files: ["**/*.brief.md"]`,
stops both rules judging the brief's prose as well,
and the prose is the part that must be judged:
it is most of the file.
There is no key for a line range in a file,
so no entry can name one field line,
and setting the rule's severity lower for the whole tree to reach a header
would weaken it everywhere a document is written,
which is a change the owner has not made.

## What stands instead

One directive around the header of each brief,
with its reason,
in the form this repository already uses once
(`doc/troubleshooting/remove-dir-all-empties-a-directory-renamed-out-of-its-tree.md`):

```text
<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
... the header ...
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
```

The prose below the enable line is judged by both rules:
the linter's `--fix` broke it at every break point,
and each break the second rule refused was joined by hand,
so this folder reports no finding at all
(`monochromatic-lint doc/handover/briefs-written-by-rounds-2026-11-30/` exits zero with nothing printed).

## What it costs

The first line of a brief is the directive,
not `NAME:`,
so a reader of these files takes each field by its label and not by its position,
and one that expected `NAME:` on line one finds it on line two.
Each `QUOTE:` line stays one line,
which is what makes it checkable against its file:
the round that wrote them checked every one with a script,
collapsing whitespace and the `///` and `#` markers a comment puts at a line's start.
