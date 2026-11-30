import {
  type NodeFlavorConfigs,
  perEntryNodeConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 The program the unit runs, and the entry the package's tests read.
 The unit's copy is one built file, so `/etc` holds one script and nothing resolves against this checkout.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/bin/repair.ts',
  ],
},);

export default config;
