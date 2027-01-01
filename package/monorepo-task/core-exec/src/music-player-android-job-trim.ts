/**
 The "Trim the native target directory before caching" step of the Android job of
 `.github/workflows/music-player-release.yml`. Only dependency artifacts are kept: this package's own Rust artifacts, the
 copied-out libraries and the incremental directories are rebuilt every run anyway, so saving them would only grow the
 cache entry.

 Imports only `node:` modules and sibling files that do, because a step runs before any workspace dependency is
 installed.

 @module
 */

import {
  readdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  isDirectory,
  matchesPattern,
} from './cargo-profile-trim.ts';
import {
  requiredEnvironment,
  runProgram,
} from './github-actions-step-support.ts';

//region What is removed

/**
 The native crate's target directory.
 */
const TARGET_DIRECTORY = 'package/music-player/android-app/rust/target';

/**
 The profile folders that are trimmed: the host's and each Android target's.
 */
const PROFILE_FOLDERS = [
  'release',
  'aarch64-linux-android/release',
  'x86_64-linux-android/release',
] as const;

/**
 The folders of a profile that hold one entry per compiled crate.
 */
const DEPENDENCY_FOLDERS = [
  'deps',
  '.fingerprint',
  'build',
] as const;

/**
 Artifact names of this repository's own crates, as glob patterns with a literal start.
 */
const OWN_ARTIFACT_PATTERNS = [
  'musicplayer_native*',
  'musicplayer-native*',
  'libmusicplayer_native*',
  'monochromatic_trash_and_put_back-*',
  'monochromatic-trash-and-put-back-*',
  'monochromatic-show-in-file-manager-*',
  'libmonochromatic_trash_and_put_back-*',
  'paired_text-*',
  'paired-text-*',
  'libpaired_text-*',
  'search_core*',
  'search-core*',
  'libsearch_core*',
  'row_templates*',
  'row-templates*',
  'librow_templates*',
  'folder_rail*',
  'folder-rail*',
  'license_notice_blocks*',
  'license-notice-blocks*',
  'liblicense_notice_blocks*',
  'play-queue*',
  'play_session*',
  'play-session*',
  'libplay_session*',
  'libfolder_rail*',
  'theme_roles*',
  'theme-roles*',
  'libtheme_roles*',
  'sound_output_recovery*',
  'sound-output-recovery*',
  'libsound_output_recovery*',
  'monochromatic_audio_decode*',
  'monochromatic-audio-decode*',
  'libmonochromatic_audio_decode*',
  'monochromatic_audio_file_facts*',
  'monochromatic-audio-file-facts*',
  'libmonochromatic_audio_file_facts*',
  'truepeak_core*',
  'truepeak-core*',
  'libtruepeak_core*',
] as const;

/**
 Endings of the files at a profile's top that are removed: copied-out libraries and dependency lists.
 */
const REMOVED_FILE_ENDINGS = [
  '.so',
  '.d',
] as const;

//endregion What is removed

/**
 Removes from one profile folder what the next run rebuilds anyway.

 @param profile - Profile folder, which may not exist

 @throws {@link Error} When a removal fails for a reason other than the entry being absent

 @example
 ```ts
 await trimProfile('package/music-player/android-app/rust/target/release',);
 ```
 */
async function trimProfile(profile: string,): Promise<void> {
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
   The profile's top entries; a shell glob skips hidden ones.
   */
  const entries = await readdir(profile,);
  await Promise.all(entries
    .filter(function isRemoved(entry: string,): boolean {
      return (!entry.startsWith('.',))
        && REMOVED_FILE_ENDINGS.some(function ends(ending: string,): boolean {
          return entry.endsWith(ending,);
        },);
    },)
    .map(async function removeFile(entry: string,): Promise<void> {
      await rm(
        join(
          profile,
          entry,
        ),
        { force: true, },
      );
    },),);
  await Promise.all(DEPENDENCY_FOLDERS.map(async function trimFolder(sub: string,): Promise<void> {
    /**
     The folder of one kind of per-crate output.
     */
    const folder = join(
      profile,
      sub,
    );
    if (!(await isDirectory(folder,)))
      return;
    /**
     The entries of this repository's own crates.
     */
    const own = (await readdir(folder,)).filter(function isOwn(name: string,): boolean {
      return OWN_ARTIFACT_PATTERNS.some(function matching(pattern: string,): boolean {
        return matchesPattern({
          name,
          pattern,
        },);
      },);
    },);
    await Promise.all(own.map(async function removeArtifact(name: string,): Promise<void> {
      await rm(
        join(
          folder,
          name,
        ),
        {
          recursive: true,
          force: true,
        },
      );
    },),);
  },),);
}

/**
 Runs the whole step: trims every profile, then prints the sizes of what the cache would hold.

 @example
 ```ts
 await trimNativeTargetDirectory();
 ```
 */
export async function trimNativeTargetDirectory(): Promise<void> {
  await Promise.all(PROFILE_FOLDERS.map(async function trim(folder: string,): Promise<void> {
    await trimProfile(join(
      TARGET_DIRECTORY,
      folder,
    ),);
  },),);
  /**
   The home folder the cargo and Gradle caches sit under.
   */
  const home = requiredEnvironment('HOME',);
  // The sizes are a report only: a folder that is missing is not a failure.
  await runProgram({
    file: 'du',
    args: [
      '--summarize',
      '--human-readable',
      TARGET_DIRECTORY,
      `${home}/.cargo/registry/index`,
      `${home}/.cargo/registry/cache`,
      `${home}/.cargo/git/db`,
      `${home}/.gradle/caches`,
      `${home}/.gradle/wrapper/dists`,
    ],
    discardStderr: true,
    cwd: process.cwd(),
  },);
}
