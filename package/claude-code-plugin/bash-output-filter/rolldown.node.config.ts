import {
  perEntryNodeConfig,
  type NodeFlavorConfigs,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Build config for bash-output-filter, built via {@link perEntryNodeConfig}.

 The entry targets the tracked `bundle/node/` directory because committed
 plugin bundles live there, not gitignored `dist/`; see
 `doc/decision/gitignore-negations.md`.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: ['./src/index.ts',],
  outputDir: 'bundle/node',
},);

export default config;
