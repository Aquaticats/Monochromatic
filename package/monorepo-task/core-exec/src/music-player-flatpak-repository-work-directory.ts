/**
 Cleaning up the throwaway GnuPG home and work directory of one release run.

 @module
 */

import { rm, } from 'node:fs/promises';

import { stopGnupgAgent, } from './music-player-flatpak-repository-gpg.ts';

/**
 Stop the throwaway GnuPG agent and remove this run's work directory.

 @param gnupgHome - throwaway GnuPG home

 @param workDirectory - this run's work directory

 @example
 ```ts
 await cleanupWorkDirectory({ gnupgHome, workDirectory });
 ```
 */
export async function cleanupWorkDirectory({
  gnupgHome,
  workDirectory,
}: {
  readonly gnupgHome: string;
  readonly workDirectory: string;
}): Promise<void> {
  await stopGnupgAgent(gnupgHome,);
  await rm(
    workDirectory,
    {
      recursive: true,
      force: true,
    },
  );
}
