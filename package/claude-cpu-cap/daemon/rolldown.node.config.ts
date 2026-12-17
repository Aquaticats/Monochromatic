import {
  type NodeFlavorConfigs,
  perEntryNodeConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build for the watcher daemon: the library entry the tests read and the watcher bundle the service runs.

 Each entry is one self-contained file with only node built-ins external, so the installed copy of `cpu-watch.mjs`
 runs without this checkout's node_modules or source tree and its tests run against the same bundled output.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/cpu-watch.ts',
    './src/install.ts',
  ],
},);

export default config;
