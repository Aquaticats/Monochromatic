import {
  nodeConfig,
  type NodeFlavorConfigs,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node builds for the standing service.

 One bundle sits at the committed `bundle/node/` path Claude Code and systemd run,
 and one sits in gitignored `dist/final/node/` where this package's built-artifact tests import it.
 */
const config: NodeFlavorConfigs = [
  nodeConfig({
    outputDir: 'bundle/node',
    outputOverrides: { codeSplitting: false, },
  },),
  nodeConfig({
    outputDir: 'dist/final/node',
    outputOverrides: { codeSplitting: false, },
  },),
];

export default config;
