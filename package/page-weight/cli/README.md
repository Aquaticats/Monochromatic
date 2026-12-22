# @monochromatic-dev/page-weight-cli

Per-page transfer-size audit for a built static site.

## What it does

Give it the output folder of a built static site:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/weigh-built-site.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/weigh-built-site-still-light.svg">
<img src="asset/readme/weigh-built-site-animated-light.svg" width="1124" height="530" alt="Terminal recording: page-weight weighs an invented built site, prints a warning for each missing zst companion, and then reports index.html at 819 B with 4 assets and about.html at 222 B with 1 asset.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

**Known issue**:
every file without a `.zst` companion logs a `[page-weight] file readability probe failed` warning to stderr;
the raw size is still used when no companion exists,
so the warnings are noise
([issue 7200](https://github.com/Aquaticats/Monochromatic/issues/7200)).

A referenced asset that is not on disk is listed after the summary,
and the command exits with code `2`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/unresolved-reference.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/unresolved-reference-still-light.svg">
<img src="asset/readme/unresolved-reference-animated-light.svg" width="1124" height="530" alt="Terminal recording: page-weight reports index.html at 217 B with 2 assets, prints one unresolved reference for the missing img/hero.png, and prints exit=2 from echo after the command.">
</picture>
</a>

**Known issues**:
the same `.zst` readability probe warning appears here too
([issue 7200](https://github.com/Aquaticats/Monochromatic/issues/7200)),
and the unresolved reference list prints the absolute filesystem path and
claims dead links or external while external links are skipped
([issue 7205](https://github.com/Aquaticats/Monochromatic/issues/7205)).

For each `.html` file under the given dist directory,
sums the wire transfer size of the HTML itself plus every asset a browser would fetch to render it,
then reports the distribution:
`min`,
`max`,
`mean`,
`median`.

The script has no knowledge of any particular site;
it treats the dist directory as a black box of HTML and adjacent assets.

## Wire size rule

For each counted file,
the script reports the size of the `.zst` companion when one exists alongside it on disk,
otherwise the raw size.
This matches file servers that serve precompressed variants when the client advertises `Accept-Encoding: zstd`.

Give every file a `.zst` companion and only the companion sizes are counted:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/precompressed-site.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/precompressed-site-still-light.svg">
<img src="asset/readme/precompressed-site-animated-light.svg" width="824" height="288" alt="Terminal recording: page-weight weighs an invented built site whose files all have shorter zst companions and reports index.html at 118 B with 4 assets.">
</picture>
</a>

The `.zst` companions in the sample site are invented short files that stand in for precompressed output,
because the command reads only their size.

## Asset discovery

- **HTML**:
   `<link href>` when its `rel` loads a resource for the page
   (`stylesheet`,
   `icon`,
   `shortcut` icon,
   `apple-touch-icon`,
   `mask-icon`,
   `manifest`,
   `preload`,
   `modulepreload`;
   navigation relations such as `canonical`,
   `alternate`,
   `author`,
   `license` and `shortlink` are
   skipped),
   `<script src>`,
   `<img src/srcset>`,
   `<iframe src>`,
   `<embed src>`,
   `<object data>`,
   `<audio src>`,
   `<video src>`,
   `<video poster>`,
   `<use href>` / `<use xlink:href>`
- **`<picture>` / `<video>` / `<audio>`**:
   a `<video>` or `<audio>` element's own `src` wins over its `<source>`
   children;
   otherwise the first `<source>` whose `media` is absent or `all`/`screen`
   and whose `type` is absent or a browser-renderable media type is picked,
   and the `<picture>` `<img>` child or element `src` is the fallback;
   a `<video>` also contributes its `poster`,
   and a `<video>` or `<audio>` contributes every `<track>` whose `default`
   attribute enables a `subtitles` (the absent kind),
   `captions` or `descriptions` track
   (a track without `default`,
   and a metadata track,
   is not fetched while the page renders)
- **`<img srcset>` and `<source srcset>`**:
   first candidate URL
- **`<base href>`**:
   the first `<base href>` sets the directory the page's relative references
   resolve against;
   an external base keeps only root-absolute references
- **CSS**:
   `url(...)` references in linked stylesheets **and** inline `<style>` blocks,
  with `@import` chains followed recursively

Media conditions other than `all` and `screen` are not evaluated,
and a `<source>` `type` is checked against a fixed list of browser-renderable media
types,
so a conditional source is skipped in favour of the first unconditional
source or the element's fallback.

The HTML parser converts its tree recursively and can overflow the stack on a
very deeply nested document before the asset walker runs.

## Skipped

External URLs (`http://`,
`https://`,
`//cdn...`,
`data:...`) and fragment-only references (`#id`) do not contribute to transfer weight and are omitted.

## Usage

```sh
node package/page-weight/cli/src/index.ts path/to/dist
```

The script accepts any dist directory:
use it against any SSG output,
not just this repo's.
The recordings run the built `page-weight` command,
which `pants --no-pantsd export-codegen //package/page-weight/cli:build` writes to `dist/final/node/index.mjs`.

## Output

```text
page        bytes  assets
index.html  819 B       4
about.html  222 B       1

pages:  2
min:    222 B
max:    819 B
mean:   521 B
median: 521 B
```

When references can't be resolved to a file under the dist root,
a warning list is printed to stderr and the process exits with code `2`
so the Pants target and CI can flag broken builds.

## Exit codes

- `0`:
   summary printed,
   every referenced asset resolved
- `1`:
   bad arguments (no dist directory,
   or no HTML files under it)
- `2`:
   summary printed,
   one or more referenced assets could not be resolved
