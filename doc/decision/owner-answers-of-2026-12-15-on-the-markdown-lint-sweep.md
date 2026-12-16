# The owner's answers of 2026-12-15 on the Markdown lint sweep

Asked through the question tool by the session that ran the sweep,
and answered at about 2026-12-15T10:09-05:00.
Recorded 2026-12-15T10:10:53-05:00.
What the sweep did is in `doc/planning/repository-linter-stays-at-zero.md`,
"The whole tree of Markdown files,
swept on 2026-12-15".

## Landing the sweep

Chosen:

```text
You merge it now (Recommended)
```

`main` was fast-forwarded to `d9a9a1e47b` that minute.

## Text that must not change is named in the configuration

The question offered to keep,
to halve or to undo two ways the sweep had silenced findings in quoted Rust:
a special case in the linter that reported nothing inside a fenced listing,
and the word `monochromatic-lint-skip-rustdoc` on 27 fences.
The owner chose none of the three and wrote:

```text
This isn't really right. You're supposed to configure the config so for glob of files where text in some places shouldn't change, narrowly relevant rules are narrowly disabled.
```

So both were taken out,
and `monochromatic-lint.config.jsonc` names the files instead:

- `quoted-doc-comments-keep-their-line-breaks` turns `markdown/semantic-line-breaks-at-no-boundary` off
  for the doc comments inside the Rust fences of `doc/troubleshooting` and of three planning records.
- `quoted-rust-carries-no-rustdoc` turns `rust/require-rustdoc` off for the Rust fences of seven records.

One of the 62 breaks stood in our own example,
in `.agents/skills/dum-dum-non-ts/SKILL.md`,
and was joined by hand.

Not decided by this answer,
and left as it was:
`markdown/semantic-line-breaks` has reported nothing inside any fenced listing since `cd9ead3f3c`,
by a special case in the linter of the same kind.

## The doc comments of Rust files

Chosen:

```text
Sweep them next (Recommended)
```

The option's text:
"Same fixer,
package by package,
with each package built and its tests run before its commit.
Con:
touches thousands of source files,
so it can conflict with the open code branches;
I would leave out files those change."

## Files other branches change

Typed at about 2026-12-15T10:27-05:00,
after the session reported that it had left out the files recent branches change:

```text
Treat whoever owning other branches as dead and we just fix them.
```

So the ten Markdown files and the 118 Rust files that were left out for that reason are swept like the rest.
The branches were left as they are:
the words are about the files,
and none of the branches was changed or deleted.
A branch that changes such a file meets a conflict in its wraps when it merges;
running `monochromatic-lint --fix` and then `--fix-content` on the branch's own copy first
brings both sides to the same wraps.
