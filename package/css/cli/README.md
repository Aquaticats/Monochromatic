# @monochromatic-dev/css-cli

CSS build tool that bundles `@import` statements across monorepo packages and
processes custom `@mixin`/`@apply` syntax into expanded CSS.

## What it does

Run `build-css` on an entry stylesheet and read the bundle it writes:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/bundle-imports-and-mixins-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/bundle-imports-and-mixins-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/bundle-imports-and-mixins-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/bundle-imports-and-mixins-in-zsh-still-light.svg">
<img src="asset/readme/bundle-imports-and-mixins-in-zsh-animated-light.svg" width="1284" alt="Terminal recording: build-css builds src/main.css into dist/bundle.css after cat shows its input files, inlining src/theme.css and expanding mixins, then cat shows the bundled CSS.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/bundle-imports-and-mixins-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/bundle-imports-and-mixins-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/bundle-imports-and-mixins-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/bundle-imports-and-mixins-in-bash-still-light.svg">
<img src="asset/readme/bundle-imports-and-mixins-in-bash-animated-light.svg" width="1284" alt="Terminal recording in bash: build-css builds src/main.css into dist/bundle.css after cat shows its input files, inlining src/theme.css and expanding mixins, then cat shows the bundled CSS.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/bundle-imports-and-mixins-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/bundle-imports-and-mixins-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/bundle-imports-and-mixins-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/bundle-imports-and-mixins-in-fish-still-light.svg">
<img src="asset/readme/bundle-imports-and-mixins-in-fish-animated-light.svg" width="1284" alt="Terminal recording in fish: build-css builds src/main.css into dist/bundle.css after cat shows its input files, inlining src/theme.css and expanding mixins, then cat shows the bundled CSS.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/bundle-imports-and-mixins-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/bundle-imports-and-mixins-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/bundle-imports-and-mixins-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/bundle-imports-and-mixins-in-pwsh-still-light.svg">
<img src="asset/readme/bundle-imports-and-mixins-in-pwsh-animated-light.svg" width="1284" alt="Terminal recording in PowerShell: build-css builds src/main.css into dist/bundle.css after cat shows its input files, inlining src/theme.css and expanding mixins, then cat shows the bundled CSS.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Imports from a package through its `exports` map keep their layer condition
and expand mixins:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/import-from-package-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/import-from-package-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/import-from-package-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/import-from-package-in-zsh-still-light.svg">
<img src="asset/readme/import-from-package-in-zsh-animated-light.svg" width="694" alt="Terminal recording: build-css shows its input files with cat, then builds src/main.css into dist/bundle.css importing CSS from the tokens package through its exports map, keeping the layer condition and expanding mixins, and cat shows the bundle.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/import-from-package-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/import-from-package-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/import-from-package-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/import-from-package-in-bash-still-light.svg">
<img src="asset/readme/import-from-package-in-bash-animated-light.svg" width="694" alt="Terminal recording in bash: build-css shows its input files with cat, then builds src/main.css into dist/bundle.css importing CSS from the tokens package through its exports map, keeping the layer condition and expanding mixins, and cat shows the bundle.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/import-from-package-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/import-from-package-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/import-from-package-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/import-from-package-in-fish-still-light.svg">
<img src="asset/readme/import-from-package-in-fish-animated-light.svg" width="694" alt="Terminal recording in fish: build-css shows its input files with cat, then builds src/main.css into dist/bundle.css importing CSS from the tokens package through its exports map, keeping the layer condition and expanding mixins, and cat shows the bundle.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/import-from-package-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/import-from-package-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/import-from-package-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/import-from-package-in-pwsh-still-light.svg">
<img src="asset/readme/import-from-package-in-pwsh-animated-light.svg" width="694" alt="Terminal recording in PowerShell: build-css shows its input files with cat, then builds src/main.css into dist/bundle.css importing CSS from the tokens package through its exports map, keeping the layer condition and expanding mixins, and cat shows the bundle.">
</picture>
</a>

</details>

