# `@deck.gl/layers` 10.0.0 imports `apache-arrow` without declaring it, so under a strict pnpm layout a bundle prints an unresolved import

## Symptom

Bundling anything that imports `@deck.gl/layers` 10 prints this once per run,
here from rolldown 1.6.0 writing the report of `deps-cube`:

```text
[UNRESOLVED_IMPORT] Could not resolve 'apache-arrow' in .../@deck.gl/layers/dist/bitmap-layer/bitmap-layer-mapping.js
 7 │ import { DataType, Field, FixedSizeList, Float64, Float32, makeData, makeVector } from 'apache-arrow';
   │                                                                                        Module not found, treating it as an external dependency
```

The bundle is still written,
and a page that draws no bitmap with an image mapping works.
A program that loads the mapping module gets the error itself:

```text
ERR_MODULE_NOT_FOUND Cannot find package 'apache-arrow'
```

Both need a layout in which a package reaches only what it declares,
such as this repository's `hoist: false`.
With pnpm's default hoisting the import resolves by accident.

## Root cause

1.  The bitmap layer loads its mapping module only when an image mapping is given
    ([`bitmap-layer-mesh.ts:60`](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/layers/src/bitmap-layer/bitmap-layer-mesh.ts#L60)):

    ```ts
    // modules/layers/src/bitmap-layer/bitmap-layer-mesh.ts
    const {createMappedBitmapMesh} = await import('./bitmap-layer-mapping');
    ```

    So Node loads `@deck.gl/layers` without meeting the import,
    while a bundler follows it at build time.

2.  The mapping module imports `apache-arrow`
    ([`bitmap-layer-mapping.ts:9`](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/layers/src/bitmap-layer/bitmap-layer-mapping.ts#L9)):

    ```ts
    // modules/layers/src/bitmap-layer/bitmap-layer-mapping.ts
    import {DataType, Field, FixedSizeList, Float64, Float32, makeData, makeVector} from 'apache-arrow';
    ```

    and the mesh module imports it twice more
    ([line 85](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/layers/src/bitmap-layer/bitmap-layer-mesh.ts#L85) and [line 129](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/layers/src/bitmap-layer/bitmap-layer-mesh.ts#L129)).

3.  The manifest names it under neither `dependencies` nor `peerDependencies`
    ([`modules/layers/package.json:48-64`](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/layers/package.json#L48-L64)).
    `@deck.gl/core` beside it does,
    as an optional peer
    ([`modules/core/package.json:82-89`](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/core/package.json#L82-L89)):

    ```json
    "peerDependencies": {
      "apache-arrow": ">=17.0.0"
    }
    ```

A first reading here was that the package's entry loads the import,
so that every import of `@deck.gl/layers` would fail in Node.
The strict folder of "Verification" disproved it:
`import('@deck.gl/layers')` loads there.

## Verification

Under test on 2026-12-26:
`@deck.gl/layers` 10.0.0-rc.3 installed by pnpm 12.29.0 and run by Node 26.15.1.
The manifest and the import of 10.0.0 were read in its published archive and at the tag `v10.0.0`,
and are the same.

```sh
# in an empty folder whose package.json depends on @deck.gl/core and @deck.gl/layers 10.0.0-rc.3,
# @luma.gl/core, @luma.gl/engine and @luma.gl/shaders 10.0.7, and @loaders.gl/core 5.0.11
printf "packages: ['.']\nhoist: false\nautoInstallPeers: false\n" > pnpm-workspace.yaml
pnpm install --ignore-scripts
node --input-type=module --eval "await import('@deck.gl/layers'); console.log('entry loads')"
node --eval "import(require('fs').realpathSync('node_modules/@deck.gl/layers') + '/dist/bitmap-layer/bitmap-layer-mapping.js').then(() => console.log('mapping loads'), (error) => console.log(error.code))"
```

What works:

- the entry of `@deck.gl/layers` in every layout;
- the mapping module with pnpm's default hoisting;
- the mapping module under `hoist: false` once `apache-arrow` is declared for the package.

What fails:

- the mapping module under `hoist: false`,
  with `ERR_MODULE_NOT_FOUND`;
- a bundle of the package under `hoist: false`,
  with the warning of "Symptom".

## Verified workarounds

1.  Declare the dependency for the package,
    which is what `pnpm-workspace.yaml` does:

    ```yaml
    # pnpm-workspace.yaml
    packageExtensions:
      '@deck.gl/layers':
        dependencies:
          'apache-arrow': '>=17.0.0'
    ```

    With it the report of `deps-cube` is written without a warning.
    Tradeoff:
    the range is copied from `@deck.gl/core` and has to follow it by hand,
    and the entry stays until a release declares the package itself.

## What does not work

- Listing `apache-arrow` in the package that uses deck.gl,
  when pnpm's store is shared between projects (`virtualStoreType: global`,
  as here).
  `@deck.gl/layers` then lives outside the project,
  and the mapping module still fails with `ERR_MODULE_NOT_FOUND`.
  With the store inside the project it does work,
  because Node looks in every folder above the package and meets the project's own `node_modules`.
- Bundling the builds without WebGPU (`visgl:webgl-only`).
  They hold the same import.
- Silencing the warning in the bundler.
  The output would then hide any other import that stops resolving.

## Upstream filing decision

Nothing is filed.
`.out-of-scope/` holds no entry for deck.gl.
Written by Claude on 2026-12-26.

1.  **Is it really upstream's fault?**
    Yes:
    the package imports what its manifest does not name.
2.  **Can upstream fix it?**
    Yes,
    with one entry in one manifest.
3.  **Are they supporting this use case?**
    Partly.
    Their own install uses Yarn's `node-modules` linker,
    where the import resolves,
    and nothing read here names strict layouts.
4.  **Would the repo welcome our contribution?**
    `CONTRIBUTING.md` says "PRs and bug reports are welcome".
    It closes a first pull request whose author did not share the finding on an issue first,
    so this would be an issue alone.
    It names no rule about reports written with AI assistance.
5.  **Will they likely fix it?**
    No sign against it.
    Searches of issues and pull requests for `apache-arrow layers`,
    `apache-arrow undeclared dependency`,
    `undeclared dependency` and `bitmap-layer-mapping` returned no report of it on 2026-12-26,
    and the manifest on `master` that day did not name the package either.
6.  **Have we prototyped a minimal fix?**
    The workaround is the same change made from outside:
    the declaration alone makes the failing import load.
    It was not run inside their own build.

A search of the repository for `VOUCHED` found no trust list on that day.
Posting puts a person's account in front of strangers,
a report judged low-effort can count against that person,
and whether to post is theirs to decide.
Not run,
and owed before anyone posts:
the reproduction on 10.0.0 itself and a public reproduction repository with a failing workflow.

Do not file as-is:

~~~markdown
Title: [Bug] @deck.gl/layers imports apache-arrow without declaring it

### Description

`@deck.gl/layers` 10 imports `apache-arrow` in [bitmap-layer-mapping.ts](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/layers/src/bitmap-layer/bitmap-layer-mapping.ts#L9) and [bitmap-layer-mesh.ts](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/layers/src/bitmap-layer/bitmap-layer-mesh.ts#L85), but its [package.json](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/layers/package.json#L48-L64) lists it under neither `dependencies` nor `peerDependencies`. `@deck.gl/core` [declares it](https://github.com/visgl/deck.gl/blob/40de49956d41f7aa9d5093dd6ea915915185b2a8/modules/core/package.json#L82-L89) as an optional peer.

### Expected Behavior

The import resolves in layouts where a package reaches only what it declares, such as pnpm with `hoist: false`.

### Steps to Reproduce

Install `@deck.gl/core` and `@deck.gl/layers` with pnpm and `hoist: false`, then bundle `import {ScatterplotLayer} from '@deck.gl/layers'`. The bundler reports that `apache-arrow` cannot be resolved from `dist/bitmap-layer/bitmap-layer-mapping.js`. Loading that file in Node fails with `ERR_MODULE_NOT_FOUND`.

### Suggested fix

Give `modules/layers/package.json` the same optional peer `modules/core/package.json` has.
~~~
