import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build for the plasmoid installer helpers, emitted under `dist/final/node`
 so unit tests import built output rather than sibling source files.

 @example
 ```ts
 export default config;
 ```
 */
const config: NodeFlavorConfig = nodeConfig({
  input: ['./src/index.ts',],
  external: [
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Anchored protocol prefix test for node builtins; input is one bare import specifier; no repetition, no backtracking.
    /^node:/u,
  ],
},);

export default config;
