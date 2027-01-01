import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build for the player page library: exports the path check, cast
 validation, error messages and player options the unit tests cover.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: { index: './src/index.ts', },
},);

export default config;