A circular mixin reference is refused with the chain that names it:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/circular-mixin-error-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/circular-mixin-error-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/circular-mixin-error-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/circular-mixin-error-in-zsh-still-light.svg">
<img src="asset/readme/circular-mixin-error-in-zsh-animated-light.svg" width="844" alt="Terminal recording: build-css shows src/cycle.css with cat, then refuses its circular mixin reference after printing part of its minified source, and the error message names the chain --a -&gt; --b -&gt; --a.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/circular-mixin-error-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/circular-mixin-error-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/circular-mixin-error-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/circular-mixin-error-in-bash-still-light.svg">
<img src="asset/readme/circular-mixin-error-in-bash-animated-light.svg" width="844" alt="Terminal recording in bash: build-css shows src/cycle.css with cat, then refuses its circular mixin reference after printing part of its minified source, and the error message names the chain --a -&gt; --b -&gt; --a.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/circular-mixin-error-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/circular-mixin-error-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/circular-mixin-error-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/circular-mixin-error-in-fish-still-light.svg">
<img src="asset/readme/circular-mixin-error-in-fish-animated-light.svg" width="844" alt="Terminal recording in fish: build-css shows src/cycle.css with cat, then refuses its circular mixin reference after printing part of its minified source, and the error message names the chain --a -&gt; --b -&gt; --a.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/circular-mixin-error-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/circular-mixin-error-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/circular-mixin-error-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/circular-mixin-error-in-pwsh-still-light.svg">
<img src="asset/readme/circular-mixin-error-in-pwsh-animated-light.svg" width="844" alt="Terminal recording in PowerShell: build-css shows src/cycle.css with cat, then refuses its circular mixin reference after printing part of its minified source, and the error message names the chain --a -&gt; --b -&gt; --a.">
</picture>
</a>

</details>

