import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node bundle of the commands and sentences a program installing a user unit uses.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    index: './src/index.ts',
  },
},);

export default config;
