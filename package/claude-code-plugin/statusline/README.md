# statusline

Claude Code status line package showing model name,
effort level,
context window token usage,
API rate limit warnings,
and a context-aware activity word.

## What it displays

Model info appears first,
followed by a token counter,
rate limit indicators when approaching limits,
and an activity word extracted from conversation context.

**Normal usage** (rate limits comfortable):

```text
Opus     51,045/1,000,000    Refactoring
```

**Approaching a limit** (session window at 72% used,
28% remaining):

```text
Opus     51,045/1,000,000    28% left (1h23m)    Refactoring
```

**Both tiers constrained**:

```text
Opus     51,045/1,000,000    28% left (1h23m) · 12% left (3d2h)    Compiling
```

**Projected to exceed** (60% used in the first 2h of a 5h window;
remaining looks fine but burn rate extrapolates to 150%):

```text
Opus     51,045/1,000,000    40% left →150% (3h)    Refactoring
```

The `→150%` marker shows the extrapolated end-of-window usage.
The segment renders in red whenever projection exceeds 100%,
even if remaining capacity is above the normal 50% threshold.

The token counter is 7 characters wide (`TTT,OOO` format) under 1,000,000 tokens,
so the display does not shift there;
from 1,000,000 tokens up the thousands group grows past `TTT` and the counter widens with it.

## Activity word

