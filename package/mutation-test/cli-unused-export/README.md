# @monochromatic-dev/mutation-test-cli-unused-export

Workspace-wide unused-export detection built on yuku-analyzer's cross-file semantic model.

The tool feeds every workspace package's `src/**/*.ts(x)` sources into one `Analyzer`,
links the module graph,
and reports every export whose backing symbol has zero resolved references anywhere in the workspace.

## What it does

After building the package,
`unused-export` is its command.
Run it in a workspace root,
or pass a workspace root as its positional argument:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/report-findings.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-findings-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-findings-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-findings-still-light.svg">
<img src="asset/readme/report-findings-animated-light.svg" width="1124" height="244" alt="unused-export lists two unreferenced exports, legacyLabel and the type LegacyRecord, in a small invented workspace.">
</picture>
</a>

`formatPrice` and `readCatalog` are used by the other package in the invented workspace;
`legacyLabel` and the type `LegacyRecord` have no workspace references and are reported.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

`--json` prints the same findings as structured JSON:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/json-output.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/json-output-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/json-output-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/json-output-still-light.svg">
<img src="asset/readme/json-output-animated-light.svg" width="1124" height="552" alt="unused-export --json prints the two unreferenced exports as JSON objects with file, name, line, column and typeOnly fields.">
</picture>
</a>

`--check` exits with status 1 when the workspace has findings,
for a CI gate:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/check-exit-status.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-exit-status-still-light.svg">
<img src="asset/readme/check-exit-status-animated-light.svg" width="1124" height="288" alt="unused-export --check lists the two findings and exits with status 1, shown by echo.">
</picture>
</a>

**Known issue**:
the line that starts with `logger file sink:` in each recording is an internal notice.
It appears in a folder with no `node_modules` in it or above it,
and nothing is wrong when you see it
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

## Usage

```bash
# report findings for the current workspace; without a root argument the
# CLI walks up from the working directory to the nearest pnpm-workspace.yaml
pants --no-pantsd export-codegen //package/mutation-test/cli-unused-export:run

# machine-readable output
node src/cli.ts --json

# non-zero exit when findings exist, for CI gates
node src/cli.ts --check

# analyze another workspace root
node src/cli.ts /path/to/workspace
```

Each plain-output line is `<file>:<line>:<column> [type ]<name>`.

## Semantics

- A use anywhere in the workspace counts,
  because yuku-analyzer follows import,
  named re-export,
  and `export *` chains back to the defining symbol.
  An export re-exported through `index.ts` and consumed from another package is used;
  the same export with no eventual consumer is reported at its declaration site.
- Test files import package behavior from built `dist` entry points.
  The resolver maps `dist/final/<flavor>/index.mjs` specifiers and bare workspace package names
  such as `@monochromatic-dev/<name>` back to the owning package's `src/index.ts`,
  so helpers exported for built-artifact tests count as used.
- Export records with no backing local symbol
  (`export *`,
  `export default <expression>`,
  re-export specifiers) are never findings themselves;
  their defining symbols are judged where they are declared.

## Caveats

- An export used only by its own package's tests still counts as used,
  which hides code that is dead outside its tests.
- Specifier forms other than relative paths,
  bare `@monochromatic-dev/<name>`,
  and `@monochromatic-dev/<name>/ts[/subpath]` are treated as external and never produce usage.
- A relative specifier resolves only to the joined path,
  the path with `.ts` or `.tsx` appended,
  or `index.ts` under it;
  a `.js` specifier naming a `.ts` source resolves to nothing and produces no usage.
