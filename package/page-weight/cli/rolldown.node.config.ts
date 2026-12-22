/**
 Node-side rolldown build for `@monochromatic-dev/page-weight-cli`.

 Builds the command at `src/index.ts` into `dist/final/node/index.mjs`, the
 `page-weight` bin, and each module the unit tests import into its own bundle
 beside it. The source already starts with the Node shebang, which the build
 keeps.
 */
import {
  type NodeFlavorConfigs,
  perEntryNodeConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 One self-contained Node bundle per entry, all into `dist/final/node`.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/collect.ts',
    './src/html.ts',
    './src/resolve.ts',
    './src/size.ts',
    './src/url-detect.ts',
  ],
},);

export default config;
