# @monochromatic-dev/llm-token-count

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Token counting for Claude models using the Anthropic API.

Wraps the Anthropic `messages.countTokens` endpoint into a minimal library
with file-reading conveniences and an optique-based CLI.

**No inference costs.
** This uses the dedicated token counting endpoint (`POST /v1/messages/count_tokens`),
not the messages endpoint.
Content is never sent to a model for generation:
the API only runs the tokenizer and returns a count.
The `model` parameter is required by the API to select the correct tokenizer,
but all current Claude models share the same tokenizer so the choice has no effect on the result.

## What it does

The recordings use invented file names and token counts.
Before the first prompt of each recording,
the scenario's `.bashrc` sample makes a throwaway API key
and starts a local stand-in for the Anthropic token counting API on loopback,
which answers only the two sample files and prints its listening line.

Count the tokens in one file after `cat` shows it:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/token-count/asset/readme/count-tokens-in-a-file.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/count-tokens-in-a-file-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/count-tokens-in-a-file-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/count-tokens-in-a-file-still-light.svg">
<img src="asset/readme/count-tokens-in-a-file-animated-light.svg" width="1024" height="266" alt="Terminal recording: token-count shows CLAUDE.md and counts its tokens as 42 through a local stand-in for the Anthropic token counting API.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

**Known issue**:
the line that starts with `logger file sink:` is an internal notice seen in both recordings.
It appears at each start in a folder with no `node_modules` in it or above it,
and nothing is wrong when you see it
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

**Known issue**:
an error,
for example a missing file,
prints thousands of characters of minified source before its message
([issue 7225](https://github.com/Aquaticats/Monochromatic/issues/7225)).

Count several files and pass another model name after `head --lines=4` shows both files:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/token-count/asset/readme/count-tokens-in-several-files.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/count-tokens-in-several-files-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/count-tokens-in-several-files-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/count-tokens-in-several-files-still-light.svg">
<img src="asset/readme/count-tokens-in-several-files-animated-light.svg" width="1024" height="442" alt="Terminal recording: token-count shows CLAUDE.md and README.md, counts 42 and 17 tokens with claude-haiku-4-5 through a local stand-in, and prints a total of 59.">
</picture>
</a>

## Start time

Starting the command loads the whole Anthropic library,
about 10 to 12 times the processor time of an empty Node program on 2026-12-25.
Every count needs it,
so loading it later would only make `--help` faster;
changing it is not planned,
since a command a person starts now and then costs under a second.

## Setup

Set one of the following env vars (checked in priority order),
or pass `apiKey` in config:

1. `TOKEN_COUNT_CLAUDE_API_KEY`
2. `CLAUDE_API_KEY`
3. `ANTHROPIC_API_KEY`

Values from `.env.local.json` reach a program through `env-local-json exec --keys <name> -- <program>`;
the library reads only the environment or `apiKey` config.

## Library usage

### Count tokens in text

```ts
import { countTokens, } from '@monochromatic-dev/llm-token-count';

const result = await countTokens({ content: 'Hello, world!', },);
console.log(result.inputTokens,);
```

### Count tokens in a file

```ts
import { countFileTokens, } from '@monochromatic-dev/llm-token-count';

const result = await countFileTokens({ filePath: './CLAUDE.md', },);
console.log(`${result.filePath}: ${result.inputTokens} tokens`,);
```

### Custom model

```ts
const result = await countTokens({
  content: 'Hello',
  config: { model: 'claude-haiku-4-5', },
},);
```

## CLI

```bash
token-count CLAUDE.md
token-count --model claude-haiku-4-5 file1.md file2.md
```

Output follows `wc`-style formatting (right-aligned count,
path):

```text
    4700 CLAUDE.md
```

Multiple files include a total:

```text
    4700 CLAUDE.md
    1200 README.md
    5900 total
```

## API

### `countTokens({ content, config? })`

Count input tokens for a text string.

- **content**:
   text to tokenize
- **config.
  model**:
   Claude model (default:
   `claude-sonnet-4-6`)
- **config.
  apiKey**:
   Anthropic API key (default:
   env var fallback chain above)

Returns `{ inputTokens, model }`.

### `countFileTokens({ filePath, config? })`

Read a file and count its tokens.

Same config as `countTokens`.
Returns `{ inputTokens, model, filePath }`.

### `DEFAULT_MODEL`

The default model used for tokenization (`claude-sonnet-4-6`).
