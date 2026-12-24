/**
 The cache-report and target-trimming steps of `.github/actions/music-player-desktop/action.yml`.

 @module
 */

import {
  readdir,
  rm,
  stat,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runProgram,
  say,
} from './github-actions-step-support.ts';

/**
 Reports the restored cache state and target size, the "Report the cache restore" step.

 @example
 ```ts
 await reportDesktopCacheRestore();
 ```
 */
export async function reportDesktopCacheRestore(): Promise<void> {
  /**
   The exact-hit value, `false` when empty or absent as `${EXACT_HIT:-false}` gives.
   */
  const exactHit = process.env
    .EXACT_HIT;
  /**
   The matched key, empty when absent.
   */
  const matchedKey = process.env
    .MATCHED_KEY
    ?? '';
  /**
   The primary key, empty when absent.
   */
  const primaryKey = process.env
    .PRIMARY_KEY
    ?? '';
  /**
   The exact-hit text, `false` for an absent or empty value.
   */
  const exactText = (exactHit === undefined) || (exactHit === '') ? 'false' : exactHit;
  say(`::notice title=cache::cargo cache exact_hit=${exactText} matched='${matchedKey}' primary='${primaryKey}'`,);
  /**
   What `du -sh` left, with its error stream discarded.
   */
  const result = await runProgram({
    file: 'du',
    args: [
      '-sh',
      'package/music-player/desktop-app/target',
    ],
    discardStderr: true,
    cwd: process.cwd(),
  },);
  if (result.status !== 0)
    say('no target directory restored',);
}

/**
 Whether a path is a directory, following links as `[ -d ]` does.

 @param path - Path to look at

 @returns True when it is a directory or a link to one

 @example
 ```ts
 const there = await isDirectory('package',);
 ```
 */
async function isDirectory(path: string,): Promise<boolean> {
  try {
    return (await stat(path,)).isDirectory();
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Whether a name matches one of the shell glob patterns the trim step removes.

 @param name - Entry name

 @param pattern - Pattern such as `music_player*`

 @returns True when the name matches the pattern

 @example
 ```ts
 matchesPattern({ name: 'music_player-abc', pattern: 'music_player*', },); // true
 ```
 */
function matchesPattern(
  {
    name,
    pattern,
  }: {
    readonly name: string;
    readonly pattern: string;
  },
): boolean {
  if (pattern.endsWith('*',))
    return name.startsWith(pattern.slice(
      0,
      -1,
    ),);
  return name === pattern;
}

/**
 Removes intermediate build artifacts from the desktop target directories and reports their sizes, the "Trim the target
 directory before caching" step.

 @throws {@link Error} When reading a directory fails for a reason other than absence

 @example
 ```ts
 await trimDesktopTargetDirectory();
 ```
 */
export async function trimDesktopTargetDirectory(): Promise<void> {
  /**
   The target triple whose profile directory is trimmed beside the host release profile.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The two release profile folders the old loop visited.
   */
  const profiles = [
    'package/music-player/desktop-app/target/release',
    `package/music-player/desktop-app/target/${target}/release`,
  ];
  /**
   The artifact name patterns the dependency subfolders lose.
   */
  const patterns = [
    'music_player*',
    'music-player*',
    'libmusic_player*',
    'monochromatic_trash_and_put_back-*',
    'libmonochromatic_trash_and_put_back-*',
    'monochromatic-trash-and-put-back-*',
    'paired_text-*',
    'paired-text-*',
    'libpaired_text-*',
    'search_core*',
    'search-core*',
    'libsearch_core*',
    'truepeak_core*',
    'truepeak-core*',
    'libtruepeak_core*',
    'monochromatic_file_read_ahead*',
    'monochromatic-file-read-ahead*',
    'libmonochromatic_file_read_ahead*',
    'monochromatic_debounced_folder_watch*',
    'monochromatic-debounced-folder-watch*',
    'libmonochromatic_debounced_folder_watch*',
    'monochromatic_drive_answer*',
    'monochromatic-drive-answer*',
    'libmonochromatic_drive_answer*',
    'monochromatic_desktop_notification*',
    'monochromatic-desktop-notification*',
    'libmonochromatic_desktop_notification*',
  ];
  await Promise.all(profiles.map(async function trimProfile(profile: string,): Promise<void> {
    if (!(await isDirectory(profile,)))
      return;
    await rm(
      join(
        profile,
        'incremental',
      ),
      {
        recursive: true,
        force: true,
      },
    );
    /**
     The profile's top-level entries.
     */
    const profileEntries = await readdir(profile,);
    await Promise.all(profileEntries
      .filter(function removedName(entry: string,): boolean {
        return (entry === 'music-player') || entry.startsWith('music-player.')
          || entry.endsWith('.d');
      },)
      .map(async function removeEntry(entry: string,): Promise<void> {
        await rm(
          join(
            profile,
            entry,
          ),
          { force: true, },
        );
      },),);
    await Promise.all([
      'deps',
      '.fingerprint',
      'build',
    ].map(async function trimSub(sub: string,): Promise<void> {
      /**
       The dependency subfolder inside this profile.
       */
      const folder = join(
        profile,
        sub,
      );
      if (!(await isDirectory(folder,)))
        return;
      /**
       Entries of the dependency subfolder.
       */
      const entries = await readdir(
        folder,
        { withFileTypes: true, },
      );
      await Promise.all(entries.map(async function removeArtifact(entry): Promise<void> {
        if (!patterns.some(function matching(pattern: string,): boolean {
          return matchesPattern({
            name: entry.name,
            pattern,
          },);
        },))
          return;
        if (entry.isDirectory()) {
          await rm(
            join(
              folder,
              entry.name,
            ),
            {
              recursive: true,
              force: true,
            },
          );
          return;
        }
        if (entry.isFile()) {
          await rm(
            join(
              folder,
              entry.name,
            ),
            { force: true, },
          );
        }
      },),);
    },),);
  },),);
  /**
   The home folder the cargo cache paths sit under.
   */
  const home = process.env
    .HOME
    ?? homedir();
  await runProgram({
    file: 'du',
    args: [
      '-sh',
      'package/music-player/desktop-app/target',
      `${home}/.cargo/registry/index`,
      `${home}/.cargo/registry/cache`,
      `${home}/.cargo/git/db`,
    ],
    discardStderr: true,
    cwd: process.cwd(),
  },);
}
