# @monochromatic-dev/dependency-catalog-cli-tighten

Tightens `>=x.y.z` floors in the default `catalog:` block of `pnpm-workspace.yaml`
to match the versions actually installed in `node_modules`.

## What it does

The command typed in these recordings is `catalog-tighten`,
the short name for `pants --no-pantsd run //:catalog.tighten` in this repository,
see [Usage](#usage).

Preview the pnpm catalog tightening without writing any file:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/preview-pnpm-catalog-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-pnpm-catalog-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-pnpm-catalog-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-pnpm-catalog-in-zsh-still-light.svg">
<img src="asset/readme/preview-pnpm-catalog-in-zsh-animated-light.svg" width="824" alt="Terminal recording: catalog-tighten --dry-run previews tightening picomatch from &gt;=4.0.0 to &gt;=4.0.2, keeps yaml at its floor, skips non-range chalk, and prints the summary.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/preview-pnpm-catalog-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-pnpm-catalog-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-pnpm-catalog-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-pnpm-catalog-in-bash-still-light.svg">
<img src="asset/readme/preview-pnpm-catalog-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: catalog-tighten --dry-run previews tightening picomatch from &gt;=4.0.0 to &gt;=4.0.2, keeps yaml at its floor, skips non-range chalk, and prints the summary.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/preview-pnpm-catalog-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-pnpm-catalog-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-pnpm-catalog-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-pnpm-catalog-in-fish-still-light.svg">
<img src="asset/readme/preview-pnpm-catalog-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: catalog-tighten --dry-run previews tightening picomatch from &gt;=4.0.0 to &gt;=4.0.2, keeps yaml at its floor, skips non-range chalk, and prints the summary.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/preview-pnpm-catalog-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-pnpm-catalog-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-pnpm-catalog-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-pnpm-catalog-in-pwsh-still-light.svg">
<img src="asset/readme/preview-pnpm-catalog-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: catalog-tighten --dry-run previews tightening picomatch from &gt;=4.0.0 to &gt;=4.0.2, keeps yaml at its floor, skips non-range chalk, and prints the summary.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Tighten the pnpm catalog:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/tighten-pnpm-catalog-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/tighten-pnpm-catalog-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/tighten-pnpm-catalog-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/tighten-pnpm-catalog-in-zsh-still-light.svg">
<img src="asset/readme/tighten-pnpm-catalog-in-zsh-animated-light.svg" width="824" alt="Terminal recording: catalog-tighten raises the picomatch floor in pnpm-workspace.yaml to &gt;=4.0.2, skips non-range chalk and reports the summary, and cat shows the rewritten file.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/tighten-pnpm-catalog-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/tighten-pnpm-catalog-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/tighten-pnpm-catalog-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/tighten-pnpm-catalog-in-bash-still-light.svg">
<img src="asset/readme/tighten-pnpm-catalog-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: catalog-tighten raises the picomatch floor in pnpm-workspace.yaml to &gt;=4.0.2, skips non-range chalk and reports the summary, and cat shows the rewritten file.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/tighten-pnpm-catalog-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/tighten-pnpm-catalog-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/tighten-pnpm-catalog-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/tighten-pnpm-catalog-in-fish-still-light.svg">
<img src="asset/readme/tighten-pnpm-catalog-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: catalog-tighten raises the picomatch floor in pnpm-workspace.yaml to &gt;=4.0.2, skips non-range chalk and reports the summary, and cat shows the rewritten file.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/tighten-pnpm-catalog-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/tighten-pnpm-catalog-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/tighten-pnpm-catalog-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/tighten-pnpm-catalog-in-pwsh-still-light.svg">
<img src="asset/readme/tighten-pnpm-catalog-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: catalog-tighten raises the picomatch floor in pnpm-workspace.yaml to &gt;=4.0.2, skips non-range chalk and reports the summary, and cat shows the rewritten file.">
</picture>
</a>

</details>

The same command tightens `rust-catalog.toml` from the consuming crates' lockfiles:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/tighten-cargo-catalog-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/tighten-cargo-catalog-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/tighten-cargo-catalog-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/tighten-cargo-catalog-in-zsh-still-light.svg">
<img src="asset/readme/tighten-cargo-catalog-in-zsh-animated-light.svg" width="1224" alt="Terminal recording: catalog-tighten raises the anyhow and serde floors in rust-catalog.toml from a crate Cargo.lock, skips a git pin, a named catalog entry and an unused floor, and cat shows the rewritten file.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/tighten-cargo-catalog-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/tighten-cargo-catalog-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/tighten-cargo-catalog-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/tighten-cargo-catalog-in-bash-still-light.svg">
<img src="asset/readme/tighten-cargo-catalog-in-bash-animated-light.svg" width="1224" alt="Terminal recording in bash: catalog-tighten raises the anyhow and serde floors in rust-catalog.toml from a crate Cargo.lock, skips a git pin, a named catalog entry and an unused floor, and cat shows the rewritten file.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/tighten-cargo-catalog-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/tighten-cargo-catalog-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/tighten-cargo-catalog-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/tighten-cargo-catalog-in-fish-still-light.svg">
<img src="asset/readme/tighten-cargo-catalog-in-fish-animated-light.svg" width="1224" alt="Terminal recording in fish: catalog-tighten raises the anyhow and serde floors in rust-catalog.toml from a crate Cargo.lock, skips a git pin, a named catalog entry and an unused floor, and cat shows the rewritten file.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/dependency-catalog/cli-tighten/asset/readme/tighten-cargo-catalog-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/tighten-cargo-catalog-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/tighten-cargo-catalog-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/tighten-cargo-catalog-in-pwsh-still-light.svg">
<img src="asset/readme/tighten-cargo-catalog-in-pwsh-animated-light.svg" width="1224" alt="Terminal recording in PowerShell: catalog-tighten raises the anyhow and serde floors in rust-catalog.toml from a crate Cargo.lock, skips a git pin, a named catalog entry and an unused floor, and cat shows the rewritten file.">
</picture>
</a>

</details>

The recordings use invented package names,
versions and addresses,
and a stand-in `pnpm` that answers `node_modules`.

For each entry in the default `catalog:` block:

1.  Skips entries that are not `>=` ranges (`*`,
     exact versions,
     GitHub refs).
2.  Resolves the installed version from the on-disk install layout.
3.  If the installed version is strictly greater than the catalog floor,
     rewrites the range.

### Before

`'oxlint': '>=0.20.0'` (installed 1.71.0) **After:**
`'oxlint': '>=1.71.0'`

Handles `npm:` aliased packages (e.g. `'npm:@jsr/zod__zod@>=4.1.8'`) and prerelease versions.

## How versions compare

Ordering is semver precedence,
through the same helpers the Rust catalog uses
(`@monochromatic-dev/dependency-catalog-core-rust`):

- numeric core first,
   then dot-separated prerelease identifiers one by one;
- numeric identifiers compare by value and rank below alphanumeric ones,
   so `1.0.0-rc.9` is lower than `1.0.0-rc.29`;
- a release outranks any prerelease of the same core;
- build metadata never takes part;
- an absent core segment counts as zero,
   so a `4.0` floor reads as `4.0.0`.

A floor or installed version that is not a version at all leaves the entry as written:
precedence cannot be established,
so nothing is rewritten.

## How it reads

The catalog is parsed with the `yaml` library,
so single quotes,
double quotes,
and comment lines are all handled.
Only the default `catalog:` block is read;
named `catalogs:` are not tightened yet.

The startup read of `pnpm-workspace.yaml` and the pnpm `modulesDir` query run together with `Promise.all`.

## How it resolves versions

Versions come from the actual on-disk install,
never from the lockfile:
a lockfile survives a deleted `node_modules` and would report versions that are not installed.

For each catalog package,
the tool reads `node_modules/<name>/package.json` directly from the monorepo root and from every workspace package,
following the pnpm symlink farm and bypassing the package's `exports` map (resolving a
`<name>/package.json` subpath through `require.resolve` throws
`ERR_PACKAGE_PATH_NOT_EXPORTED` for packages whose `exports` omit it).

