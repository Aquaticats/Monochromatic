/**
 Node build for the CLI and the internal entry the unit tests read.

 The CLI entry lands at `dist/final/node/index.mjs` as a launcher for the
 source `bin` in `package.json`. The second entry carries the internals the
 unit tests exercise so they import built output instead of sibling source.
 */
import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Rolldown configuration for the CLI entry and the built-artifact test entry.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    'index': './src/index.ts',
    'exports-for-built-artifact-tests': './src/exports-for-built-artifact-tests.ts',
  },
},);

export default config;
