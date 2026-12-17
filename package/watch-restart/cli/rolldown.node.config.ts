import {
  type NodeFlavorConfigs,
  perEntryNodeConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node-side rolldown build for `@monochromatic-dev/watch-restart-cli`.

 Two self-contained entries: the library (`src/index.ts`, emitted as `index.mjs`, the `.` export)
 and the CLI (`src/cli.ts`, emitted as `cli.mjs`, the `watch-restart` bin).
 `package.json#bin` points at `dist/final/node/cli.mjs`, so the published tarball ships a
 JavaScript command Node runs from `node_modules`; the build injects the Node shebang
 because the manifest's bin names that output.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/cli.ts',
  ],
},);

export default config;
