# duplicate-prose

Finds prose in tracked Markdown that says the same thing twice.

This crate lists passages and embeds them:
`duplicate-prose passages` prints every paragraph and list item of at least twelve words as one JSON line,
and `duplicate-prose embed` leaves a Voyage vector for each passage in one SQLite file.
Neighbour search,
reranking and reports are not built yet.

## Run

Build from the repository root:

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/duplicate-prose/cli:build
```

Run the built program from any folder inside the checkout.
It finds the checkout root by itself,
and reads the settings file,
`git ls-files` and `file-enforcer outputs` from that root.

In a new terminal,
the stand-in for `DUPLICATE_PROSE_VOYAGE_API_KEY` is already set,
so run:

```bash
./package/duplicate-prose/cli/target/release/duplicate-prose embed
```

In an older terminal or from an agent,
start it through the `secret` command:

```bash
secret run -- ./package/duplicate-prose/cli/target/release/duplicate-prose embed
```

To see the missing-text count and estimated cost without a key or a request:

```bash
./package/duplicate-prose/cli/target/release/duplicate-prose embed --estimate
```

The estimate prints how many distinct passage texts have no vector,
an estimated token count (one token per four Unicode characters,
at least one per text),
and the estimated US dollars from the model's table price.
The real token count in each answer's `usage.total_tokens` is what the cost row stores.
The end of a real run prints the tokens and US dollars spent in that run.

If `DUPLICATE_PROSE_VOYAGE_API_KEY` is missing,
the error names both starts:
`duplicate-prose embed` in a new terminal and `secret run -- duplicate-prose embed`.

Voyage is called at `https://api.voyageai.com/v1/embeddings` with model `voyage-4-large`,
1024 numbers,
no `input_type`,
and `truncation: false`.
The value of `DUPLICATE_PROSE_VOYAGE_API_KEY` is sent unchanged as `authorization: Bearer <value>`.
Its form is never checked and its value is never printed.
When Voyage answers 401 or 403,
the message gives the status and leaves the answer text out.
A 401 message names both causes:
the key or a stand-in that stopped working because the terminal it was started from was closed.
It says to start the tool again from an open terminal,
and that everything already stored stays so nothing is paid for twice.

`ureq` 3.6 uses the features `rustls` and `platform-verifier` with `RootCerts::PlatformVerifier`,
so `secret`'s `SSL_CERT_FILE` certificate and `HTTPS_PROXY` are used.
This TLS setup was tried through `secret run` on 2026-12-26;
the crate's own tests use a loopback server,
never real Voyage and never `secret`.

## Passages

Each `passages` output line is one JSON object:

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

The commands read and check this file:
a malformed settings file,
an invalid pattern or a pair naming a path that is not a tracked Markdown file
stops the run before any passage is printed or embedded.

## Vector database

Everything paid for is kept in one SQLite file at the checkout root:

```text
<checkout>/.duplicate-prose.local.dir/index.sqlite
```

The root is found by walking up from the current folder to the nearest folder holding `.git`.
The repository's `.gitignore` ignores the folder through the `*.local.*` pattern;
`git check-ignore -v .duplicate-prose.local.dir/index.sqlite` names `.gitignore` on 2026-12-26.
SQLite is compiled into the binary,
so no system SQLite library is needed.

The schema carries `PRAGMA user_version = 1` and has two tables:

- `vectors(model, text_sha256, vector)`:
  primary key `(model, text_sha256)`,
  where `text_sha256` is the 32-byte SHA-256 of the passage text and `vector` is a 1024-byte blob.
  Each number is divided by the vector's largest absolute number,
  multiplied by 127 and rounded half away from zero by
  `monochromatic-nearest-vectors`'s `Vectors::add_f32` and `bytes_of`,
  which the later neighbour search reads as `sqlite-vec` `int8` bytes.
- `requests(id, requested_at, model, text_count, tokens, us_dollars)`:
  one row per paid request with its ISO 8601 time,
  model,
  number of texts,
  tokens and US dollars.
  Reranker scores can join on this table in a later schema version.

A database whose `user_version` is newer than this build's is refused before any write
and left byte for byte as it was.
Each answer's vectors and its cost row commit in one transaction before the next request is sent,
so a run stopped at any moment keeps every answer it paid for.

A text is sent only when its model and SHA-256 have no stored vector,
and two passages with the same text send one text.
Passages are read one at a time and only one answer's vectors are held in memory.

## Limits, prices and retries

The model price table is `MODEL_PRICES` in `src/voyage_api.rs`:

- `voyage-4-large`:
  0.12 US dollars per million tokens,
  from `https://docs.voyageai.com/docs/pricing`,
  read on 2026-12-26.
- A model without a price row stops with an error naming the model.

Voyage's limits for one `voyage-4-large` request are 1000 texts and 120000 tokens
(`https://docs.voyageai.com/docs/embeddings`,
read on 2026-12-26).
Requests are batched under both limits,
and a refusal as too large is sent again in two halves;
a single refused text stops with an error.
A 429 or 5xx answer is retried up to five attempts with waits that start at 200 ms and double.
Other refusals stop with the HTTP status and what to do.

For tests and a stand-in server,
`DUPLICATE_PROSE_VOYAGE_ENDPOINT` overrides the default embeddings address;
unset,
the real Voyage address is used.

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

The embedding step is tested against a loopback server the tests start.
That server is a stand-in built from Voyage's documented request and answer shape and error-code descriptions,
not from a recorded Voyage answer.
The embedding tests cover:

- a stored text is not sent again,
  and request rows record time,
  model,
  text count,
  tokens and dollars;
- two passages with the same text are sent once;
- the process ended between two answers keeps the first answer and resumes with the rest;
- an answer with a wrong count or width is refused and stores nothing;
- a 401 prints the status without the key or the answer text;
- a missing key names both ways to start the tool;
- a 429 is retried after the first wait,
  measured against the named wait constant;
- a too-large refusal is split into halves;
- `--estimate` prints the missing count and cost without a key or database;
- a database made by a newer schema version is refused and left unchanged;
- the per-passage hash and token estimate grow linearly with the text count.

## Not built yet

Nearest-neighbour search,
reranking,
grouped reports and dismissed groups from
`doc/planning/finding-prose-that-says-the-same-thing-twice.md`
are not in this crate yet.
No release of this crate is out.

Status:
unapproved and non-final;
this README was updated in the run that built the embedding step,
the tests named above passed against the loopback stand-in,
and real Voyage and `secret run` were not invoked in this run.
