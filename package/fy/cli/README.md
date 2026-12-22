# cli-fy

Call any ESM export from the command line.

## What it does

Call an exported function with arguments after `cat` shows the invented module:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli/asset/readme/call-function-with-arguments.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/call-function-with-arguments-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/call-function-with-arguments-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/call-function-with-arguments-still-light.svg">
<img src="asset/readme/call-function-with-arguments-animated-light.svg" width="1124" height="618" alt="Terminal recording: cat shows basket.mjs, then cli-fy calls its order function with notebook 3 12.5 and prints log lines and 3 x notebook at 12.50 EUR = 37.50 EUR.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

**Known issue**:
`cli-fy` writes its `[info]` log lines to standard output,
mixed with the result
([issue 7208](https://github.com/Aquaticats/Monochromatic/issues/7208)).
The line that starts with `logger file sink:` is an internal notice;
it appears in a folder with no `node_modules` in it or above it,
and nothing is wrong when you see it
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

Read a non-function export with no argument after `cat` shows the invented module:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli/asset/readme/read-export-value.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/read-export-value-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/read-export-value-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/read-export-value-still-light.svg">
<img src="asset/readme/read-export-value-animated-light.svg" width="1124" height="486" alt="Terminal recording: cat shows basket.mjs, then cli-fy prints the currency constant and writes its log lines.">
</picture>
</a>

**Known issue**:
`cli-fy` writes its `[info]` log lines to standard output after the value here
([issue 7208](https://github.com/Aquaticats/Monochromatic/issues/7208)).
The same `logger file sink:` notice appears in this recording
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

A missing export name lists the module's available exports
after `cat` shows the invented module:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli/asset/readme/unknown-export.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/unknown-export-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/unknown-export-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/unknown-export-still-light.svg">
<img src="asset/readme/unknown-export-animated-light.svg" width="1124" height="508" alt="Terminal recording: cat shows basket.mjs, then cli-fy refuses the unknown discount export after printing its minified source and lists currency and order.">
</picture>
</a>

**Known issue**:
the minified source before the message and the stack trace are
[issue 7209](https://github.com/Aquaticats/Monochromatic/issues/7209),
and the `[info]` lines on standard output before the refusal are
[issue 7208](https://github.com/Aquaticats/Monochromatic/issues/7208).

The recordings use invented module names and values.

## Usage

```sh
cli-fy <specifier> <export> [args...]
```

Dynamically imports `<specifier>`,
accesses its named `<export>`,
calls it with the provided arguments (if it is a function),
and prints the result.

## Examples

```sh
# Call a function with arguments
cli-fy lodash add 1 1
# => 2

# Use node built-in modules
cli-fy node:path join /tmp test
# => /tmp/test

# Access a non-function export (no args)
cli-fy node:path sep
# => /

# Scoped packages
cli-fy @scope/pkg myFn arg1 arg2

# Subpath exports -- use "default" for default export
cli-fy lodash-es/add default 1 1
```

## Argument coercion

Arguments are coerced via `JSON.parse` with a fallback to raw string:

- `42` becomes the number `42`
- `true` becomes the boolean `true`
- `null` becomes `null`
- `'[1,2]'` becomes the array `[1, 2]`
- `hello` stays the string `"hello"`

## Resolution order

Specifiers are resolved with Node's ESM resolver,
so a package's `import` exports condition is chosen
and an ESM-only package resolves from its `node_modules` directory:

1. CWD `node_modules`
2. Workspace root `node_modules` (walks up from CWD looking for a `pnpm-workspace.yaml` file)
3. Global package locations:
   the npm and Bun global roots that carry a non-empty `.package-lock.json`,
   and pnpm's global folders (`$PNPM_HOME/global`,
   or `<data-home>/pnpm/global`),
   where each globally installed package has a `node_modules` folder of its own

## Error handling

- Non-existent export:
   lists all available exports from the module
- Non-function export with arguments:
   throws an error explaining the type mismatch
- Unresolvable specifier:
   lists every location that was searched
