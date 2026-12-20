import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build for the session-transcript record layer and its request-log check command.

 The command entry lands as a launcher for `src/cli.ts`; its published copy is
 emitted under `dist/final/node/cli.published.mjs`.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: [
    './src/index.ts',
    './src/cli.ts',
  ],
},);

export default config;
