import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node-side rolldown build for cli-fy.
 
 The bin entry is `src/index.ts`. `src/coerce.ts` and `src/resolve.ts` are additional
 entries so the unit tests import built output, as the testing standard requires.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: [
    './src/index.ts',
    './src/coerce.ts',
    './src/resolve.ts',
  ],
},);

export default config;
