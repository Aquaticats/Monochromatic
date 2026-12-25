import { join, } from 'node:path';

import {
  copiedAssetsPlugin,
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build for `config-rolldown`.

 Builds the three source entry points a consumer imports into the published
 `dist/final/node` bundles with declarations, while the workspace `exports` keep
 resolving those same subpaths to TypeScript source so every package in this
 repository builds without a build of this package first.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    index: './src/index.ts',
    'index.node': './src/index.node.ts',
    'index.client': './src/index.client.ts',
    'build-beside-and-move-in': './src/build-beside-and-move-in.ts',
  },
  extraPlugins: [
    // The client flavor resolves `canvg` beside its own module file, so the
    // published output carries that plain JavaScript stub beside the bundle.
    copiedAssetsPlugin({
      files: [{
        source: join(
          import.meta.dirname,
          'src',
          'stub',
          'canvg.mjs',
        ),
        fileName: 'stub/canvg.mjs',
      },],
    },),
  ],
},);

export default config;
