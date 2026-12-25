import {
  nodeConfig,
  type NodeFlavorConfigs,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build with the public module entry and the committed launcher bundle.

 The module entry stays in the ignored `dist/final/node` folder.
 The launcher CLI entry targets the tracked `bundle/node/` folder, because every
 `pi`, `pnpm` and `node` of this repository starts through the committed bundle
 in a checkout, without a build step; its manifest `bin` names that file.
 */
const config: NodeFlavorConfigs = [
  nodeConfig({ outputDir: 'dist/final/node', },),
  nodeConfig({
    input: { bin: './src/bin/launcher.ts', },
    outputDir: 'bundle/node',
  },),
];

export default config;
