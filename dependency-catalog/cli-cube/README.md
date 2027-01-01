# `@monochromatic-dev/dependency-catalog-cli-cube`

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Renders an interactive 3D scatter of every entry in the `pnpm-workspace.yaml` catalog.
Each catalog package becomes a glyph positioned in a 6-dimensional feature space (3 spatial + color + shape + size);
the audit-target octant,
small + stale + small-footprint + non-TS + leaf + niche,
is the corner you scroll the camera toward.

Naming note:
the package name preserves user's original `depsUpset` intent.
The actual visualisation is a 3D scatter rendered via deck.
gl (WebGL),
not an UpSet plot.
UpSet binarises continuous attributes that are more useful at full resolution.
See `../../../doc/decision/deps-cube.md` for the design rationale.

## What it does

The recording uses an invented catalog and invented cached probe answers for its two packages,
standing in for the npm registry and GitHub API.
The recorded command is `deps-cube`,
the package's bin entry installed in the recording home.
The scenario's shell start-up maps that name to the installed entry.
A terminal cannot show the rendered 3D page:
open the path printed after `Saved to` in a browser to see the scene and its control panel.
Each run writes its own timestamped report file and leaves earlier ones in place.

Run the command from a folder with a `pnpm-workspace.yaml` catalog:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-cube/asset/readme/render-catalog-report-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/render-catalog-report-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/render-catalog-report-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/render-catalog-report-in-zsh-still-light.svg">
<img src="asset/readme/render-catalog-report-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: deps-cube reads an invented pnpm catalog, prints one probe line per package, and saves a timestamped HTML report.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-cube/asset/readme/render-catalog-report-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/render-catalog-report-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/render-catalog-report-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/render-catalog-report-in-bash-still-light.svg">
<img src="asset/readme/render-catalog-report-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: deps-cube reads an invented pnpm catalog, prints one probe line per package, and saves a timestamped HTML report.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-cube/asset/readme/render-catalog-report-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/render-catalog-report-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/render-catalog-report-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/render-catalog-report-in-fish-still-light.svg">
<img src="asset/readme/render-catalog-report-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: deps-cube reads an invented pnpm catalog, prints one probe line per package, and saves a timestamped HTML report.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-cube/asset/readme/render-catalog-report-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/render-catalog-report-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/render-catalog-report-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/render-catalog-report-in-pwsh-still-light.svg">
<img src="asset/readme/render-catalog-report-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: deps-cube reads an invented pnpm catalog, prints one probe line per package, and saves a timestamped HTML report.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Known page defects in the generated HTML with this sample catalog:
double-click zooms in instead of resetting the view as the panel help says
([issue #7229](https://github.com/Aquaticats/Monochromatic/issues/7229)),
and the non-GitHub package starts off-screen in the unknown cluster and cannot be made visible by zooming out
([issue #7230](https://github.com/Aquaticats/Monochromatic/issues/7230)).

## Start time

Each run bundles the page's program with Rolldown,
which is most of the command's work:
it took about 49 to 51 times the processor time of an empty Node program on 2026-12-26.
Moving that bundle into the build is not planned:
the command costs under a second and a person starts it now and then.

## Usage

```sh
# bin entry
deps-cube

# Pants target
pants --no-pantsd export-codegen //package/dependency-catalog/cli-cube:run
```

Output:
`<package>/dist/deps-cube-<YYYY-MM-DDTHH-MM-SSZ>.html` (filename carries ISO 8601 UTC down to seconds,
with `:` rewritten as `-` for filesystem safety;
each run produces a distinct artifact).
The package directory is located by walking up from `import.meta.dirname`
until this package's own `package.json` is found,
so the path is the same in source mode (`node src/cli.ts`) and built mode (`node dist/final/node/cli.mjs`).
The package's `dist/` is gitignored.
Stdout prints exactly `Saved to <abs-path>`.
Open the HTML in any modern browser (Firefox ESR 140+ baseline).

## Dimensions

Default mapping (changeable via the in-page dim picker):

- x = log(source bytes):
   replacement cost
- y = log(days since last commit):
   staleness
- z = log(install size,
   transitive):
   actual footprint
- color:
   TS ratio,
   interpolated in OKLCH from red (low) through amber (mid) to green (high)
- shape:
   sphere (leaf) / octahedron (non-leaf)
- size:
   log(weekly downloads)

Available additional dims selectable per channel:

- TS ratio (continuous 0 to 1)
- Runtime dep count
- Transitive dep count
- Package age (days since first publish)
- License class (permissive / copyleft / non-OSS / unknown)

## Control panel

- 6 dim dropdowns:
   remap any data attribute to any channel (type-filtered)
- **7 three-state toggles** (must / must-not / any) for boolean attributes:
   leaf,
   TS-majority,
   large,
   recent,
   permissive,
   copyleft,
   has-known-GH-repo
- 6 range sliders:
   fine-grained continuous filtering per active channel
- Name search box:
   substring / regex
- Display toggles:
   coordinate planes,
   threshold guide lines,
   name labels,
   unknown cluster
- Visibility counter:
   `X of 120 visible`
- **Reset filters** button

Camera (deck.
gl `OrbitController`):
drag rotates,
shift-drag pans,
scroll zooms,
double-click zooms in.
The initial view centres on the spatial data box and zooms its diagonal into view.

Click any glyph to pin a tooltip beside the chart;
click background to unpin.

URL hash encodes view state.
Copy URL to share the exact camera + dim mapping + filter view.

## Cache

`~/.cache/monochromatic/deps-cube/<name>/<version>.json` per cache key:
package manifest and download data use version `_pkg`,
transitive dep counts use the package version,
and repository languages and last-commit data live under `~/.cache/monochromatic/deps-cube/<owner>/<repo>/_repo.json`.
TTL:
indefinite for language/SLOC bytes (cached per repository,
not per version);
30 days for registry manifest,
download count,
transitive dep count,
and last-commit data.

To force refresh of one package's data:
`rm -r ~/.cache/monochromatic/deps-cube/<name>`.
To force refresh of one repository's data:
`rm ~/.cache/monochromatic/deps-cube/<owner>/<repo>/_repo.json`.

## Data acquisition

- npm registry `https://registry.npmjs.org/{name}/{version}`:
   repository,
   dependencies,
   dist.
  unpackedSize,
   license,
   first-publish time
- npm downloads `https://api.npmjs.org/downloads/point/last-week/{name}`:
   weekly download count
- `gh api repos/{owner}/{repo}/languages`:
   Linguist bytes per language
- `gh api repos/{owner}/{repo}` or `gh api 'repos/.../commits?path={directory}'`:
   maintenance signal (path-scoped for monorepo-housed packages)

Packages without a parseable GitHub `repository.url` (gitlab-hosted,
private,
missing) render with their TS/size/maintenance dims marked unknown.
Their glyph lives in a separate "unknown" cluster at the edge of the scene.
A probe whose registry fetch fails is marked `unknown: fetch-failed` rather than
`private-or-404` and carries no fabricated version,
leaf flag,
or download count;
a failed downloads request leaves only the download count unknown.

## Dependencies that no source file imports

`package.json` lists two packages only because others require them from whoever uses them (peer dependencies),
and pnpm does not add such packages by itself here:

- `@loaders.gl/core`,
  required by `@deck.gl/layers`.
- `@luma.gl/shaders`,
  required by `@luma.gl/engine` and `@deck.gl/mesh-layers`.

Remove one only when `pnpm-lock.yaml` shows no package that requires it.

## Verification checklist (manual)

1. Run `deps-cube`;
    confirm stdout is exactly one line.
2. Open the HTML in Firefox;
    confirm initial render:
    coordinate planes,
    arrowed axes with tick marks,
    ~120 glyphs,
    unknown cluster,
    control panel.
3. Drag to rotate;
    shift-drag to pan;
    scroll to zoom;
    double-click to reset.
4. Change a dim dropdown;
    confirm glyphs reposition without page reload.
5. Drag a range slider;
    confirm filtered-out glyphs fade to 5% opacity;
    visibility counter updates.
6. Type in the search box;
    confirm only matching glyphs are full-opacity.
7. Set the three-state toggles to identify the audit-target pattern
    (TS-majority must-not / Leaf must / Recent must-not);
    confirm visibility counter shrinks to the audit target list.
8. Hover a glyph;
    confirm tooltip shows pkg name + every dim value.
9. Click a glyph;
    confirm pinned tooltip appears.
10. Toggle threshold guide lines on/off;
     confirm visual update.
11. Copy URL;
     reload;
     confirm view restored.

## Catalog-sized range calculations

Report controls,
initial state,
dropdown changes,
and scene bounds share the linear reducer in `src/script/range-extent.ts`.
It skips unknown dimension readings without spreading the catalog into function arguments
or allocating an intermediate values array.
Slider ranges retain their `[0, 0]` empty default;
scene bounds retain `[0, 1]`.

`src/range-extent.unit.test.ts` exercises these boundaries with 262,144 probes,
including event dispatch through the dropdown listener and its subsequent scene update.
It also checks empty,
unknown,
singleton,
unordered,
and special numeric readings.
The range suite imports the built `range-verification.mjs` entry,
which keeps its browser helpers separate from the normal Node entry.
Run the package build before the unit suite because these tests and tooltip tests consume built exports:

```sh
# From the repository root
pants --no-pantsd export-codegen //package/dependency-catalog/cli-cube:build.js.node
pants --no-pantsd export-codegen //package/dependency-catalog/cli-cube:test.unit
pants --no-pantsd export-codegen //package/dependency-catalog/cli-cube:lint.types
```
