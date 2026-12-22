import {
  type NodeFlavorConfigs,
  perEntryNodeConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node-side rolldown build for `@monochromatic-dev/terminal-recording-recorder`.

 Two self-contained entries: the library (`src/index.ts`) and the CLI
 (`src/cli.ts`, the `terminal-recorder` bin and the in-container entry the
 host command stages as `recorder.mjs`). Workspace packages are bundled;
 `node-pty` stays external and is loaded at run time inside the recording
 container from `/recording/node_modules/node-pty`.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/cli.ts',
  ],
},);

export default config;
