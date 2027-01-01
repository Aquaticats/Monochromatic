import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build configuration: a single `src/index.ts` entry that re-exports the
 omission marker, context truncation, refusal size reading, evidence
 shrinking, and whole-message fitting. Consumers import source through the
 `./ts` subpath (ST3), so no per-module bundle entries exist.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: [
    './src/index.ts',
  ],
},);

export default config;
