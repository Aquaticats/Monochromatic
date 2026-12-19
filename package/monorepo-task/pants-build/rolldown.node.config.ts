import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node-side rolldown build for the sandbox dependency manifest tool.

 The command line entry and the library surface land under `dist/final/node/`
 as `.mjs`, preserving the shebang on the command line entry. Node runs the
 TypeScript source directly too, so a fresh checkout without built artifacts
 still has both commands.
 node-only (node:fs/node:path; no browser bindings).
 `package.json#bin` resolves to the built file for normal shell use.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: [
    './src/generate.ts',
    './src/index.ts',
  ],
},);

export default config;
