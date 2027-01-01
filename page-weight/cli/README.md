# @monochromatic-dev/page-weight-cli

Per-page transfer-size audit for a built static site.

## What it does

Give it the output folder of a built static site:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/weigh-built-site-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/weigh-built-site-in-zsh-still-light.svg">
<img src="asset/readme/weigh-built-site-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: page-weight shows an invented built site&#39;s input files, then reports index.html at 389 B with 3 assets and about.html at 44 B with 1 asset, with a warning for each missing zst companion.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/weigh-built-site-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/weigh-built-site-in-bash-still-light.svg">
<img src="asset/readme/weigh-built-site-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: page-weight shows an invented built site&#39;s input files, then reports index.html at 389 B with 3 assets and about.html at 44 B with 1 asset, with a warning for each missing zst companion.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/weigh-built-site-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/weigh-built-site-in-fish-still-light.svg">
<img src="asset/readme/weigh-built-site-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: page-weight shows an invented built site&#39;s input files, then reports index.html at 389 B with 3 assets and about.html at 44 B with 1 asset, with a warning for each missing zst companion.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/weigh-built-site-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/weigh-built-site-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/weigh-built-site-in-pwsh-still-light.svg">
<img src="asset/readme/weigh-built-site-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: page-weight shows an invented built site&#39;s input files, then reports index.html at 389 B with 3 assets and about.html at 44 B with 1 asset, with a warning for each missing zst companion.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Known issue:
every file without a `.zst` companion logs a `[page-weight] file readability probe failed` warning to stderr;
the raw size is still used when no companion exists,
so the warnings are noise
([issue 7200](https://github.com/Aquaticats/Monochromatic/issues/7200)).

A referenced asset that is not on disk is listed after the summary,
and the command exits with code `2`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/unresolved-reference-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/unresolved-reference-in-zsh-still-light.svg">
<img src="asset/readme/unresolved-reference-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: page-weight shows a one-line page whose hero image is missing, reports index.html at 67 B with 2 assets, lists one unresolved reference, and prints exit=2 after the command.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/unresolved-reference-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/unresolved-reference-in-bash-still-light.svg">
<img src="asset/readme/unresolved-reference-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: page-weight shows a one-line page whose hero image is missing, reports index.html at 67 B with 2 assets, lists one unresolved reference, and prints exit=2 after the command.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/unresolved-reference-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/unresolved-reference-in-fish-still-light.svg">
<img src="asset/readme/unresolved-reference-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: page-weight shows a one-line page whose hero image is missing, reports index.html at 67 B with 2 assets, lists one unresolved reference, and prints exit=2 after the command.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/unresolved-reference-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/unresolved-reference-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/unresolved-reference-in-pwsh-still-light.svg">
<img src="asset/readme/unresolved-reference-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: page-weight shows a one-line page whose hero image is missing, reports index.html at 67 B with 2 assets, lists one unresolved reference, and prints exit=2 after the command.">
</picture>
</a>

</details>

Known issues:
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

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/precompressed-site-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/precompressed-site-in-zsh-still-light.svg">
<img src="asset/readme/precompressed-site-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: page-weight shows an invented built site&#39;s files and their zst companions, counts only the companion sizes, and reports index.html at 82 B with 3 assets.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/precompressed-site-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/precompressed-site-in-bash-still-light.svg">
<img src="asset/readme/precompressed-site-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: page-weight shows an invented built site&#39;s files and their zst companions, counts only the companion sizes, and reports index.html at 82 B with 3 assets.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/precompressed-site-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/precompressed-site-in-fish-still-light.svg">
<img src="asset/readme/precompressed-site-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: page-weight shows an invented built site&#39;s files and their zst companions, counts only the companion sizes, and reports index.html at 82 B with 3 assets.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/precompressed-site-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/precompressed-site-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/precompressed-site-in-pwsh-still-light.svg">
<img src="asset/readme/precompressed-site-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: page-weight shows an invented built site&#39;s files and their zst companions, counts only the companion sizes, and reports index.html at 82 B with 3 assets.">
</picture>
</a>

</details>

The `.zst` companions in the sample site are invented short files that stand in for precompressed output,
because the command reads only their size.

## Asset discovery

- HTML:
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
   `license` and `shortlink` are skipped),
   `<script src>`,
   `<img src/srcset>`,
   `<iframe src>`,
   `<embed src>`,
   `<object data>`,
   `<audio src>`,
   `<video src>`,
   `<video poster>`,
   `<use href>` / `<use xlink:href>`
- `<picture>` / `<video>` / `<audio>`:
   a `<video>` or `<audio>` element's own `src` wins over its `<source>` children;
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
- `<img srcset>` and `<source srcset>`:
   first candidate URL
- `<base href>`:
   the first `<base href>` sets the directory the page's relative references resolve against;
   an external base keeps only root-absolute references
- CSS:
   `url(...)` references in linked stylesheets **and** inline `<style>` blocks,
  with `@import` chains followed recursively

Media conditions other than `all` and `screen` are not evaluated,
and a `<source>` `type` is checked against a fixed list of browser-renderable media types,
so a conditional source is skipped in favour of the first unconditional source or the element's fallback.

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

Or against the built output once the package is installed as a workspace dependency:

```sh
node node_modules/@monochromatic-dev/page-weight-cli/dist/final/node/index.mjs path/to/dist
```

The script accepts any dist directory:
use it against any SSG output,
not just this repo's.
`pants --no-pantsd export-codegen //package/page-weight/cli:build` writes that built entry.

## Output

```text
page        bytes  assets
index.html  389 B       3
about.html   44 B       1

pages:  2
min:    44 B
max:    389 B
mean:   217 B
median: 217 B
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
