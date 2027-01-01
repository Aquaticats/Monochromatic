import {
  clientConfig,
  type ClientFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.client.ts';
import { join, } from 'node:path';

import { SITE_BUILD_FOLDER, } from './src/build/site-build-folder.ts';

/**
 Client-side browser bundle config for the SSG.
 Bundles all client-side scripts (syntax highlighting, etc.)
 into `dist/client/index.js`.
 */
const config: ClientFlavorConfig = clientConfig({
  input: [
    './src/client/index.ts',
  ],
  // `dist/client`, or `client` in the folder a whole-site build collects in.
  outputDir: join(
    SITE_BUILD_FOLDER,
    'client',
  ),
},);

export default config;
