# @monochromatic-dev/config-rolldown

Shared raw-rolldown build configuration for Monochromatic packages.
Successor to `@monochromatic-dev/config-tsdown`;
see `doc/planning/tsdown-removal.md` for the migration record
and `doc/philosophy/tool-choices.md` for the bundler decision.

## Pi dependency trust

PJJ:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Flavors

- `./.ts`:
  neutral (browser-compatible) library builds,
  declarations via `rolldown-plugin-dts` with the `oxc` generator,
  output `dist/final/neutral/[name].mjs`.
- `./.node.ts`:
  Node library,
   CLI,
   and plugin builds,
  same declaration setup,
  output `dist/final/node/[name].mjs`.
  `perEntryNodeConfig` builds each input as its own self-contained bundle
  so committed and published bundles keep stable names and no shared chunks.
- `./.client.ts`:
  self-contained browser scripts,
  no declarations,
  output `dist/client/[name].js`.

AP5:
Client-side bundling packages:
add `rolldown.client.config.ts` extending `@monochromatic-dev/config-rolldown/.client.ts`,
a `build:js:client` task,
and this package as a devDependency.

## Behavior notes

- Import attributes are enabled through `experimental.importAttributes`,
  so `with { type: 'text' }` loads text assets such as CSS without a plugin
  (rolldown 1.3.0 and later).
- Externalization reads the consuming package's `package.json` at build time:
  declared dependencies and peer dependencies stay external
  unless a bundle pattern forces them inline;
  undeclared bare imports (transitives of inlined workspace source) bundle by
  omission so artifacts stay self-contained outside the monorepo.
- Bin-targeted entry chunks of Node builds get `#!/usr/bin/env node`
  injected at byte 0 (`bin-shebang.ts`) when the emitted chunk has no shebang,
  so a built CLI can never fall through to `/bin/sh`;
  a shebang already present is a user error and is left untouched.
  A `bin` entry pointing at output a build does not emit is ignored here,
  typo detection is not this plugin's job.
- A Node build into `dist/final/node` writes a command chunk whose manifest `bin` names
  TypeScript source as a launcher that imports that source
  (`the-command-runs-the-source-beside-it.ts`).
  A launcher carries a marker comment,
  starts the source after setting the process's script
  argument,
  and re-exports the source's names when the chunk exported any,
  so a shim an older
  install wrote still reaches the source beside the build.
- A Node build into `dist/final/node` whose manifest `bin` names the built file adds a start-time
  guard to the command chunk (`the-command-names-a-stale-built-copy.ts`).
  The guard hashes the package source modules the build bundled,
  compares their digest at start,
  and writes a warning on standard error naming the built file and its rebuild task when the source
  changed since the build.
  It is silent when the package was installed without its source.
- A family library build (`familyLibraryNodeConfig`) refuses to run
  under a bundler other than the version its checkout installs
  (`checkout-bundler.ts`):
  the build runs whichever `rolldown` comes first on `PATH`,
  and another checkout's version emits different bytes,
  under a pipeline digest that then names a build this checkout cannot reproduce.
  Family configs list the library build first,
  so the refusal stops the runner builds listed after it.
- Targets come from Browserslist through `browserslistTargets`,
  formatted as rolldown engine strings
  (rolldown rejects raw Browserslist queries).
- A Node flavor build never deletes a file of its output directory before it has the file to put there.
  `nodeConfig` hands the bundler a staging directory beside the output directory
  (`<parent>/.<name>.building`) and `atomicOutputDirectoryPlugin` renames one staged file into place per emitted name,
  shared chunks and assets first and entry chunks last,
  in the ordered `post` group of `writeBundle`.
  So every path under the output directory resolves to one whole file at every instant of a build:
  the previous build's,
  or this one's.
  A build that dies before its write phase leaves the output directory untouched and its
  staging directory behind for the next build of the same package to clear.
  Rolldown's own watch message names where it wrote,
  so it reads `√ Rebuilt dist/final/.node.building in 408.00 ms.`,
  while by the time it prints the files are reachable under `dist/final/node`.
  Files this build did not emit are removed once the new ones are in place,
  which is the end state `output.cleanDir` produced;
  a consumer that sets `cleanDir: false` keeps that removal off,
  which is how a second config writing into a shared output directory leaves its sibling's files alone.
- `perEntryNodeConfig` builds one config per entry.
  Every config of one output directory stages into a folder of its own,
  inside the shared staging directory (`<parent>/.node.building/<chunk name>`),
  then renames each emitted file into place.
  A folder per config is what keeps that safe:
  a config clears its folder in `buildStart` and moves its files out in `writeBundle`,
  so a shared folder would let one config delete files another staged.
  The shared staging directory itself is removed by the last config to settle,
  and a config that finds it still holding a sibling's folder leaves it.
  Raw rolldown's `output.cleanDir` stays off there,
  because it is per-config and not watch-safe:
  a config cleaning the shared output directory would delete its siblings' files.
  Nothing removes a file an earlier build emitted and this one does not,
  so a stale bundle stays until something deletes it.
- A Node,
  neutral or client build refuses any bare import it would bundle when that import does not resolve
  (`bundle-import-resolution.ts`).
  The error names the importing file,
  the package that was not found,
  and `mise exec -- pnpm install --offline --frozen-lockfile`,
  the command that links missing workspace packages.
  Imports externalized by `NODE_ALWAYS_EXTERNAL` or declared dependencies stay untouched.
  The check runs in a post `resolveId` hook and raises before output is generated,
  so a failed build leaves no bundle carrying a stubbed unresolved import.
  Only imports written in this repository are asked about:
  an installed package may import something optional and handle its absence.
- The client and neutral flavors' default configs still set `output.cleanDir: true` and write their files in place;
  no command the repository installs runs from `dist/client` or `dist/final/neutral`.
