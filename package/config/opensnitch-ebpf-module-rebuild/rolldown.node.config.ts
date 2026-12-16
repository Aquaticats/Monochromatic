import {
  type NodeFlavorConfigs,
  perEntryNodeConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 The program the pacman hook runs, and the entry the package's tests read.
 The installed copy is one built file, so `/usr/lib` holds one script and nothing resolves against this checkout.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/bin/rebuild.ts',
  ],
},);

export default config;
