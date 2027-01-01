/**
 Where the Flatpak job of the Music Player release finds things, and the values it reads from the Flatpak's manifest
 (`package/music-player/desktop-app/flatpak/dev.monochromatic.musicplayer.yml`), so the runtime, the toolchain folders
 and the build's environment are stated once, there.

 Every path is relative to the repository root, where the job's steps run.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { failWith, } from './github-actions-step-support.ts';
import { FLATPAK_APPLICATION_ID, } from './music-player-release-platforms.ts';

/**
 Folder of the desktop app.
 */
export const APP_FOLDER = 'package/music-player/desktop-app';

/**
 The script that builds the Flatpak from the checked-out commit.
 */
export const BUILD_SCRIPT: string = `${APP_FOLDER}/bin/build-flatpak-from-the-commit.ts`;

/**
 The Flatpak's manifest.
 */
export const MANIFEST_PATH: string = `${APP_FOLDER}/flatpak/${FLATPAK_APPLICATION_ID}.yml`;

/**
 Folder the build script works in: its sources, its state and its own Flatpak installation.
 */
export const WORK_FOLDER: string = `${APP_FOLDER}/target/flatpak`;

/**
 The Flatpak installation the build script installs the runtime and the SDK into when `FLATPAK_USER_DIR` names none.
 */
export const BUILD_INSTALLATION: string = `${WORK_FOLDER}/installation`;

/**
 The single file the build script writes.
 */
export const BUILT_BUNDLE: string = `${APP_FOLDER}/dist/flatpak/${FLATPAK_APPLICATION_ID}.flatpak`;

/**
 The desktop notices file the job downloads, which the build embeds.

 @param version - Product version, which the file name carries

 @returns the path from the repository root

 @example
 ```ts
 const notices = noticesPathOf('0.1.21',);
 ```
 */
export function noticesPathOf(version: string,): string {
  return `notices/music-player-${version}-desktop-third-party-licenses.txt`;
}

/**
 The value of the first line of a manifest that reads `key: value`, without the single quotes YAML needs around some.

 This is not a YAML parser: a step program imports only `node:` modules, and the values it asks for are each one plain
 line of the manifest. A key that is not there ends the step rather than giving an empty value.

 @param text - Text of the manifest

 @param key - Key of the line

 @returns the value

 @throws {@link StepExitError} With status 1 when no line holds the key

 @example
 ```ts
 const version = manifestValue({ text: "runtime-version: '26.08'\n", key: 'runtime-version', },); // '26.08'
 ```
 */
export function manifestValue(
  {
    text,
    key,
  }: {
    readonly text: string;
    readonly key: string;
  },
): string {
  /**
   What the wanted line starts with once its indentation is gone.
   */
  const start = `${key}: `;
  /**
   The first such line.
   */
  const line = text.split('\n',)
    .map(function withoutIndent(raw: string,): string {
      return raw.trim();
    },)
    .find(function holdsKey(candidate: string,): boolean {
      return candidate.startsWith(start,);
    },);
  if (line === undefined) {
    failWith({
      message: `::error::${MANIFEST_PATH} has no line starting "${start}", which the Flatpak job reads. Keep that line in the manifest, or change the job step that reads it.`,
      status: 1,
    },);
  }
  /**
   What follows the key.
   */
  const value = line.slice(start.length,)
    .trim();
  return (value.startsWith("'",) && value.endsWith("'",)) ? value.slice(
    1,
    -1,
  ) : value;
}

/**
 Reads the manifest.

 @returns its text

 @example
 ```ts
 const manifest = await readManifest();
 ```
 */
export async function readManifest(): Promise<string> {
  return await readFile(
    MANIFEST_PATH,
    'utf8',
  );
}
