# @monochromatic-dev/module-fs-path

> Moved 2026-10-29 by the generic package category elimination
> (`doc/planning/generic-category-elimination.md`);
> paths and names below this note are historical:
> `@monochromatic-dev/module-fs-path` is now `@monochromatic-dev/fs-path-core`.

## 0.3.0

### Minor Changes

- Remove the Mise monorepo root marker.
  Callers use `GIT_REPOSITORY` for a checkout boundary or `PNPM_WORKSPACE` for a workspace boundary.
  Commit `6e84099`.

## 0.2.3

### Patch Changes

- `ensureFile` creates a bare file name such as `bare.txt` instead of calling `mkdir('')`.
  A bare name has no parent segment,
  and the empty parent string was passed to `ensureDir`,
  whose `mkdir('')` threw `ENOENT` before the file was written.
  The parent directory is now created only when the path names one.
  Commit `f9b863b`.
- `ensureFile` no longer truncates a file a second writer creates while the call runs.
  The file was created from a `stat` result with an open that truncates,
  so a file created in the window between the two lost its contents.
  The create is now exclusive:
  `EEXIST` falls back to the existing-file path,
  which checks the entry kind and the owner bits,
  and the file the second writer created keeps its contents.
  Commit `e0d2159`.
- The ensure and empty families now read one path spelling the same way.
  `ensurePath('dist/x.js?raw')` created a file literally named `dist/x.js?raw`
  while `emptyPath('dist/x.js?raw')` truncated the unrelated `dist/x.js`,
  so a caller that ensured then emptied one spelling destroyed a different file.
  Every function in both families strips a `?query` suffix before it inspects or touches the disk,
  and returns the spelling it was given.
  Commit `47ae23a`.
- `normalize` and `join` keep the trailing slash `node:path/posix` returns for a relative path that resolves to `.`.
  `findRoot` resolves a relative `cwd` against the process working directory before walking,
  so it returns an absolute root and `RootNotFoundError.startDir` instead of stopping at `.`.
  `MISE_MONOREPO` matches TOML-equivalent `[monorepo]` table headers with whitespace inside the brackets.
  Commit `5aff80b`.

## 0.2.2

### Patch changes

- First release of `@monochromatic-dev/fs-path-core` through `npm-publish.yml`,
  so it carries npm provenance and validates the package's new trusted publisher.
  0.2.1 under this name was the first,
  manual publish after the rename from `@monochromatic-dev/module-fs-path`,
  which is now deprecated.
  The public API is unchanged.

## 0.2.1

### Patch changes

- Update repository metadata after the transfer to `Aquaticats/Monochromatic`.
  Publish through `npm-publish.yml` to validate the new npm trusted publisher.
  The public API is unchanged.

## 0.2.0

### Minor Changes

- Root discovery is one walker driven by marker values.
  `findRoot({ marker, cwd?, fs? })` and `findRootCached({ marker, cwd? })` replace `findMiseMonorepoRoot`,
   `findGitRepoRoot`,
   `findPnpmWorkspaceRoot`,
   `findPackageRoot`,
   and their cached variants.
  Shipped markers:
   `MISE_MONOREPO`,
   `GIT_REPOSITORY`,
   `PNPM_WORKSPACE`,
   and the factories `packageNamed`,
   `fileNamed`,
   `directoryNamed`;
   a custom marker is one `{ name, matches }` object.
  Every failed walk rejects with `RootNotFoundError`,
   which carries `marker` and `startDir`;
   `GitRepositoryRootNotFoundError` is gone.
  `createMemoryRootFilesystem({ files, directories, links })` builds a `RootFilesystem` over a tree held in memory,
   for tests and callers without a disk;
   the `RootFilesystem` and `RootMarker` types and the `ABSENT` sentinel are exported.
  `findRootCached` memoises per marker name and start directory,
   resolved at call time,
   so a caller that names its directory never receives another directory's answer.
  Package-root discovery moved to the root entry as `packageNamed`;
   `./node` now ships only the ensure and empty helpers.
  The `[monorepo]` header in `mise.toml` now matches through CRLF line endings,
   trailing spaces,
   and a trailing comment.
  `PNPM_WORKSPACE` accepts only a regular file named `pnpm-workspace.yaml`,
   where the old finder accepted any entry.
  Commit `80302aa`.

## 0.1.0

### Minor Changes

- First release.
  The root entry is platform-neutral (POSIX path operations and the mise,
   git,
   and pnpm root finders) and runs under Node,
   Bun,
   and browsers,
   where root discovery reads the origin private file system.
  `ensureDir`,
   `ensureFile`,
   `ensurePath`,
   `emptyDir`,
   `emptyFile`,
   `emptyPath`,
   `removeEmptyFilesInDir`,
   `findPackageRoot`,
   and `findPackageRootCached` ship from `@monochromatic-dev/module-fs-path/node`.
  Backends are chosen by export condition through `package.json` `imports`;
   neither built artifact contains a dynamic `import()`,
   and `happy-opfs` is no longer a dependency.
  `normalize` is public and delegates to `node:path/posix` under the `node` condition;
   `dirnameFallback`,
   `joinFallback`,
   and `resolveFallback` are no longer exported.
  `ensureDir` and `ensureFile` now grant the owner read and write bits
   when repairing an inaccessible path instead of setting mode `0o006`.
  `findMiseMonorepoRoot` now matches a `[monorepo]` header on the first line of `mise.toml`
   and on a last line without a trailing newline.
  Commit `bbb3954`.
