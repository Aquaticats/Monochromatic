import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Build the library and the single command, including `mvm scan-a-branch`.
 The shared launcher plugin follows the checkout's `bin` to the local source
 and emits the separate built program named by `publishConfig.bin`.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: [
    './src/index.ts',
    './src/cli.ts',
  ],
},);

export default config;
