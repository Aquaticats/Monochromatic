import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node-side rolldown build for `deps-cube`.
 
 The library re-exports (`src/index.ts`) and the CLI
 (`src/cli.ts`) land under `dist/final/node/` as `.mjs` (via
 the shared config's `fixedExtension: true`). `package.json#bin`
 points at `dist/final/node/cli.mjs` so the bin runs without a
 source-time TypeScript loader.

 The separate `src/range-verification.ts` entry exposes the range regression
 boundaries without initializing browser dependencies from the normal library entry.
 
 `src/exports-for-built-artifact-tests.ts` is the built entry the unit tests
 import so they exercise built output instead of sibling source.

 The browser-side `src/script/controller.ts` is NOT a rolldown entry:
 it is bundled at run time by rolldown inside `render-html.ts`,
 with the source path resolved from `PACKAGE_ROOT`. The package's
 `src/` is shipped via `files: ["src"]` so the runtime bundler can
 still see the controller source after a build.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    'index': './src/index.ts',
    'cli': './src/cli.ts',
    'range-verification': './src/range-verification.ts',
    'exports-for-built-artifact-tests': './src/exports-for-built-artifact-tests.ts',
  },
},);

export default config;
