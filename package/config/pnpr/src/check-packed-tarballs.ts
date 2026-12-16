import { basename, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { inspectPackedTarball, } from './packed-tarball.ts';
import {
  packDirectories,
  tarballsIn,
} from './packed-tarball-directories.ts';

//region Run

/**
 Logger for the packed-tarball check command.
 */
const moduleLogger = tagged({ tag: 'pnpr-packed-tarballs', },);

/**
 Inspects every packed tarball and exits non-zero when one names an entry file its archive lacks.

 @throws Error when no tarball directory can be found or any tarball fails inspection.
 */
async function checkPackedTarballs(): Promise<void> {
  /**
   Pack directories selected by the environment.
   */
  const directories = await packDirectories();
  /**
   Every tarball to inspect.
   */
  const tarballs = await tarballsIn({ directories, },);
  await Promise.all(tarballs.map(async function inspectOne(tarball,) {
    await inspectPackedTarball({ tarball, },);
    moduleLogger.info(`checked ${basename(tarball,)}`,);
  },),);
  moduleLogger.info(`checked ${tarballs.length} packed tarball(s)`,);
}

await checkPackedTarballs();

//endregion Run
