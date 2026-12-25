import {
  defineConfig,
  type RolldownOptions,
} from 'rolldown';
import { join, } from 'node:path';

import { ELECTRON_BUILD_FOLDER, } from '@monochromatic-dev/electron-infra-core/ts/build-folder.ts';

/**
 Preload bundle config: Electron's sandboxed preload runtime loads CommonJS
 only, so this is the one CJS island in the package. `main.ts` and
 `build-stage.ts` reference the output as `preload.cjs`, so the entry
 filename template pins that exact name.
 
 @example
 ```ts
 console.log(preloadConfig.output);
 ```
 */
const preloadConfig: RolldownOptions = defineConfig({
  input: ['./src/preload.ts',],
  platform: 'node',
  transform: { target: 'node22', },
  external: [
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Anchored protocol prefix test for node builtins; input is one bare import specifier; no repetition, no backtracking.
    /^node:/u,
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Anchored literal name test keeping the electron runtime external; input is one bare import specifier; no repetition, no backtracking.
    /^electron(?:\/|$)/u,
  ],
  output: {
    // Own subdir per bundling config, so a config-level clean can never
    // delete a sibling config's output; build:stage assembles dist/app.
    dir: join(
      ELECTRON_BUILD_FOLDER,
      'preload',
    ),
    format: 'cjs',
    entryFileNames: '[name].cjs',
    // Never cleaned here: the whole-app build writes into a new folder and removes what it did not make
    // once the new files are in place (`src/build-the-app.ts`).
    cleanDir: false,
    minify: {
      codegen: true,
      compress: false,
      mangle: false,
    },
  },
},);

export default preloadConfig;
