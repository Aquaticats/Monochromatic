# duplicate-prose

Finds prose in a repository's Markdown that says the same thing twice,
also when it says it in other words.

It compares meaning,
not letters:
[Voyage AI](https://www.voyageai.com/),
a paid service,
turns each place into numbers and scores the places that come close to each other.
It only reports.
It never changes a document and never blocks a commit.

EXTREMELY UNSTABLE AND UNFINISHED.
Its releases are alphas and are on GitHub as archives,
in no registry.

## What it does

`duplicate-prose score` compares every place with the rest of the repository and keeps the answers,
and `duplicate-prose report` shows what is said twice:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/find-repeats-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/find-repeats-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/find-repeats-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/find-repeats-in-zsh-still-light.svg">
<img src="asset/readme/find-repeats-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: duplicate-prose score compares an invented shop&#39;s three documents in three steps and prints the cost, and duplicate-prose report shows that README.md and doc/closing-the-shop.md both say that unsold bread goes to the Mill Street shelter, in different words.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/find-repeats-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/find-repeats-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/find-repeats-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/find-repeats-in-bash-still-light.svg">
<img src="asset/readme/find-repeats-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: duplicate-prose score compares an invented shop&#39;s three documents in three steps and prints the cost, and duplicate-prose report shows that README.md and doc/closing-the-shop.md both say that unsold bread goes to the Mill Street shelter, in different words.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/find-repeats-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/find-repeats-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/find-repeats-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/find-repeats-in-fish-still-light.svg">
<img src="asset/readme/find-repeats-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: duplicate-prose score compares an invented shop&#39;s three documents in three steps and prints the cost, and duplicate-prose report shows that README.md and doc/closing-the-shop.md both say that unsold bread goes to the Mill Street shelter, in different words.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/find-repeats-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/find-repeats-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/find-repeats-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/find-repeats-in-pwsh-still-light.svg">
<img src="asset/readme/find-repeats-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: duplicate-prose score compares an invented shop&#39;s three documents in three steps and prints the cost, and duplicate-prose report shows that README.md and doc/closing-the-shop.md both say that unsold bread goes to the Mill Street shelter, in different words.">
</picture>
</a>

</details>

`duplicate-prose check` looks only at what your change touches,
committed or not,
and shows which of it another file already says:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/check-a-change-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-a-change-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-a-change-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-a-change-in-zsh-still-light.svg">
<img src="asset/readme/check-a-change-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: a section about the end of a shift is added to doc/first-day.md, and duplicate-prose check shows that README.md already says the same about switching off the ovens.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/check-a-change-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-a-change-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-a-change-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-a-change-in-bash-still-light.svg">
<img src="asset/readme/check-a-change-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: a section about the end of a shift is added to doc/first-day.md, and duplicate-prose check shows that README.md already says the same about switching off the ovens.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/check-a-change-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-a-change-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-a-change-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-a-change-in-fish-still-light.svg">
<img src="asset/readme/check-a-change-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: a section about the end of a shift is added to doc/first-day.md, and duplicate-prose check shows that README.md already says the same about switching off the ovens.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/check-a-change-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-a-change-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-a-change-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-a-change-in-pwsh-still-light.svg">
<img src="asset/readme/check-a-change-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: a section about the end of a shift is added to doc/first-day.md, and duplicate-prose check shows that README.md already says the same about switching off the ovens.">
</picture>
</a>

</details>

A repeat that is meant to stay goes into `duplicate-prose.ignore.txt` with its reason,
and the report leaves it out from then on:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/dismiss-a-repeat-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/dismiss-a-repeat-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/dismiss-a-repeat-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/dismiss-a-repeat-in-zsh-still-light.svg">
<img src="asset/readme/dismiss-a-repeat-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: duplicate-prose report shows one repeat, its identifier is written into duplicate-prose.ignore.txt with a reason, and the next report counts it as dismissed and shows nothing else.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/dismiss-a-repeat-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/dismiss-a-repeat-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/dismiss-a-repeat-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/dismiss-a-repeat-in-bash-still-light.svg">
<img src="asset/readme/dismiss-a-repeat-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: duplicate-prose report shows one repeat, its identifier is written into duplicate-prose.ignore.txt with a reason, and the next report counts it as dismissed and shows nothing else.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/dismiss-a-repeat-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/dismiss-a-repeat-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/dismiss-a-repeat-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/dismiss-a-repeat-in-fish-still-light.svg">
<img src="asset/readme/dismiss-a-repeat-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: duplicate-prose report shows one repeat, its identifier is written into duplicate-prose.ignore.txt with a reason, and the next report counts it as dismissed and shows nothing else.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/dismiss-a-repeat-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/dismiss-a-repeat-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/dismiss-a-repeat-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/dismiss-a-repeat-in-pwsh-still-light.svg">
<img src="asset/readme/dismiss-a-repeat-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: duplicate-prose report shows one repeat, its identifier is written into duplicate-prose.ignore.txt with a reason, and the next report counts it as dismissed and shows nothing else.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The recordings use an invented shop's documents and a stand-in for Voyage.
Its scores are what the real Voyage answered for these sentences on 2026-12-26;
its token counts,
and so the prices on screen,
are made up.
In the last two recordings `duplicate-prose score` ran before the first prompt.

## What it needs

- A Git repository.
  Only its tracked `.md` and `.mdx` files are read.
- [`file-enforcer`](../../file-enforcer/cli/README.md) on the search path.
  It names the files it generates from others,
  and those are left out:
  a copy that is made from its source cannot drift from it.
  A repository without a `file-enforcer` configuration has no such files,
  and nothing needs to be set up there.
- A file `duplicate-prose.config.jsonc` in the repository's top folder
  ("Settings file").
  This one leaves nothing out:

  ```jsonc
  // duplicate-prose.config.jsonc
  {
    "excludedPatterns": [],
    "neverComparedPairs": []
  }
  ```

- A Voyage key in `DUPLICATE_PROSE_VOYAGE_API_KEY` for `score`,
  `check` and `embed`.
  `report` reads stored answers and needs no key.
- Linux,
  x86_64 or aarch64,
  with glibc 2.39 or newer.

Your prose leaves the computer.
Every place of at least 40 words is sent to Voyage,
with `<address>` in place of each mail address.
Nothing else is taken out,
so leave out files with secrets through `excludedPatterns`.

## Install

Each [release](https://github.com/Aquaticats/Monochromatic/releases?q=monochromatic-duplicate-prose)
holds one archive for each kind of processor.
This takes the newest one for x86_64:

```sh
# any folder; needs the gh command
gh release download "$(gh release list --repo Aquaticats/Monochromatic --limit 200 --json tagName --jq '[.[].tagName | select(startswith("monochromatic-duplicate-prose-v"))][0]')" --repo Aquaticats/Monochromatic --pattern '*x86_64-unknown-linux-gnu.tar.gz'
tar --extract --gzip --file monochromatic-duplicate-prose-*-x86_64-unknown-linux-gnu.tar.gz
install -D --target-directory="$HOME/.local/bin" monochromatic-duplicate-prose-*/duplicate-prose
```

## Use

```sh
# any folder inside the repository
duplicate-prose score --estimate   # what it would cost, without a key or a request
duplicate-prose score              # compare everything; later runs pay only for new text
duplicate-prose report             # the twenty strongest repeats
duplicate-prose report --all doc   # every repeat with a paragraph in the folder doc
duplicate-prose check              # what the change since main repeats
```

A group in the report ends in one of three ways:
one text stays and the other files link to it,
`file-enforcer` writes one source into every file that needs it,
or the group is dismissed.

In this repository `duplicate-prose` comes with the other tools
(`pants --no-pantsd run //:chromapm.install`),
and the key is kept by the `secret` command.
A new terminal has its stand-in already;
from an older terminal or an agent,
start the program with `secret run -- duplicate-prose score`.

## What it costs, and how often it is right

Measured on this repository on 2026-12-26 and 2026-12-27,
on a computer whose disk was busy with other work:

- The first full run compared about 26600 places,
  took 54 minutes,
  used 463 MB of memory and cost 17 US dollars at Voyage's list price.
  Later runs pay only for new text,
  about six hundredths of a cent for each place.
- A later run with little new text took a little over two minutes.
- `report` took 11 to 79 seconds,
  and a `check` of 17 changed places 23 to 41.
- The database takes 315 MB.
- Claude Sonnet and DeepSeek judged 1207 pairs of places without seeing the scores;
  no person did.
  Where both agree,
  4.6 percent of the shown pairs say nothing twice,
  and 96 percent of the places that mostly repeat each other are found.
  By the answers of only one of them it is 8 to 9 percent and 90 percent.
- About one shown pair in five is mostly the same.
  Most others share one point or a few,
  which is why the report prints the statement.
  Pairs that share only one point are not counted as missed when the report leaves them out,
  and it leaves out about half of them.

So read a group before you act on it.
How the models and cut-offs were chosen is in
[the plan](../../../doc/planning/finding-prose-that-says-the-same-thing-twice.md).

## Its commands

- `duplicate-prose places` prints every place as one JSON line.
- `duplicate-prose embed` stores a Voyage vector for each place text in one SQLite file.
- `duplicate-prose score` does that too,
  then scores the ten nearest places in other files with similarity 0.5 or more
  with the three steps of "The method for places".
- `duplicate-prose check` does the same for the places a change touches and shows them.
- `duplicate-prose report` prints the groups whose stored scores pass the three steps of "The method for places",
  each place with the statement that another place of its group repeats most clearly.

`--estimate` works with `embed`,
`score` and `check`.
It prints how many texts or pairs have no answer yet,
an estimated token count (one token per four Unicode characters,
at least one per text) and the price from the model's table.
For `score` and `check` each of the three steps names its pairs,
tokens and US dollars;
before a step's scores exist its number is an upper limit and the output says so.
The end of a real run prints the tokens and US dollars that run spent.

## Places

Each `places` output line is one JSON object:

```json
{"path":"AGENTS.md","headingLine":1,"titles":"Outer > Inner","number":0,"words":44,"paragraphFirstLines":[3,5],"text":"..."}
```

- `path` is the tracked file's path relative to the repository root.
- `headingLine` is the 1-based line of the place's heading,
  or 0 for text above the first heading.
- `titles` is the heading titles from the outermost down to the place's heading,
  joined by ` > `,
  or `(top)` above the first heading.
- `number` is the zero-based number of the place below its heading.
- `words` is the place's word count.
- `paragraphFirstLines` are the 1-based first source lines of the paragraphs that make up the place.
- `text` joins the place's paragraphs with line breaks;
  each paragraph's source line breaks are joined with single spaces and whitespace runs collapse to one space.
  `<address>` stands where the source has a mail address,
  so no address is sent to Voyage.

A place is the text below one heading,
made of paragraphs of at least 12 words,
cut before it passes 400 words,
and left out under 40 words
(`MINIMUM_PLACE_PARAGRAPH_WORDS` and `PLACE_CUTOFF_WORDS` in `src/places.rs`,
and `MINIMUM_PASSAGE_WORDS` in `src/passages.rs`).
Headings,
fenced and indented code,
HTML comments,
front matter and link definitions are not places.

Only Git-tracked `.md` and `.mdx` files are read,
and tracked symbolic links are left out.
Files are read one at a time and each place prints as soon as it is found.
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
  A name that ends in `/` stands for every tracked Markdown file below that folder,
  as for the languages of the website,
  where each page says the same as its translation on purpose.

The commands read and check this file:
a malformed settings file,
an invalid pattern or a pair naming a path that is not a tracked Markdown file
stops the run before any place is printed,
embedded or scored.

## Vector database

Everything paid for is kept in one SQLite file in the main checkout,
and every worktree of the repository uses that same file:

```text
<main checkout>/.duplicate-prose.local.dir/index.sqlite
```

The checkout is found by walking up from the current folder to the nearest folder holding `.git`.
In a linked worktree `.git` is a file that leads to the main checkout.
A submodule keeps a database of its own.
The repository's `.gitignore` ignores the folder through the `*.local.*` pattern;
`git check-ignore -v .duplicate-prose.local.dir/index.sqlite` names `.gitignore` on 2026-12-26.
SQLite is compiled into the binary,
so no system SQLite library is needed.

The schema carries `PRAGMA user_version = 3` and has these tables:

- `vectors(id, model, text_sha256, vector)` with `UNIQUE (model, text_sha256)`,
  an ordinary rowid table:
  one row per embedded text,
  where `text_sha256` is the 32-byte SHA-256 of the place text and `vector` is a 1024-byte blob.
  Each number is divided by the vector's largest absolute number,
  multiplied by 127 and rounded half away from zero by
  `monochromatic-nearest-vectors`'s `Vectors::add_f32` and `bytes_of`,
  which the neighbour search reads as `sqlite-vec` `int8` bytes.
  An ordinary rowid table keeps a vector at about 1.4 bytes per width byte;
  the version 1 `WITHOUT ROWID` table took about 4.6 bytes per width byte.
- `requests(id, requested_at, model, text_count, tokens, us_dollars)`:
  one row per paid request with its ISO 8601 time,
  model,
  number of texts (documents for a rerank request),
  tokens and US dollars.
- `rerank_score_keys(id, model, instruction)` with `UNIQUE (model, instruction)`:
  one small integer key for each reranker model and instruction pair,
  kept once in the table of their own.
- `rerank_scores(score_key_id, query_sha256, document_sha256, score)`
  with `PRIMARY KEY (score_key_id, query_sha256, document_sha256)` and `WITHOUT ROWID`:
  one directional reranker score keyed by that small key number,
  the query text hash and the document text hash.
  The primary key is the table itself,
  so no second index repeats the key.
  The two directions under one model and instruction are that model's average,
  so both averages are kept.
  On a scratch database of 1,000,000 score rows,
  this layout took about 87 bytes per row,
  where the version 2 layout took about 426 bytes for the same rows.

A database whose `user_version` is newer than this build's is refused before any write
and left byte for byte as it was.
A version 1 or 2 file is upgraded in place in one transaction:
the vectors of a version 1 file move into the ordinary rowid table,
the old version 2 score table is dropped without copying its rows,
every vector and request row stays,
and the version 3 score tables are created empty.
The old score rows are left out on purpose:
they belong to paragraphs and to instructions this version stops asking,
and nothing reads them again.
After the commit,
`VACUUM` compacts the file
and `PRAGMA wal_checkpoint(TRUNCATE)` shortens it on disk.
On the scratch database of 1,000,000 score rows,
the upgrade transaction took about 34 seconds,
`VACUUM` took about 0.06 seconds,
and the checkpoint took about 0.05 seconds.
The upgrade transaction commits before `VACUUM`,
so a run ended at any moment keeps every paid row.
Opening a version 1 or 2 file read-only changes nothing and finds no stored scores,
which a report or estimate run treats as no stored comparisons.

Each connection waits up to `BUSY_WAIT_TIMEOUT` in `src/vector_store.rs`
when another process writes the shared database,
and the write-ahead-logging setup retries while SQLite reports it busy,
so two runs that meet go on.
The writing connection uses `PRAGMA journal_mode = WAL` and `synchronous = NORMAL`.
The disks here are often busy and each SQLite commit waits for the disk;
`score` gathers the answers of several requests in one transaction at most one second
(`SCORE_COMMIT_BATCH_WAIT` in `src/scoring_settings.rs`),
so a power loss costs at most a second of answers,
worth a fraction of a cent.
`embed` still commits each answer before sending the next request.

A text is sent for embedding only when its model and SHA-256 have no stored vector,
and two places with the same text send one text.
Places are read one at a time and only one answer's vectors are held in memory.

## Score

`duplicate-prose score` reads every listed place and rebuilds
`monochromatic-nearest-vectors`'s byte collection from the stored `voyage-4-large` vectors.
Vectors are held as bytes,
and the texts stay in memory from the moment they are listed,
so a file that somebody edits or deletes during the run neither stops it nor changes what is asked.
The next run finds the edited text.
Two texts are asked about each other once,
in however many files they stand.
A text without a stored vector is embedded first,
so `score` needs no `embed` run before it.
The command reads the files once,
at its start,
and embeds and compares that one list.

Each place takes its ten nearest places in other files with a similarity of 0.5 or more
(`NEAREST_NEIGHBOURS_PER_PLACE` and `MINIMUM_CANDIDATE_SIMILARITY` in `src/scoring_settings.rs`,
from "The method for places").
The search uses four threads by default
(`DEFAULT_SEARCH_THREADS`,
from the plan);
`--threads` changes it.
A place is never compared with another place of the same file,
nor with a place of a file that `neverComparedPairs` pairs with its own.
Both directions of a neighbour answer are deduplicated into one unordered pair.

Two places with the same text in different files are a pair without asking Voyage:
their score is 1 (`IDENTICAL_TEXT_SCORE`),
stored for both `once` model rows with no request and no cost row.

Every other pair goes through the three steps of "The method for places":

- Endpoint:
  `https://api.voyageai.com/v1/rerank`.
- One place or statement is `query` and the places compared with it are `documents`.
- `truncation` is `false`,
  except for a query longer than the 8000 tokens Voyage's rerankers read:
  that one is asked with `true`,
  and its first part decides.
- A stored score is found by model,
  instruction and the SHA-256 of the query text and document text,
  in the direction asked.

Step 3 asks `rerank-3-lite` in both directions with the `once` instruction in front of each place query:

```text
Relevant means that the document says again what the text says, in any wording, so that a person who looks after both would write it only once.
Text: 
```

A pair whose higher score is 0.62 or more
(`PLACE_RULE_FIRST_PASS_LITE_AT_LEAST` in `src/place_rule.rs`) goes on.

Step 4 asks `rerank-2.5` in both directions with the same `once` instruction.
A pair whose higher score is 0.54 or more
(`PLACE_RULE_SECOND_PASS_AT_LEAST` in `src/place_rule.rs`) goes on.

Step 5 sends each statement of the shorter place with the whole longer place,
and each statement of the longer place with the whole shorter place,
with `rerank-3-lite` and the `says` instruction:

```text
Relevant means that the document says what the text says, in any wording. The document may say much more. A document that only has the same subject, or says something else about it, is not relevant.
Text: 
```

With equal word counts the place that comes first in the listing is the shorter one.
A statement's score is stored under the SHA-256 of the statement's text and the SHA-256 of the place,
so a place that changes in one statement is asked again only where something changed.
One request asks one statement about all the places it must still be compared with.

The rule in `src/place_rule.rs` weighs the scores with the ratio of the lengths,
the logarithm of the shorter length and the share of common words.
A pair is shown from result -0.25 (`PLACE_RULE_SHOW_CUTOFF` in `src/place_rule.rs`) up,
which people see as score 1 / (1 + e^-result),
and equal text as exactly 1.

A score stays when files move and is asked again only when a text changes,
so a resumed run asks only the directions that are still missing.

Twelve requests run at once by default
(`DEFAULT_REQUESTS_AT_ONCE`,
from the measured 5024 requests in 38 seconds without a refusal);
`--requests-at-once` changes it.
A failed connection,
connection reset or timeout is retried like a 5xx answer,
for `embed` too,
so one lost connection does not end a run with thousands of requests.

## Check

`duplicate-prose check` shows which places a change touches say what another file already says.
The change runs from the merge base of `HEAD` and a base revision to the files as they are now,
uncommitted edits included.
`--base <revision>` names the base and `main` is the default
(`CHECK_DEFAULT_BASE` in `src/check_settings.rs`).
The check only reports and exits with success however many pairs it shows,
so no hook blocks a commit.

A place is touched when any paragraph in it has no paragraph with the same text in the same file at the merge base.
A renamed file is compared with its old path,
so a rename alone touches nothing.
A place whose paragraphs only moved within its file is not touched,
while a place copied from another file is touched.
The files are read once at the start and the whole run works on that one list.
A change that touches no place ends at once with one line saying so,
without a key and without reading vectors.

One command does everything a check needs.
It embeds the texts without a vector through the same store as `embed`,
takes the ten nearest neighbours of the touched places only
(`NEAREST_NEIGHBOURS_PER_PLACE` and `MINIMUM_CANDIDATE_SIMILARITY` in `src/scoring_settings.rs`),
and asks all three steps of "The method for places" for those pairs only,
through the same store as `score`,
with each request's cost row.
It never scores a pair without a touched place,
and a stored vector or score is never asked again.
The three steps use the shared cut-offs in `src/place_rule.rs`.
A pair is shown when its rule result is -0.25 or more
(`PLACE_RULE_SHOW_CUTOFF` in `src/place_rule.rs`),
or when both texts are equal.
The first line says how many places the change touches,
how many pairs were found and what the run cost,
so a check that finds nothing still says so.
Pairs follow,
highest score first.
Each pair carries a short identifier made as the identifier of a report group with those two places,
the score,
and for each place two lines,
the touched place first:
a line with `path:line` and the place's innermost heading,
and an indented line with the statement the other place repeats most clearly,
quoted and cut as `report` cuts text.
The line number is that of the paragraph the statement stands in.
A pair whose two places are both touched stands there once.
`--json` prints the first line and each pair as one JSON line,
and gives each place its `path`,
`line`,
`titles`,
`statement` and whole `text`.

Dismissals live in the same `duplicate-prose.ignore.txt` as the report's.
A pair is hidden when its identifier is dismissed,
and also when a dismissed report group holds both of its places.
`report` does not name a dismissal as unmatched when the identifier belongs to a pair `check` would show,
even when the report's own cut-off does not show that pair.

With `--estimate` the command prints how many places are touched,
how many texts have no vector and what they would cost at most,
and the three steps of the method named as `score --estimate` names them,
with their pair counts,
tokens and US dollars,
without a key and without writing anything.
`--threads` and `--requests-at-once` take the same defaults as `score`.

## Report

`duplicate-prose report` prints groups of places that say the same thing.
It lists the places as they are now and looks their texts up in the stored scores,
so it needs no key,
asks Voyage nothing and searches nothing again.
What `duplicate-prose score` has not compared yet is counted in the second line,
and the rest is shown:
in a repository that several people edit there is nearly always a new paragraph without a score.
It never changes a file and exits with success however many groups it finds.

The deciding score is the people-facing score of the rule result in step 6:
`1 / (1 + e^-result)`.
A pair is reported from the shared cut-off up
(`PLACE_RULE_SHOW_CUTOFF` in `src/place_rule.rs`,
where result `-0.25` stands for score about `0.4378`);
`--from` takes a score between `0` and `1` as the report prints it
and changes the cut-off for one run.
Two places with the same text in different files are reported with score `1` without asking Voyage.
A place joins a group only when its pairs with at least half of the places already in the group are reported ones,
so a chain of neighbouring pairs cannot chain unrelated places into one group.
A pair whose places do not come into one group this way gets a group of its own,
so a place can stand in several groups and no pair is lost.
A group keeps its highest pair score.
Groups are ordered by their highest score plus a small bonus per folder step
(`FOLDER_DISTANCE_BONUS` in `src/report_settings.rs`),
so between groups with nearly the same score the one whose files lie further apart comes first.

A group ends in one of three ways:

- One text stays and the other files link to it.
- One source file holds the text,
  and a `concat` rule in `file-enforcer.config.jsonc` writes it into every file that needs it.
  Those files then count as generated and are skipped,
  while the source is still compared.
- The repeat is deliberate and a person dismisses it.

Where a link takes the place of a text,
somebody who does not follow it still learns what the thing does,
when it acts and what to type.
The link replaces reasons,
edge cases,
internals and measurements,
never a step a person follows.

A person dismisses a group in `duplicate-prose.ignore.txt` at the repository root,
one identifier per line,
with `#` before the reason:

```text
duplicate-prose.ignore.txt
0123456789ab # this pair is deliberate
```

A dismissal without a reason is an error,
because a bare identifier tells the next reader nothing.
The identifier is twelve hexadecimal digits hashed from the group's paths and texts
(`GROUP_ID_HEX_DIGITS` in `src/report_settings.rs`);
moving a place within its file keeps it dismissed,
while changing its text or path brings the group back.
The identifier does not include the shown statement,
so changing only which statement a place shows keeps the group dismissed.
Dismissed identifiers that match no group any more are named so the file can be cleaned.

Optional path arguments,
a file or a folder or several of either,
limit the report to groups with a place in one of those paths.
A path outside the checkout or missing stops the run with an error naming it.

The second line counts places and pairs whose answers of any of the three scoring steps are missing,
and says `places` for them.
For people the report prints a first line with the group,
place and file counts and the dismissed group count,
then each visible group's identifier and score,
and for each place one line with `path:line` and its innermost heading,
where the line is that of the paragraph the shown statement stands in.
A second indented line quotes that place's statement that another place of the group repeats most clearly,
at most 300 characters
(`REPORT_PASSAGE_TEXT_CHARS` in `src/report_settings.rs`).
A place with exactly the text of one printed before it prints `the same text as` with that earlier `path:line` instead.
By default it prints the twenty highest groups
(`DEFAULT_REPORT_LIMIT` in `src/report_settings.rs`)
and then one line saying how many groups remain and how to see them with `--all` or `--limit <n>`.
`--json` prints the same summary and groups as JSON lines:
summary lines say `places` and `placesNotScored`,
and each place has `path`,
`line`,
`titles`,
`statement` and the whole `text`.
When groups remain,
its last line gives the remaining count and options.
The summary counts the visible groups in the report scope,
places and distinct files,
and the dismissed count says how many selected groups were left out by the dismissal file.

## Limits, prices and retries

The model price table is `MODEL_PRICES` in `src/voyage_api.rs`,
all from `https://docs.voyageai.com/docs/pricing`,
read on 2026-12-26:

- `voyage-4-large`:
  0.12 US dollars per million tokens.
- `rerank-3-lite`:
  0.02 US dollars per million tokens.
- `rerank-2.5`:
  0.05 US dollars per million tokens.
- A model without a price row stops with an error naming the model.

Voyage's limits for one `voyage-4-large` request are 1000 texts and 120000 tokens
(`https://docs.voyageai.com/docs/embeddings`,
read on 2026-12-26).
Requests are batched under both limits,
and a refusal as too large is sent again in two halves.
A single text that is refused is asked once more in the shortened form,
and stops the run with its path and line when even that is refused.

Voyage's limits for one rerank request are 1000 documents and 600000 tokens,
counted as query tokens times documents plus the tokens of all documents,
and 8000 tokens for the query
(`https://docs.voyageai.com/docs/reranker`,
read on 2026-12-26).
Rerank requests are split under both limits,
and a too-large refusal splits the documents in two halves.

A 5xx answer is retried up to five attempts with waits that start at 200 ms and double.
A 429 only slows the run:
the tool waits as long as the answer asks,
or 200 ms doubling up to 15 seconds,
and gives up after five minutes of waiting for one request
(`RATE_LIMIT_PATIENCE` in `src/voyage_refusals.rs`),
because Voyage counts its limits per minute
(`https://docs.voyageai.com/docs/rate-limits`,
read on 2026-12-26).
A connection refused,
reset or timed out is retried with the same attempts and waits.
Other refusals stop with the HTTP status and what to do.
When Voyage answers 401 or 403,
the message gives the status and leaves the answer text out.

For tests and a stand-in server:

- `DUPLICATE_PROSE_VOYAGE_ENDPOINT` overrides the default embeddings address.
- `DUPLICATE_PROSE_VOYAGE_RERANK_ENDPOINT` overrides the default rerank address.

Unset,
the real Voyage addresses are used.
`ureq` 3.6 uses the features `rustls` and `platform-verifier` with `RootCerts::PlatformVerifier`,
so `secret`'s `SSL_CERT_FILE` certificate and `HTTPS_PROXY` are used.

## Test

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/duplicate-prose/cli:test
```

The command tests cover every named Markdown block kind,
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

The embedding and scoring steps are tested against a loopback server the tests start.
That server is a stand-in built from Voyage's documented request and answer shape and error-code descriptions,
not from a recorded Voyage answer.
The embedding tests cover:

- a stored text is not sent again,
  and request rows record time,
  model,
  text count,
  tokens and dollars;
- two places with the same text are sent once;
- the process ended between two answers keeps the first answer and resumes with the rest;
- an answer with a wrong count or width is refused and stores nothing;
- a 401 prints the status without the key or the answer text;
- a missing key names both ways to start the tool;
- a 429 is retried after the first wait,
  measured against the named wait constant;
- waits after a rate limit outlast a minute and end after five;
- a lost connection is retried like a 5xx;
- a too-large refusal is split into halves;
- `--estimate` prints the missing count and cost without a key or database;
- a database made by a newer schema version is refused and left unchanged;
- the per-place hash and token estimate grow linearly with the text count.

The scoring tests cover:

- both directions are asked and each step uses its named cut-off on the higher score;
- a stored score is not asked again after a file moves;
- a changed text is asked again;
- the same file and a configured never-compared pair are left out;
- equal texts cost no request and leave score 1 for both `once` models;
- only pairs from 0.62 up reach `rerank-2.5` with the `once` instruction,
  and only pairs from 0.54 up reach the statement step;
- each statement is asked against the whole other place and stored by both hashes;
- one statement asks all its other places in one request;
- the process ended in the middle keeps its committed answers and resumes the rest,
  including during the statement step;
- scores returned in another order are stored by document index;
- the cost of both models is recorded with their own prices;
- a text without a vector is embedded by the same run,
  and an estimate says what that would cost;
- a version 1 or 2 database is upgraded in place and keeps its vectors and cost rows,
  while old score rows are left out;
- a version 3 database stores each score key once with no second index;
- a process killed in the middle of the upgrade leaves the older database whole;
- an older database opened read-only finds no scores and nothing fails;
- `--estimate` prints both models' estimates without a key or a schema change;
- a linked worktree finds the database of its main checkout;
- a file edited or deleted during the run does not stop it;
- a place longer than Voyage reads of a query is shortened and stops nothing;
- a stored vector takes fewer than twice its width in database bytes;
- grouping directions into requests grows linearly with the direction count.

The check tests cover:

- a new place repeating another file is embedded and shown with score 1;
- an edited,
  a copied,
  a moved,
  an untouched and a renamed place,
  with committed and uncommitted edits;
- the shared place rule cut-offs at every step,
  the second model's candidate filter,
  and the shown statement and paragraph line of each place;
- a second run that asks nothing and the stored cost rows;
- a dismissed pair,
  a pair inside a dismissed report group,
  and `report` keeping quiet about a dismissal only `check` uses;
- a change without places;
- `--estimate` without a key or database write;
- a check waiting for another process writing the database.

The report tests cover:

- three places joined through one middle place form one group;
- a chain of neighbouring pairs does not become one group of four,
  and its last pair still gets a group;
- paths limit the report to groups with a place in them;
- the default twenty-group limit,
  the more line,
  `--all` and `--limit`;
- two groups with nearly the same score put the far-apart files first;
- a dismissed group stays hidden,
  stays hidden after lines are added in front of its place,
  and returns after its text or a path changes;
- a dismissal without a reason fails,
  and a dismissal matching no group is named;
- places and pairs without an answer of any of the three steps are counted and the rest is shown;
- grouping time and one-pass statement score reading grow linearly with their inputs;
- a text that stands in several files is printed once,
  and its other places name the first one;
- each place shows its innermost heading,
  the chosen statement and the paragraph line the statement stands in,
  in plain text and JSON,
  and changing only the shown statement keeps the group identifier;
- the shared cut-off as the default `--from`,
  and `--from` refusing scores outside `0` to `1`;
- equal texts in different files are reported;
- plain text cuts long non-ASCII text without breaking a character,
  and `--json` keeps whole texts and whole statements.

## Build and record

```sh
# Monochromatic/
pants --no-pantsd export-codegen //package/duplicate-prose/cli:build
node package/terminal-recording/recorder/dist/final/node/cli.mjs replay package/duplicate-prose/cli
```

The second command plays the README's recordings again and says whether the program still prints the same.
A release is started with `pants --no-pantsd run //package/duplicate-prose/cli:release`,
as [the release guide](../../crate-release/cli/README.md) says.
