import {
  nodeConfig,
  type NodeFlavorConfig,
  nodeExternal,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node-side rolldown build for the library surface the unit tests load.

 Every dependency stays external so a test and the bundle share one instance of
 each workspace package, and sharp keeps resolving its native binary from the
 package's own `node_modules`.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    index: './src/library-surface.ts',
  },
  external: [
    ...await nodeExternal({ alwaysBundle: [], },),
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Anchored literal name test keeping sharp external so it resolves its native binary from the package tree; input is one bare import specifier; no repetition, no backtracking.
    /^sharp(?:\/|$)/u,
  ],
},);

export default config;
