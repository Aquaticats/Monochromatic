/**
 The copy of the player's test songs that a step of `.github/actions/music-player-windows-tests/action.yml` opens.

 @module
 */

import { cp, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Copies the desktop crate's `fixture` folder into the runner's temporary folder.

 The player leaves its cache folder in every folder of music it opens, and the checkout's own folder is what the tests
 after these steps read: on 2026-12-31 two tests of the audio readers failed over that cache folder.

 @param appFolder - Desktop crate folder that holds the songs

 @param runnerTemp - Runner's temporary folder the copy goes into

 @param name - Copy's folder name, one for each step so no two share a cache folder

 @returns Path of copy, for handing to player

 @example
 ```ts
 const music = await copyOfTheTestSongs({ appFolder, runnerTemp, name: 'music-player-fixture-copy', });
 ```
 */
export async function copyOfTheTestSongs({
  appFolder,
  runnerTemp,
  name,
}: {
  readonly appFolder: string;
  readonly runnerTemp: string;
  readonly name: string;
},): Promise<string> {
  /**
   The copy's path.
   */
  const music = join(
    runnerTemp,
    name,
  );
  await cp(
    join(
      appFolder,
      'fixture',
    ),
    music,
    { recursive: true, },
  );
  return music;
}
