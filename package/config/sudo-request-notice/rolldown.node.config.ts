import {
  type NodeFlavorConfigs,
  perEntryNodeConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 The program sudo's login step starts, and the entry the package's tests read.
 The installed copy is one built file beside the notification library, so nothing resolves against this checkout.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/bin/show-sudo-request.ts',
  ],
},);

export default config;