Known issue:
the minified source before the message,
the stack trace,
and the progress line written to standard output although the run failed are
[issue 7202](https://github.com/Aquaticats/Monochromatic/issues/7202).

## Why this exists

No single CSS tool handles all three requirements at once:

1.  Monorepo-aware `@import` resolution:
    resolves `node_modules` and `package.json` `exports`,
    which off-the-shelf CSS tools do not
    ([the tooling record](../../../doc/troubleshooting/css-tooling.md#bug-2-lightningcss-bundle-has-no-node_modules-resolution))
2.  Custom `@mixin`/`@apply` processing:
    no standard plugin provides the mixin semantics this monorepo needs
3.  Browser-compatible:
    the mixin pipeline runs in both Node.js and browser environments
    (no native binary dependencies,
     no process globals)

Parsing sits on `@monochromatic-dev/css-core-edit`,
the workspace's byte-preserving CSS CST over the `@csstools/css-tokenizer` spec tokenizer.
Untouched CSS survives byte-exactly,
comments and author formatting included.

See [doc/troubleshooting/css-tooling.md](../../../doc/troubleshooting/css-tooling.md) for the full tooling chronicle,
including the 2026-07 parser survey that led here from postcss.

## Usage

### CLI

```bash
build-css src/main.css dist/bundle.css
```

### Build a file (Node)

```ts
import { buildCss, } from '@monochromatic-dev/css-cli';

const css = await buildCss({
  input: 'src/main.css',
  output: 'dist/bundle.css',
},);
```

### Expand mixins in memory (browser-safe)

For consumers that already have CSS text in memory,
such as web components with Shadow DOM styles defined as JavaScript strings:

```ts
import { expandCssMixins, } from '@monochromatic-dev/css-cli/ts';
import mixinSource from './mixins.css' with { type: 'text', };

const expanded = expandCssMixins({
  css: `
    .close { @apply --reset-button; @apply --touch-target; }
    .pill  { @apply --pill; }
  `,
  mixinCss: mixinSource,
},);
```

`expandCssMixins` collects definitions from `mixinCss` and from `css` itself
(inline definitions win on name collision),
expands nested references,
replaces every `@apply`,
and strips the definitions from the output.
No filesystem access,
no process globals.

## CSS syntax

### Mixin definitions

```css
@mixin --flex-center {
  display: flex;
  align-items: center;
  justify-content: center;
}
```

Definitions are removed from the output.
A definition without a name or without structural body content is an error.

### Mixin application

```css
.component {
  @apply --flex-center;
  background: var(--primary);
}
```

`@apply` rules are replaced with the referenced mixin's body.
Bodies may contain declarations,
nested rules
(with or without `&`),
and further `@apply` references.

### Nested mixins

Mixins can reference other mixins via `@apply`.
Each mixin expands exactly once;
circular references throw `CircularCssMixinError` naming the exact reference chain
(for example `--a -> --b -> --a`).
A chain of references has no length limit,
and neither has the nesting it expands to.
Time and memory grow with the size of the input plus the size of the output,
so a definition that applies another twice makes the output twice as long at each such step.

```css
@mixin --card {
  @apply --flex-center;
  padding: 1rem;
  border: 1px solid gray;
}
```

### Cross-package imports

Imports resolve through package.json `exports` mappings,
`node_modules` lookup,
and direct file paths:

```css
/* Via exports field */
@import '@monochromatic-dev/style-monochromatic/index.css';

/* Via direct file path (package has no exports field) */
@import '@some-package/src/tokens.css';
```

Specifiers are read from parsed tokens,
so trailing conditions such as `layer(base)` or media queries never corrupt the target.
Conditions the `@import` carries are preserved:
the inlined rules are wrapped in the matching `@media`,
`@layer`,
or `@supports` block,
nested in the order CSS reads them,
so a print-only or layer-scoped import stays print-only or layer-scoped.
Each file inlines once;
circular imports resolve to nothing on revisit.

## Build pipeline

1.  Resolve and bundle:
    `@import` at-rules are resolved
    (relative paths,
     package.json `exports`,
     bare `node_modules` specifiers) and replaced by the parsed contents of their files,
     recursively
2.  Collect mixins:
    `@mixin` definitions move into a registry and leave the tree
3.  Expand mixin bodies:
    nested `@apply` between definitions resolve once each,
    along an explicit path kept off the call stack (exact cycle reporting)
4.  Inline `@apply`:
    document references are replaced by their definitions' expansions,
    shared by reference until the text is written
5.  Write output:
    final CSS string written to disk

## Module structure

- `index.ts`:
   public surface (`buildCss`,
   `expandCssMixins`,
   error classes)
- `build.ts`:
   file pipeline orchestration
- `expand.ts`:
   in-memory mixin pipeline
- `import.ts`:
   `@import` inlining with monorepo-aware resolution
- `mixin.ts`:
   mixin collection and expansion engine (internal)
- `apply-expansion-without-recursion.ts`:
   the walks that list and replace `@apply` references,
   on work lists so that no chain or nesting depth overflows the call stack (internal)
- `errors.ts`:
   `UnknownCssMixinError`,
   `CircularCssMixinError`
- `package-resolver.ts`:
   `node_modules` and `exports` resolution.
   Its upward walk stays hand-rolled and synchronous:
   it runs inside the synchronous `transformStylesheet` visitor from `css-edit`,
   which has no async form,
   and it probes through this package's in-memory registry,
   so the async `findRoot` walker of `@monochromatic-dev/fs-path-core` cannot replace it.
- `specifier.ts`:
   specifier classification helpers
- `fs.ts`:
   adaptive file reader (in-memory registry with `node:fs` fallback)
- `fs-registry.ts`:
   in-memory `Map` for browser-side file storage
- `cli.ts`:
   `build-css` binary entry point

## Testing

```bash
# Build, then run all module-test files in this package
pants --no-pantsd export-codegen //package/css/cli:buildAndTest
```

Integration tests exercise two CSS import resolution strategies using fixture packages:

- `exports` field:
  `@monochromatic-dev/test-fixture-css-importing` imports from `@monochromatic-dev/test-fixture-css-imported`
  (has `exports` in package.json)
- Direct file path:
  `@monochromatic-dev/test-fixture-css-importing-filepath`,
  which imports from `@monochromatic-dev/test-fixture-css-imported-no-exports`
  (no `exports` field)

Both strategies run identical assertions:
import resolution,
mixin removal,
`@apply` expansion,
nested mixin inlining,
and output file writing.
Error paths and import dedup run on disposable temp directories.