Replaces Claude Code's built-in spinner verbs,
which pick random words from a flat list with no relation to what Claude is actually doing
([anthropics/claude-code#33057](https://github.com/anthropics/claude-code/issues/33057)).

The statusline extracts a gerund from the newest assistant prose and thinking summaries
at the end of the session transcript instead.
Since Claude's prose naturally contains gerunds that describe its current activity
("Let me search for...",
"I'll try refactoring..."),
the displayed word reflects what Claude was most recently talking about.

### How it works

1. The statusline JSON payload includes `transcript_path`
2. `openAsBlob` reads only the final 64KB of the transcript (no full-file load)
3. The tail is split into lines;
    the first line is dropped when the read began mid-file,
    because it is cut off
4. Lines are visited newest first;
    only lines containing `"type":"assistant"` are passed to `JSON.parse`,
    so only a handful of entries are ever parsed
5. Only `text` and `thinking` content blocks of assistant entries are scanned
    (the thinking signature is not);
    tool calls,
    tool results,
    attachments,
    and user entries are ignored
6. A single-pass scanner reports every word that ends in `-ing` between word boundaries,
    including hyphenated compounds such as `type-checking`
7. A noise filter removes the non-activity words of `src/non-activity-words.ts`,
    which come in two kinds:
    - Words that name a thing or a quality,
      such as "evening" and "existing".
      They also remove a hyphenated compound they end,
      such as `commit-ceiling` and `pre-existing`
    - Verbs too vague to show by themselves,
      such as "running".
      A compound they end still shows,
      such as `re-running`
8. The last surviving match of the newest entry that has one is capitalized and displayed
9. When no gerund is found,
    the word from an earlier render of the same session is shown instead;
    see Memory below
10. Shows no activity word when the session has never produced a gerund or the transcript is unavailable

### Memory

The statusline command is a new process on every render,
so the last word is kept on disk:
`~/.claude/statusline-activity/<session id>.txt`,
where the session id is the transcript file name without `.jsonl`.
A freshly extracted word replaces the stored one,
and the file is only written when the word changed.
A stored file that is not exactly one word the extractor could produce is ignored,
and an unwritable directory never blocks rendering.
Files are tiny and are not pruned.
When `HOME` is unset or empty,
no memory is read or written at all:
the render returns the word taken from the transcript and creates no state directory in the working directory.

### Noise filter categories

Both kinds are typed by hand,
and the things also take in the nouns of `src/wordnet-nouns.json`.

- **Phase-implying**:
   "beginning",
   "completing",
   "finishing",
   "stopping";
  sound wrong at arbitrary points in processing
- **Too generic**:
   "asking",
   "doing",
   "getting",
   "making",
   "working";
  uninformative as status words
- **Pronouns/determiners**:
   "something",
   "nothing",
   "anything",
   "everything"
- **Prepositions/conjunctions**:
   "according",
   "during",
   "including",
   "regarding"
- **Adjectives**:
   "interesting",
   "existing",
   "surprising",
   "confusing"
- **Not gerunds**:
   "string",
   "king",
   "ring",
   "spring";
   root contains "-ing"
- **Common filler verbs**:
   "being",
   "needing",
   "using",
   "thinking"

### Where the WordNet words come from

`src/wordnet-nouns.json` lists words that end in "-ing" and are mostly nouns.
[WordNet](https://wordnet.princeton.edu/) records how often each meaning of a word was used in texts tagged by hand,
and `src/generate-wordnet-nouns.ts` lists a word when its uses as a noun outnumber those of the verb behind it:

- "evening":
   38 uses as a noun,
   none of the verb "even",
   so it is listed
- "building":
   52 uses as a noun,
   139 of the verb "build",
   so it stays an activity
- "refactoring":
   not in WordNet,
   so it stays an activity

Uses as an adjective count only when WordNet knows no verb behind the word ("upcoming").

WordNet is neither a dependency nor imported by the status line,
and the words take under 2 KB in the built file.
The list needs regenerating only when the rule changes.
The npm package `wordnet-db` carries WordNet 3.1,
with the one file the generator reads:

```bash
# in an empty folder
npm pack wordnet-db@3.1.14
tar --extract --file wordnet-db-3.1.14.tgz
realpath package/dict/index.sense

# in this repository, with the path the last command printed
pants --no-pantsd export-codegen //package/claude-code-plugin/statusline:generate.wordnet-nouns <path>
```

### Exceptions to WordNet

The rule looks at words without their sentence,
so some are corrected by hand.
The generated list itself is never edited:

- A word WordNet counts as a noun although it is an activity,
  such as "hunting",
  goes in `ACTIVITIES_COUNTED_AS_NOUNS` in `src/generate-wordnet-nouns.ts`;
  then regenerate the list
- A thing or quality that still shows,
  such as "wording" or "Syncthing",
  goes in `NEVER_ACTIVITY_WORDS` in `src/non-activity-words.ts`

The first exceptions come from every session transcript on one machine.
Each word was judged by the words around it:
"hunting for the cause" is an activity,
"the wording" is a thing.
"Troubleshooting" stays although it is mostly "the troubleshooting doc" there,
because it is also what a session is often doing.

### Required settings

Disable the built-in spinner verbs and tips so they don't compete with the statusline word:

```json
{
  "spinnerVerbs": { "mode": "replace", "verbs": [""] },
  "spinnerTipsEnabled": false
}
```

Thinking summaries only reach the transcript when Claude Code asks the API for them:

```json
{
  "showThinkingSummaries": true
}
```

Claude Code's settings schema describes this key as a request for "API-side thinking summaries",
shown in the conversation and in the transcript view.
With it on,
assistant entries carry `"thinkingDisplay": "summarized"`
and each `thinking` block's `thinking` field holds the summary text.
With it off,
entries carry `"thinkingDisplay": "omitted"`
and that field is empty,
so only `text` blocks supply the word.
A survey of the transcripts on one machine,
written by Claude Code 2.1.296 to 2.1.328,
found every `omitted` block empty
and all but a handful of `summarized` blocks filled.
Entries marked `updates` also occur,
some filled and some empty;
their text is scanned the same way.

### Limitations

- Only the final 64KB is read.
  When the newest assistant text sits behind more than that
   (for example a very large tool result),
   it is not seen and the remembered word is shown.
- The word reflects the most recent gerund in assistant prose and thinking summaries,
  which may lag behind the current activity by one or more tool calls.
- At the start of a session (empty transcript),
   no activity word is shown.

## Model name

The model family name (Opus,
Sonnet,
Haiku) is shown first,
before the context counter,
rate limit indicators and activity word.
Version and context size are stripped when they match the current defaults:

- **Opus**:
   latest 4.8,
   default 1M context
- **Sonnet**:
   latest 4.6,
   default 200K context
- **Haiku**:
   latest 4.5,
   default 200K context

Non-default values are kept:
Sonnet with 1M context shows `Sonnet (1M)`,
an older model shows `Opus 4.5`.

## Effort level

When the effort level is below "high" (the default),
a yellow symbol appears after the model name:

- **low**:
   `Opus ○`
- **medium**:
   `Opus ◐`
- **high**:
   no indicator (default,
   nothing extra shown)
- **max**:
   `Opus ◉`

The symbols match Claude Code's built-in effort indicators.

The effort level is read from `~/.claude/settings.json` (`effortLevel` field)
because the statusline JSON payload does not include it yet
([anthropics/claude-code#40261](https://github.com/anthropics/claude-code/issues/40261)).
Changes made via `/effort` or `/fast` that write to settings are picked up on the next statusline refresh.
In-session toggles that skip the settings file will not be reflected.

## Rate limit indicators

Rate limit warnings use a "remaining + time-to-reset" framing.
Instead of "72% used,
resets at 4pm,
" the status line shows "28% left (1h23m).
" This answers the natural question:
"How much can I do before it refills?
"

Indicators appear when either condition holds:

- Remaining capacity drops to 50% or below,
   **or**
- Current burn rate,
   extrapolated to the window reset,
   exceeds 100%.

When everything is comfortable and burn rate is sustainable,
nothing extra is shown;
no news is good news.

### Projection

Each tier's window has a fixed duration (5 hours for `five_hour`,
7 days for `seven_day`).
Elapsed time is recovered from `windowSize - (resets_at - now)`,
burn rate is `used_percentage / elapsed`,
and the projected end-of-window usage is `burn_rate * windowSize`.

When projection exceeds 100%,
the segment renders in red and appends a `→Z%` marker showing the extrapolated total (e.g.,
`40% left →150% (3h)`).
Projection is suppressed until usage reaches 5%,
since extrapolating from a near-zero sample at the start of a window produces unstable estimates.

Two tiers are tracked from the statusline JSON payload:

- **Session** (`rate_limits.five_hour`):
   5-hour rolling window
- **Week** (`rate_limits.seven_day`):
   7-day rolling window

If both tiers are constrained,
both appear separated by a centered dot.
If only one is constrained,
only that one is shown.
Data is only available for Pro/Max subscribers after the first API response in a session.

## Color thresholds

**Context window** (token counter):

- **Default** (no color):
   under 100,000 tokens
- **Yellow**:
   100,000 or more
- **Pink/magenta**:
   200,000 or more
- **White**:
   900,000 or more (near context limit)

**Rate limit remaining**:

- **Green**:
   more than 25% remaining
- **Yellow**:
   10-25% remaining
- **Red**:
   10% or less remaining,
   **or** projection exceeds 100% at any remaining level

## Token calculation

Sums all token types from the current API state:
`input_tokens + cache_creation_input_tokens + cache_read_input_tokens + output_tokens`
from `context_window.current_usage`.
This matches the built-in token counter (`SBH` in Claude Code's source),
which includes output tokens.
Note that `used_percentage` excludes output tokens,
so this count is slightly higher.

The count may briefly differ from the built-in counter during active tool use or subagent work.
The built-in reads usage from the last message in the conversation,
while `context_window.current_usage` comes from the statusline JSON payload.
These data sources can reference different API calls until the next assistant response settles them.

Claude Code debounces statusline script invocations at 300ms.
This is built into Claude Code itself and cannot be configured from the script side.

## Runtime

The package builds a Node CLI at `dist/final/node/statusline.mjs`.
Runtime code uses Node standard-library APIs and workspace packages only,
and has no Bun dependency.

## Diagnostics

Claude Code renders this command's stdout as the status line,
so a diagnostic never goes there:
a read that leaves the display incomplete is reported on stderr through the
tagged logger in `src/diagnostic-logger.ts`.

Those reports are `debug` records,
which the logger emits only when `MONOCHROMATIC_VERBOSE=true` is set for the command,
so an ordinary render writes nothing to stderr.
A degraded render reports the path it could not read and the caught value,
which distinguishes a missing settings file from an unparsable one and names why an activity word is missing.
A stdin payload that is empty or is not a JSON object produces no statusline and exits successfully;
the parse failure is a `debug` record like the other recoverable diagnostics.

The logger uses the console sink alone.
A render is a fresh process,
so the default file sink would create one log file per render for a cause that repeats on every render,
such as a home directory without a settings file.

## Installation

Build the package with `pants --no-pantsd export-codegen //package/claude-code-plugin/statusline:build`,
then add the built command to `~/.claude/settings.json`:

```json
{
  "statusLine": {
    "type": "command",
    "command": "node /path/to/package/claude-code-plugin/statusline/dist/final/node/statusline.mjs"
  },
  "spinnerVerbs": { "mode": "replace", "verbs": [""] },
  "spinnerTipsEnabled": false
}
```

The package also exposes a private workspace bin named `claude-code-statusline`.

### Why this is not a Claude Code plugin

Claude Code plugins cannot contribute a `statusLine`.
The plugins-reference "File locations" table states that a plugin's bundled `settings.json`
supports only the `agent` and `subagentStatusLine` keys;
`statusLine` is user-scope only and must live in `~/.claude/settings.json`.
`subagentStatusLine` is a separate feature (it formats rows in the subagent panel)
and is not a substitute for the main status line.
That is why this directory has no `.claude-plugin/plugin.json`
and is not listed in the repo's `marketplace.json`.

## WordNet licence

`src/wordnet-nouns.json` is derived from WordNet,
whose licence asks for this notice on every copy:

```text
This software and database is being provided to you, the LICENSEE, by
Princeton University under the following license.  By obtaining, using
and/or copying this software and database, you agree that you have
read, understood, and will comply with these terms and conditions.:

Permission to use, copy, modify and distribute this software and
database and its documentation for any purpose and without fee or
royalty is hereby granted, provided that you agree to comply with
the following copyright notice and statements, including the disclaimer,
and that the same appear on ALL copies of the software, database and
documentation, including modifications that you make for internal
use or for distribution.

WordNet 3.1 Copyright 2011 by Princeton University.  All rights reserved.

THIS SOFTWARE AND DATABASE IS PROVIDED "AS IS" AND PRINCETON
UNIVERSITY MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, PRINCETON
UNIVERSITY MAKES NO REPRESENTATIONS OR WARRANTIES OF MERCHANT-
ABILITY OR FITNESS FOR ANY PARTICULAR PURPOSE OR THAT THE USE
OF THE LICENSED SOFTWARE, DATABASE OR DOCUMENTATION WILL NOT
INFRINGE ANY THIRD PARTY PATENTS, COPYRIGHTS, TRADEMARKS OR
OTHER RIGHTS.

The name of Princeton University or Princeton may not be used in
advertising or publicity pertaining to distribution of the software
and/or database.  Title to copyright in this software, database and
any associated documentation shall at all times remain with
Princeton University and LICENSEE agrees to preserve same.
```
