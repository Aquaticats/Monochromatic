import {
  defineConfig,
  type RolldownOptions,
} from 'rolldown';
import { join, } from 'node:path';

import { ELECTRON_BUILD_FOLDER, } from '@monochromatic-dev/electron-infra-core/ts/build-folder.ts';

/**
 Build config for package-local Node tools.
 
 @example
 ```ts
 console.log(toolConfig.output);
 ```
 */
const toolConfig: RolldownOptions = defineConfig({
  input: [
    './src/build-stage.ts',
    './src/wayland-boundary-test.ts',
  ],
  platform: 'node',
  transform: { target: 'node22', },
  external: [
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Anchored protocol prefix test for node builtins; input is one bare import specifier; no repetition, no backtracking.
    /^node:/u,
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Anchored literal name test keeping the electron runtime external; input is one bare import specifier; no repetition, no backtracking.
    /^electron(?:\/|$)/u,
  ],
  output: {
    dir: join(
      ELECTRON_BUILD_FOLDER,
      'tools',
    ),
    format: 'es',
    entryFileNames: '[name].mjs',
    chunkFileNames: '[name]-[hash].mjs',
    // Never cleaned here: the whole-app build writes into a new folder and removes what it did not make
    // once the new files are in place (`src/build-the-app.ts`).
    cleanDir: false,
    minify: {
      codegen: true,
      compress: false,
      mangle: false,
    },
  },
});

export default toolConfig;
