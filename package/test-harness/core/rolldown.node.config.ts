import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build with the platform-neutral root entry plus the Node-only
 `scratch-root` subpath that gives tests a directory for fixtures and the
 `fuzz-run-count` subpath that reads one fuzz run budget from the environment.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    index: './src/index.ts',
    'scratch-root': './src/scratch-root.ts',
    'fuzz-run-count': './src/fuzz-run-count.ts',
  },
},);

export default config;
