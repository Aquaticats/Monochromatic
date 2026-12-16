import {
  perEntryNodeConfig,
  type NodeFlavorConfigs,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build configuration. Two entries, each its own self-contained bundle:
 `src/index.ts` re-exports every core module (constants, thinking-level map,
 listing mapping, the generated recording, listing fetch), so the package emits
 `dist/final/node/index.mjs`;
 `src/listing-recording-writer.ts` is the build step that writes the recording,
 emitted separately because no consumer imports it and its unit test drives the
 built artifact rather than the source.
 Per-entry builds (rather than one two-entry build) keep the shared mapping out
 of a content-hashed chunk, so both output files keep stable names.
 Consumers import source through the `./ts` subpath (ST3), so no per-module
 bundle entries exist. This package has no Pi and no DSH dependencies.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/listing-recording-writer.ts',
  ],
},);

export default config;
