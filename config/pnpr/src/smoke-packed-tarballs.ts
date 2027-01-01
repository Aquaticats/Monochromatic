import { basename, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  packDirectories,
  tarballsIn,
} from './packed-tarball-directories.ts';
import { smokeTestPackedTarballs, } from './smoke-packed-tarball.ts';

//region Run

/**
 Logger for the packed-tarball smoke-test command.
 */
const moduleLogger = tagged({ tag: 'pnpr-smoke-packed-tarballs', },);

/**
 Smoke-tests every packed tarball and exits non-zero when one cannot be installed, imported, or started outside the workspace.

 @throws Error when no tarball directory can be found or any tarball fails its smoke test.
 */
async function smokePackedTarballs(): Promise<void> {
  /**
   Pack directories selected by the environment.
   */
  const directories = await packDirectories();
  /**
   Every tarball to smoke-test.
   */
  const tarballs = await tarballsIn({ directories, },);
  await smokeTestPackedTarballs({ tarballs, },);
  for (const tarball of tarballs) {
    moduleLogger.info(`smoke-tested ${basename(tarball,)}`,);
  }
  moduleLogger.info(`smoke-tested ${tarballs.length} packed tarball(s)`,);
}

await smokePackedTarballs();

//endregion Run
