/**
 The release list a dev-tools template was baked from, written beside the
 template and compared with the caller's lock so a create says which releases
 differ.
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  devToolsPinsOf,
  type DevToolsRecipePins,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-pins.ts';
import { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';

//region Constants

/**
 Ending of the release-list sidecar written beside a dev-tools template.
 */
export const DEV_TOOLS_RELEASES_SIDECAR_SUFFIX = '.releases';

/**
 Returned when no release-list file stands for a template or image.
 */
export const NO_DEV_TOOLS_RELEASES: unique symbol = Symbol('no .releases sidecar file stands for this template or image',);

/**
 Logger scoped to the sidecar reader.
 */
const l = tagged({ tag: 'devToolsTemplateReleases', },);

//endregion Constants

//region Shapes

/**
 Release words one template holds, keyed as the marker names them.

 @example
 ```ts
 const rows = { node: '26.15.1' };
 ```
 */
export type DevToolsReleaseRows = Readonly<Record<string, string>>;

//endregion Shapes

//region Rows

/**
 Release rows from one recipe pins record.

 @param pins - pins read from a lock and the recorded constants

 @returns release key to release word

 @example
 ```ts
 devToolsReleaseRowsOf(pins);
 ```
 */
export function devToolsReleaseRowsOf(pins: DevToolsRecipePins,): DevToolsReleaseRows {
  return {
    'age': pins.age
      .release,
    'cargo-nextest': pins.nextest
      .release,
    'cargo-shadow': pins.cargoShadow
      .release,
    'file-enforcer': pins.fileEnforcer
      .release,
    'git': pins.git
      .release,
    'git-lfs': pins.gitLfs
      .release,
    'monochromatic-lint': pins.linter
      .release,
    'node': pins.node
      .release,
    'openssh': pins.openssh
      .release,
    'pants': pins.pants
      .release,
    'pnpm': pins.pnpm
      .release,
    'podman': pins.podman
      .release,
    'pwsh': pins.pwsh
      .release,
    'ripgrep': pins.ripgrep
      .release,
    'rust': pins.rust
      .release,
    'rustup-init': pins.rustupInit
      .release,
    'slint-viewer': pins.slintViewer
      .release,
    'sops': pins.sops
      .release,
  };
}

/**
 Release rows the caller's lock names.

 @param root - folder holding `chromapm.lock.json`

 @returns release key to release word

 @throws Error when the lock cannot be read

 @example
 ```ts
 const rows = await devToolsReleaseRowsFromLock({ root: process.cwd() });
 ```
 */
export async function devToolsReleaseRowsFromLock({
  root,
}: {
  readonly root: string;
},): Promise<DevToolsReleaseRows> {
  return devToolsReleaseRowsOf(await devToolsPinsOf({ root, },),);
}

//endregion Rows

//region Sidecar

/**
 Path of the sidecar holding one template's release rows.

 @param templatePath - template file path

 @returns sidecar path

 @example
 ```ts
 devToolsReleasesSidecarPath('/cache/template-ubuntu-2026-12-23T00-00-00.000Z-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.qcow2');
 ```
 */
export function devToolsReleasesSidecarPath(templatePath: string,): string {
  return `${templatePath}${DEV_TOOLS_RELEASES_SIDECAR_SUFFIX}`;
}

/**
 Writes one release-list file for a template or image digest, whole or not at all.

 @param path - path the release list is written to

 @param root - folder holding the lock the image or template was built from

 @throws Error when the lock cannot be read or the file cannot be written

 @example
 ```ts
 await writeDevToolsTemplateReleases({ root: process.cwd(), templatePath });
 ```
 */
export async function writeDevToolsReleasesFile({
  path,
  root,
}: {
  readonly path: string;
  readonly root: string;
},): Promise<void> {
  /**
   Release rows to record.
   */
  const rows = await devToolsReleaseRowsFromLock({ root, },);
  await writeCacheFileIntoPlace({
    destPath: path,
    write: async function writeSidecar(temporaryPath,) {
      await writeFile(
        temporaryPath,
        JSON.stringify({
          releases: rows,
        },),
      );
    },
  },);
}

/**
 Writes one template's release rows beside it.

 @param root - folder holding the lock the template was built from

 @param templatePath - template just published

 @throws Error when the lock cannot be read or the sidecar cannot be written

 @example
 ```ts
 await writeDevToolsTemplateReleases({ root: process.cwd(), templatePath });
 ```
 */
