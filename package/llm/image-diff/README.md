# @monochromatic-dev/llm-image-diff

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Perceptual image difference comparison using multimodal embeddings
from [Voyage AI][voyage] and [Google Gemini][gemini].

## What it does

These recordings use sample images,
invented keys and a labelled local stand-in service,
so no request leaves the machine and no paid API is called.
Before each recording's first prompt,
the scenario's `.bashrc` sample writes three small invented PNG images:
`before.png`,
`after.png` and `photo.png`.
It makes fresh placeholder API keys with `openssl rand`,
starts the stand-in service on loopback,
and routes the Voyage and Gemini hosts to it.
The stand-in answers with sample embeddings and a sample description,
and says `stand-in` in its description and log line.
No key appears in a cast or a picture.
Each recording writes the command output to `result.json` and shows that file afterwards,
so the logger notice does not mix with the JSON.

`before.png` is an 8 by 8 pale blue square,
`after.png` adds a red bar along the top of that square,
and `photo.png` is a pale green square.
Compare the first two through all providers:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/image-diff/asset/readme/compare-two-images-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/compare-two-images-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/compare-two-images-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/compare-two-images-in-zsh-still-light.svg">
<img src="asset/readme/compare-two-images-in-zsh-animated-light.svg" width="1024" alt="image-diff compares two small PNG images through Voyage and Gemini against a local stand-in service and prints similarity, distance, embedding dimensions and a sample description.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/image-diff/asset/readme/compare-two-images-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/compare-two-images-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/compare-two-images-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/compare-two-images-in-bash-still-light.svg">
<img src="asset/readme/compare-two-images-in-bash-animated-light.svg" width="1024" alt="In bash: image-diff compares two small PNG images through Voyage and Gemini against a local stand-in service and prints similarity, distance, embedding dimensions and a sample description.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/image-diff/asset/readme/compare-two-images-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/compare-two-images-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/compare-two-images-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/compare-two-images-in-fish-still-light.svg">
<img src="asset/readme/compare-two-images-in-fish-animated-light.svg" width="1024" alt="In fish: image-diff compares two small PNG images through Voyage and Gemini against a local stand-in service and prints similarity, distance, embedding dimensions and a sample description.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/image-diff/asset/readme/compare-two-images-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/compare-two-images-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/compare-two-images-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/compare-two-images-in-pwsh-still-light.svg">
<img src="asset/readme/compare-two-images-in-pwsh-animated-light.svg" width="1024" alt="In PowerShell: image-diff compares two small PNG images through Voyage and Gemini against a local stand-in service and prints similarity, distance, embedding dimensions and a sample description.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

The stand-in returns unit vectors with a similarity of `0.92` for both providers:
Voyage with 1024 dimensions and Gemini with 3072.
Its answer line in the embed recording comes from the stand-in's own log.

Embed the pale green image with one provider:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/image-diff/asset/readme/embed-an-image-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/embed-an-image-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/embed-an-image-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/embed-an-image-in-zsh-still-light.svg">
<img src="asset/readme/embed-an-image-in-zsh-animated-light.svg" width="1024" alt="image-diff embeds one small PNG image through Voyage against a local stand-in service, showing its dimensions and usage, then prints the stand-in answer line.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/image-diff/asset/readme/embed-an-image-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/embed-an-image-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/embed-an-image-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/embed-an-image-in-bash-still-light.svg">
<img src="asset/readme/embed-an-image-in-bash-animated-light.svg" width="1024" alt="In bash: image-diff embeds one small PNG image through Voyage against a local stand-in service, showing its dimensions and usage, then prints the stand-in answer line.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/image-diff/asset/readme/embed-an-image-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/embed-an-image-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/embed-an-image-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/embed-an-image-in-fish-still-light.svg">
<img src="asset/readme/embed-an-image-in-fish-animated-light.svg" width="1024" alt="In fish: image-diff embeds one small PNG image through Voyage against a local stand-in service, showing its dimensions and usage, then prints the stand-in answer line.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/llm/image-diff/asset/readme/embed-an-image-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/embed-an-image-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/embed-an-image-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/embed-an-image-in-pwsh-still-light.svg">
<img src="asset/readme/embed-an-image-in-pwsh-animated-light.svg" width="1024" alt="In PowerShell: image-diff embeds one small PNG image through Voyage against a local stand-in service, showing its dimensions and usage, then prints the stand-in answer line.">
</picture>
</a>

</details>

The recording shows the first eight lines of `result.json` with `sed`,
leaving the 1024-number embedding vector out of the cast.

