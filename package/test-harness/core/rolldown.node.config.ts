import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build with the platform-neutral root entry plus the Node-only
 `scratch-root` subpath that gives tests a directory for fixtures.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    index: './src/index.ts',
    'scratch-root': './src/scratch-root.ts',
  },
},);

export default config;
