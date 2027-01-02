import {
  type NodeFlavorConfigs,
  perEntryNodeConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node builds of the standing service and of the command that installs its systemd user units.

 The bundle sits at the committed `bundle/node/` path Claude Code, systemd and a person's install command run, and the same
 entries sit in gitignored `dist/final/node/` where this package's built-artifact tests import them.
 */
const config: NodeFlavorConfigs = [
  ...perEntryNodeConfig({
    entries: [
      './src/index.ts',
      './src/install-the-hooks-service.ts',
    ],
    outputDir: 'bundle/node',
    outputOverrides: { codeSplitting: false, },
  },),
  ...perEntryNodeConfig({
    entries: [
      './src/index.ts',
      './src/install-the-hooks-service.ts',
    ],
    outputDir: 'dist/final/node',
    outputOverrides: { codeSplitting: false, },
  },),
];

export default config;
