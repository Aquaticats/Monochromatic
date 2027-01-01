# @monochromatic-dev/mutation-test-cli-unused-export

Workspace-wide unused-export detection built on yuku's cross-file semantic model.

The tool feeds every workspace package's `src/**/*.ts(x)` sources into one `Analyzer`,
links the module graph,
and reports every export whose backing symbol has zero resolved references anywhere in the workspace.

## What it does

After building the package,
`unused-export` is its command.
Run it in a workspace root,
or pass a workspace root as its positional argument:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/report-findings-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-findings-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-findings-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-findings-in-zsh-still-light.svg">
<img src="asset/readme/report-findings-in-zsh-animated-light.svg" width="1124" alt="unused-export lists two unreferenced exports, legacyLabel and the type LegacyRecord, in a small invented workspace.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/report-findings-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-findings-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-findings-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-findings-in-bash-still-light.svg">
<img src="asset/readme/report-findings-in-bash-animated-light.svg" width="1124" alt="In bash: unused-export lists two unreferenced exports, legacyLabel and the type LegacyRecord, in a small invented workspace.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/report-findings-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-findings-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-findings-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-findings-in-fish-still-light.svg">
<img src="asset/readme/report-findings-in-fish-animated-light.svg" width="1124" alt="In fish: unused-export lists two unreferenced exports, legacyLabel and the type LegacyRecord, in a small invented workspace.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/report-findings-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-findings-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-findings-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-findings-in-pwsh-still-light.svg">
<img src="asset/readme/report-findings-in-pwsh-animated-light.svg" width="1124" alt="In PowerShell: unused-export lists two unreferenced exports, legacyLabel and the type LegacyRecord, in a small invented workspace.">
</picture>
</a>

</details>

`formatPrice` and `readCatalog` are used by the other package in the invented workspace;
`legacyLabel` and the type `LegacyRecord` have no workspace references and are reported.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

`--json` prints the same findings as structured JSON:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/json-output-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/json-output-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/json-output-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/json-output-in-zsh-still-light.svg">
<img src="asset/readme/json-output-in-zsh-animated-light.svg" width="1124" alt="unused-export --json prints the two unreferenced exports as JSON objects with file, name, line, column and typeOnly fields.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/json-output-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/json-output-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/json-output-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/json-output-in-bash-still-light.svg">
<img src="asset/readme/json-output-in-bash-animated-light.svg" width="1124" alt="In bash: unused-export --json prints the two unreferenced exports as JSON objects with file, name, line, column and typeOnly fields.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/json-output-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/json-output-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/json-output-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/json-output-in-fish-still-light.svg">
<img src="asset/readme/json-output-in-fish-animated-light.svg" width="1124" alt="In fish: unused-export --json prints the two unreferenced exports as JSON objects with file, name, line, column and typeOnly fields.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/json-output-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/json-output-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/json-output-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/json-output-in-pwsh-still-light.svg">
<img src="asset/readme/json-output-in-pwsh-animated-light.svg" width="1124" alt="In PowerShell: unused-export --json prints the two unreferenced exports as JSON objects with file, name, line, column and typeOnly fields.">
</picture>
</a>

</details>

`--check` exits with status 1 when the workspace has findings,
for a CI gate:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/check-exit-status-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-exit-status-in-zsh-still-light.svg">
<img src="asset/readme/check-exit-status-in-zsh-animated-light.svg" width="1124" alt="unused-export --check lists the two findings and exits with status 1, shown by echo.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/check-exit-status-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-exit-status-in-bash-still-light.svg">
<img src="asset/readme/check-exit-status-in-bash-animated-light.svg" width="1124" alt="In bash: unused-export --check lists the two findings and exits with status 1, shown by echo.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/check-exit-status-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-exit-status-in-fish-still-light.svg">
<img src="asset/readme/check-exit-status-in-fish-animated-light.svg" width="1124" alt="In fish: unused-export --check lists the two findings and exits with status 1, shown by echo.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli-unused-export/asset/readme/check-exit-status-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-exit-status-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-exit-status-in-pwsh-still-light.svg">
<img src="asset/readme/check-exit-status-in-pwsh-animated-light.svg" width="1124" alt="In PowerShell: unused-export --check lists the two findings and exits with status 1, shown by echo.">
</picture>
</a>

</details>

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
  because yuku follows import,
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