A catalog package with no direct-dependency symlink is not tightened,
but the tool distinguishes two reasons by probing pnpm's virtual store
(`node_modules/.pnpm/<mangled>@<version>/node_modules/<name>`),
where pnpm keeps packages that are installed only as transitive dependencies:

- `UNDCL`:
   the package is present in the store (a transitive dependency of some
  live package) but no live package declares it directly.
   This is a dependency-hygiene signal,
   not noise:
   either a package uses it without declaring it (declare it directly),
   or the catalog entry is dead (drop it).
  The store version is only for classification;
   it is never used to tighten,
  since a transitive copy's version is whatever a dependent pulled,
   not what the catalog entry itself resolves to.
- `MISS`:
   the package is installed nowhere (no importer symlink and no store copy),
   for example a catalog entry used only by a paused package that is outside the workspace.
   There is no installed version to tighten against.

If neither `node_modules` nor `.pnp.cjs` exists at the monorepo root,
the tool fails with a clear error rather than reporting every entry as missing.

## How it writes

Tightened ranges are written back by surgical string replacement on the raw file text,
so formatting,
comments,
ordering,
and the file's quote style are preserved.
Only the version token of each tightened entry changes.
A value the line walk cannot address (a flow-style catalog mapping or a line-continued scalar)
stops the run with an error naming the entries,
instead of reporting a write that changed nothing.

