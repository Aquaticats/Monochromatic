/**
 Gathers on the host the files a guest is given.

 @packageDocumentation
 */

import {
  copyFile,
  cp,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import {
  host,
  librariesOf,
  placeInGuestFolder,
} from '@monochromatic-dev/imitated-storage-core/ts';


/**
 The C library's own files, which go into the guest beside the app.
 */
const C_LIBRARIES: readonly string[] = [
  'ld-linux-x86-64',
  'libc',
  'libm',
  'libgcc_s',
];

/**
 Puts the app, the programs it needs, their libraries and these sources into one folder.

 @param stage - folder to fill

 @param app - the release app's binary

 @param compositor - the nested compositor's binary

 @param sources - folder of these sources, ending in a slash

 @example
 ```ts
 await stageGuestFiles({ stage: '/home/a/temp/agent/x', app: '/a/music-player', compositor: '/a/compositor', sources: '/a/src/', },);
 ```
 */
export async function stageGuestFiles(
  {
    stage,
    app,
    compositor,
    sources,
  }: {
    readonly stage: string;
    readonly app: string;
    readonly compositor: string;
    readonly sources: string;
  },
): Promise<void> {
  // The C library goes beside the app; node's other libraries in a folder of their own.
  await mkdir(
    join(
      stage,
      'libraries/lib',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      stage,
      'libraries/nodelib',
    ),
    { recursive: true, },
  );
  for (const library of (await librariesOf(app,)).filter(function ofC(path,): boolean {
    return C_LIBRARIES.some(function named(name,): boolean {
      return path.includes(`/${name}.so`,);
    },);
  },)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one file after another
    await copyFile(
      library,
      join(
        stage,
        'libraries/lib',
        basename(library,),
      ),
    );
  }
  for (const library of await librariesOf(process.execPath,)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one file after another
    await copyFile(
      library,
      join(
        stage,
        'libraries/nodelib',
        basename(library,),
      ),
    );
  }
  await host({
    command: 'tar',
    args: [
      '--create',
      '--file',
      join(
        stage,
        'libraries.tar',
      ),
      '--directory',
      join(
        stage,
        'libraries',
      ),
      'lib',
      'nodelib',
    ],
  },);
  /**
   The folder the guest gets its sources in: these ones, and the storage package they import.
   */
  const guestSources = join(
    stage,
    'sources',
  );
  await cp(
    sources,
    guestSources,
    { recursive: true, },
  );
  await writeFile(
    join(
      guestSources,
      'package.json',
    ),
    '{"type":"module"}',
  );
  await placeInGuestFolder({ folder: guestSources, },);
  await host({
    command: 'tar',
    args: [
      '--create',
      '--file',
      join(
        stage,
        'sources.tar',
      ),
      '--directory',
      guestSources,
      '.',
    ],
  },);
  await copyFile(
    process.execPath,
    join(
      stage,
      'node',
    ),
  );
  await copyFile(
    app,
    join(
      stage,
      'music-player',
    ),
  );
  await copyFile(
    '/usr/bin/rclone',
    join(
      stage,
      'rclone',
    ),
  );
  await copyFile(
    compositor,
    join(
      stage,
      'monochromatic-nested-wayland-session',
    ),
  );
}