## How it works

Images are converted to high-dimensional embedding vectors via multimodal embedding APIs.
Perceptual similarity is measured using cosine similarity (dot product for unit-normalized vectors).
A similarity score near 1 means the images are perceptually identical;
a score near 0 means they share little visual content.

By default,
all available providers are called concurrently with their latest models,
giving you results from multiple perspectives.

## Setup

Set API keys in `.env.local`:

```text
IMAGE_DIFF_VOYAGE_API_KEY=pa-...
IMAGE_DIFF_GEMINI_API_KEY=AIza...
```

Or pass them directly via config:

```ts
import { compare, } from '@monochromatic-dev/llm-image-diff';

const result = await compare({
  imageA: { path: './before.png', },
  imageB: { path: './after.png', },
  config: { provider: 'gemini', apiKey: 'AIza...', },
},);
```

## Tests

Unit tests cover the client and CLI without network calls:

```sh
pants --no-pantsd export-codegen //package/llm/image-diff:test.unit
```

The live provider tests call the paid Voyage and Gemini embedding APIs and need
`IMAGE_DIFF_VOYAGE_API_KEY` and `IMAGE_DIFF_GEMINI_API_KEY`:

```sh
pants --no-pantsd export-codegen //package/llm/image-diff:test.live
```

A maintainer holding both API keys runs this suite by hand before a change to the
provider clients or their request shapes lands,
and when a provider announces a new API version;
no push check runs it,
because every run spends money;
the push check `expensive-unit-tests` of `package/monorepo-task/core-exec` leaves it out for that reason.

## Usage

### Compare using all providers (default)

```ts
import { compareAll, } from '@monochromatic-dev/llm-image-diff';

const results = await compareAll({
  imageA: { path: './before.png', },
  imageB: { path: './after.png', },
},);
for (const { provider, result, } of results)
  console.log(`${provider}: similarity=${result.similarity}`,);
```

### Compare using a specific provider

```ts
import { compare, } from '@monochromatic-dev/llm-image-diff';

const result = await compare({
  imageA: { path: './before.png', },
  imageB: { path: './after.png', },
  config: { provider: 'gemini', },
},);
console.log(`Similarity: ${result.similarity}`,);
```

### Embed a single image (all providers)

```ts
import { embedAll, } from '@monochromatic-dev/llm-image-diff';

const results = await embedAll({ path: './photo.png', },);
for (const { provider, result, } of results)
  console.log(`${provider}: ${result.embedding.length} dimensions`,);
```

### Batch embed multiple images

```ts
import { embedBatch, } from '@monochromatic-dev/llm-image-diff';

const { embeddings, } = await embedBatch({
  inputs: [{ path: './a.png', }, { path: './b.png', },],
  config: { provider: 'voyage', },
},);
```

### Supported input formats

- File path:
   `{ path: './photo.png' }`:
   reads from disk,
   infers format from extension
- URL:
   `{ url: 'https://...' }`:
   passed directly to Voyage;
   fetched and base64-encoded for Gemini
- Base64:
   `{ base64: 'data:image/png;base64,...' }`:
   pre-encoded data URI
- Buffer:
   `{ buffer: arrayBuffer, format: 'png' }`:
   raw bytes with explicit format

### Similarity utilities

```ts
import {
  cosineSimilarity,
  dotProduct,
} from '@monochromatic-dev/llm-image-diff';

// For unit-normalized embeddings (Voyage, Gemini at 3072 dims), dotProduct === cosineSimilarity
const sim = dotProduct({ a: embeddingA, b: embeddingB, },);

// For arbitrary vectors, use cosineSimilarity which normalizes first
const sim2 = cosineSimilarity({ a: vectorA, b: vectorB, },);
```

## CLI

```sh
# Compare using all providers (default)
image-diff compare before.png after.png

# Compare with a specific provider
image-diff compare --provider gemini before.png after.png

# Embed a single image (all providers)
image-diff embed photo.png

# Embed with a specific provider and model
image-diff embed --provider voyage --model voyage-multimodal-3.5 photo.png
```

## Providers and models

### Voyage AI

- `voyage-multimodal-3.5` (default):
   latest,
   highest quality
- `voyage-multimodal-3`:
   previous generation

### Google Gemini

- `gemini-embedding-2-preview` (default):
   multimodal embedding with 3072 dimensions

[voyage]: https://docs.voyageai.com/docs/multimodal-embeddings
[gemini]: https://ai.google.dev/gemini-api/docs/embeddings
