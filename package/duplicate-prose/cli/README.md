# duplicate-prose

Finds prose in tracked Markdown that says the same thing twice.

This crate holds step 1 only:
`duplicate-prose passages` prints every paragraph and list item of at least twelve words as one JSON line.
Comparison,
embeddings and reports are not built yet.

## Run

Run from any folder inside the checkout:

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/duplicate-prose/cli:build
./package/duplicate-prose/cli/target/release/duplicate-prose passages
```

The command finds the checkout root from whatever folder it starts in,
and reads the settings file,
`git ls-files` and `file-enforcer outputs` from that root.

Each output line is one JSON object:

```json
{"path":"AGENTS.md","startLine":1,"endLine":2,"text":"..."}
```

- `path` is the tracked file's path relative to the repository root.
- `startLine` and `endLine` are inclusive 1-based source line numbers.
- `text` joins the passage's source line breaks with single spaces and collapses every whitespace run to one space.

A passage is one paragraph,
inside a list item or not.
In an item without blank lines (a tight list) each stretch of text between blocks is one passage,
so text before a code block and text after it are two.
A nested list item is a passage of its own.
Headings,
fenced and indented code,
HTML comments,
front matter and link definitions are not passages.
Passages under twelve words are dropped;
the count is the named setting `MINIMUM_PASSAGE_WORDS` in `src/passages.rs`.

Only Git-tracked `.md` and `.mdx` files are read,
and tracked symbolic links are left out.
Files are read one at a time and each passage prints as soon as it is found.
A tracked file deleted from the working tree is skipped with one line on standard error;
a file that exists but cannot be read or is not UTF-8 stops the command.
A file counts as generated when `file-enforcer outputs` prints a line with `"type":"outputs"`,
`"code":"generated-path"` and `"wholeFile":true`;
those files are left out.
Generated mirrors such as `.claude/skills` and `.factory/skills` are left to that generated list,
so `.agents/skills` originals are scanned without their copies.
If `file-enforcer outputs` is missing or fails,
the command stops with an error naming the command;
it never scans without the list.

Errors go to standard error and name the file or command and what to do.

## Settings file

`duplicate-prose.config.jsonc` sits at the repository root.
It holds two arrays and each entry carries a comment with its reason:

- `excludedPatterns`:
  Git-style path patterns relative to the repository root,
  for archives,
  evidence,
  logs,
  fixtures and paused packages.
- `neverComparedPairs`:
  pairs of tracked Markdown paths that later comparison steps must never compare with each other.
  The first pair is `AGENTS.md` with `doc/philosophy/agents.md`,
  because the second explains the first.

The `passages` command reads and checks this file:
a malformed settings file,
an invalid pattern or a pair naming a path that is not a tracked Markdown file stops the run before any passage prints.

## Test

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/duplicate-prose/cli:test
```

The tests cover every named Markdown block kind,
paragraphs of loose list items,
non-ASCII text,
a file without a final line break,
an empty file,
a pattern matching nothing,
a broken settings file,
a missing or failing `file-enforcer outputs` stand-in,
whole-file generated paths,
agent skills and their generated copies,
a nested starting folder,
deleted and unreadable tracked files,
symbolic links,
untracked files and the pair check.
The command tests use a stand-in program for `file-enforcer outputs`,
because its output lines are the fixed contract named above.

## Not built yet

Steps 2 to 6 of `doc/planning/finding-prose-that-says-the-same-thing-twice.md` are not in this crate yet:
Voyage embeddings with a text-hash cache,
nearest-neighbour search,
reranking,
grouped reports and dismissed groups.
No release of this crate is out.