export async function writeDevToolsTemplateReleases({
  root,
  templatePath,
}: {
  readonly root: string;
  readonly templatePath: string;
},): Promise<void> {
  await writeDevToolsReleasesFile({
    path: devToolsReleasesSidecarPath(templatePath,),
    root,
  },);
}

/**
 Reads one release-list file, or none when it is absent or unreadable.

 @param path - path the release list is stored at

 @returns release rows, or {@link NO_DEV_TOOLS_RELEASES} when absent or unreadable

 @example
 ```ts
 const rows = await readDevToolsReleasesFile({ path: '/cache/template.releases' });
 ```
 */
export async function readDevToolsReleasesFile({
  path,
}: {
  readonly path: string;
},): Promise<DevToolsReleaseRows | typeof NO_DEV_TOOLS_RELEASES> {
  try {
    /**
     Parsed sidecar text.
     */
    const parsed: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    if (((typeof parsed) !== 'object') || (parsed === null))
      return NO_DEV_TOOLS_RELEASES;
    /**
     Release record the sidecar carries.
     */
    const {releases} = (parsed as { releases?: unknown; });
    if (((typeof releases) !== 'object') || (releases === null))
      return NO_DEV_TOOLS_RELEASES;
    /**
     Rows collected from the sidecar.
     */
    const rows: Record<string, string> = {};
    for (const [key, value] of Object.entries(releases,)) {
      if ((typeof value) === 'string')
        rows[key] = value;
    }
    return rows;
  }
  catch (error: unknown) {
    tagged({
      tag: readDevToolsReleasesFile.name,
      l,
    },)
      .debug(`could not read the release sidecar ${path}: ${caughtValueText(error,)}`,);
    return NO_DEV_TOOLS_RELEASES;
  }
}

/**
 Reads one template's release rows beside it, or none when they are absent or
 unreadable.

 @param templatePath - template file path

 @returns release rows, or {@link NO_DEV_TOOLS_RELEASES} when absent or unreadable

 @example
 ```ts
 const rows = await readDevToolsTemplateReleases({ templatePath });
 ```
 */
export async function readDevToolsTemplateReleases({
  templatePath,
}: {
  readonly templatePath: string;
},): Promise<DevToolsReleaseRows | typeof NO_DEV_TOOLS_RELEASES> {
  return await readDevToolsReleasesFile({ path: devToolsReleasesSidecarPath(templatePath,), },);
}

//endregion Sidecar

//region Comparison

/**
 One line naming the releases in a chosen template that differ from the caller's
 lock.

 @param currentReleases - releases the caller's lock names

 @param lockRoot - folder holding the caller's lock

 @param templatePath - template the create chose

 @param templateReleases - releases recorded beside that template, absent when none was

 @param what - word for the chosen thing, `template` when absent

 @returns one line with no newline

 @example
 ```ts
 devToolsReleaseDiffLineOf({ currentReleases, lockRoot, templatePath, templateReleases });
 ```
 */
export function devToolsReleaseDiffLineOf({
  currentReleases,
  lockRoot,
  templatePath,
  templateReleases,
  what = 'template',
}: {
  readonly currentReleases: DevToolsReleaseRows;
  readonly lockRoot: string;
  readonly templatePath: string;
  readonly templateReleases: DevToolsReleaseRows | typeof NO_DEV_TOOLS_RELEASES;
  readonly what?: string;
},): string {
  /**
   Lock path named in the line.
   */
  const lockPath = `${lockRoot}/chromapm.lock.json`;
  if (templateReleases === NO_DEV_TOOLS_RELEASES)
    return `using the dev-tools ${what} ${templatePath}: its release list is not recorded, so its releases cannot be compared with ${lockPath}`;
  /**
   Keys that differ between the template and the caller's lock, sorted.
   */
  const differing = [...new Set([
    ...Object.keys(templateReleases,),
    ...Object.keys(currentReleases,),
  ],)]
    .filter(function differs(key,) {
      return (templateReleases[key] ?? 'absent') !== (currentReleases[key] ?? 'absent');
    },)
    .toSorted();
  if (differing.length === 0)
    return `using the dev-tools ${what} ${templatePath}: no release differs from ${lockPath}`;
  /**
   Difference phrases, one per release.
   */
  const phrases = differing.map(function phraseOf(key,) {
    return `${key} ${templateReleases[key] ?? 'absent'} in the ${what}, ${
      currentReleases[key] ?? 'absent'
    } in the lock`;
  },);
  return `using the dev-tools ${what} ${templatePath}: releases differing from ${lockPath}: ${phrases.join('; ',)}`;
}

//endregion Comparison
