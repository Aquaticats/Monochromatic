import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build with the platform-neutral root entry plus the `./node` subpath
 entry that ships the file sink and the `./scratch-parent` subpath entry that
 locates a tool's scratch parent. Code the entries share (the sink and its
 static `node:fs/promises` import, and the ancestor search) lands in hashed
 chunks. Rolldown's `node` platform resolves the `#default-sinks` import map
 entry through the `node` condition, so the root entry inlines the Node
 default sink list.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: [
    './src/index.ts',
    './src/node.ts',
    './src/scratch-parent.ts',
  ],
},);

export default config;