## Usage

```sh
# Write changes
pants --no-pantsd run //:catalog.tighten

# Preview without writing
pants --no-pantsd run //:catalog.tighten -- --dry-run
```

Or directly:

```sh
# from the monorepo root
node package/dependency-catalog/cli-tighten/src/index.ts
node package/dependency-catalog/cli-tighten/src/index.ts --dry-run
```

## Output

Every catalog entry is logged with a status prefix:

- TIGHT:
   range was tightened (old to new).
- OK:
   installed version matches the catalog floor (already tight).
- SKIP:
   entry is not a `>=` range.
- UNDCL:
   present in the pnpm store (with version) as a transitive dependency,
  but no live package declares it directly;
   declare it or drop the catalog entry.
- MISS:
   package is not installed in the workspace (no importer symlink and no store copy).

A catalog key that is not a valid npm package name is logged and skipped,
so a crafted key cannot become a result-map entry.

A scan that cannot answer stops the run instead of degrading to a wrong label:
an unreadable `package/` directory,
an importer `package.json` that is not valid JSON,
and an unreadable importer manifest are all reported as errors,
because each of them would otherwise classify every entry as `MISS`,
or accuse a declared package of being `UNDCL`.

## Cargo catalog

The same command also tightens `rust-catalog.toml`,
the Rust dependency catalog (`doc/decision/rust-dependency-catalog.md`).
For each `>=` floor in `[catalog]`,
it reads every crate's `Cargo.lock`,
takes the version each consuming crate's own root package locks for that direct dependency,
and raises the floor to the highest release across them
(the catalog's one-version premise).
Cargo builds from the lockfile,
so for Cargo the lockfile is the resolved-version source.

- A crate consumes an entry when its generated `[workspace.dependencies]` table lists it and the crate does not select
   a named catalog for it in `[package.metadata.rust-catalog.catalogs]`.
- Renamed entries (`package = "..."`) are looked up under the real package name.
- Prerelease locked versions are ignored.
- Git pins and every named-catalog entry are `SKIP`ped:
   named catalogs hold bounded requirements by design.
- The tool never writes lockfiles.
- Catalog names may be bare,
  single-quoted,
  or double-quoted (escapes included);
  both double-quoted and literal-quoted TOML requirements are rewritten.
  A missing entry or an unaddressable requirement token stops the run with an error naming the entries,
  instead of reporting a write that changed nothing.
   Run the recursive Cargo update first,
   so each crate's lockfile already holds the newest releases,
   then tighten,
   then `pants --no-pantsd export-codegen //:sync.files` to carry the new floors into the crates,
   then any cargo command that resolves dependencies (`cargo check`,
  or `cargo-shadow install` for every crate at once;
   the counterpart of `pnpm install`) to make the lockfiles of the crates that locked a lower
   release satisfy the raised floors (`cargo --locked` refuses them until then;
  the lockfile writer is the cargo shadow,
   `package/cargo-shadow/cli`,
  never this tool).
   In CI the install is frozen and fails naming the stale roots instead of updating them,
  as `pnpm install --frozen-lockfile` does.

Statuses match the npm side:
`TIGHT` (old to new),
`OK`,
`SKIP`,
and `MISS` (no consuming crate locks a release of it).
A repository without `rust-catalog.toml` skips this step.

## Scope and roadmap

This tool currently targets pnpm and its node-modules linkers (isolated and hoisted).
Support for pnpm's PnP linker and for other package managers that have catalogs (Bun,
Yarn Berry,
Deno,
vlt) is tracked as separate issues;
see `doc/handover/catalog-tighten-portability.md`.

## Owner answers of 2026-11-10

- Asked what to do with catalog entries only paused packages use (issue 1667),
  the owner answered at 2026-11-10T08:13:03-05:00:
  "Keep,
  with a comment (Recommended)".
  So the entries stay and a comment says
  which paused package uses each one.
