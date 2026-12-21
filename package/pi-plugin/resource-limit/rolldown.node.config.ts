import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Build the Pi extension and its launchers from the same checkout.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    'index': './src/index.ts',
    'session-launcher': './src/session-launcher.ts',
    'process-shell': './src/process-shell.ts',
  },
},);

export default config;
