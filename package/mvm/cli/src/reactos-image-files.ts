/**
 The ReactOS files mvm keeps in the images folder: one template per build, and a
 record and a picture of each build that failed. Read by the choice of a template
 (`reactos-templates.ts`) and by the removal of old ones
 (`reactos-template-removal.ts`).

 @module
 */

import {
  mkdir,
  readdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { IMAGES_DIR, } from './config.ts';
import type { ReactosImageSpec, } from './registry.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 How many of the newest builds a create tries: the newest, then the one before it,
 as the owner decided on 2026-12-18.
 */
export const REACTOS_BUILDS_TRIED = 2;

/**
 Start of the name of a failed build's record in the images folder.
 */
export const FAILED_RECORD_PREFIX = 'reactos-build-failed-';

/**
 Endings of a failed build's record and of the picture of its screen
 (`reactosFailurePictureName` in `reactos-bake-failure.ts`).
 */
export const FAILED_RECORD_EXTENSIONS: readonly string[] = [
  '.txt',
  '.png',
];

/**
 One template in the images folder.
 */
export type InstalledTemplate = {
  readonly id: string;
  readonly modifiedMs: number;
  readonly path: string;
};

/**
 The ReactOS templates in the images folder, newest first by when they were
 written.

 @param spec - the ReactOS image

 @returns the templates

 @example
 ```ts
 const installed = await installedReactosTemplates(IMAGES.reactos);
 ```
 */
export async function installedReactosTemplates(spec: ReactosImageSpec,): Promise<readonly InstalledTemplate[]> {
  /**
   Every name in the images folder, or none when it does not exist yet.
   */
  const names = await (async function listed(): Promise<readonly string[]> {
    try {
      return await readdir(IMAGES_DIR,);
    }
    catch (error) {
      if (hasErrorCode({
        code: 'ENOENT',
        error,
      },)) {
        tagged({
          tag: installedReactosTemplates.name,
          l,
        },)
          .debug(`no images folder yet: ${String(error,)}`,);
        return [];
      }
      throw error;
    }
  })();
  /**
   The templates, with when each was written.
   */
  const templates = await Promise.all(
    names
      .filter(function isTemplate(name,) {
        return name.startsWith(spec.templateFilePrefix,) && name.endsWith('.qcow2',);
      },)
      .map(async function withTime(name,): Promise<InstalledTemplate> {
        /**
         The template's path.
         */
        const path = join(
          IMAGES_DIR,
          name,
        );
        return {
          id: name.slice(
            spec.templateFilePrefix
              .length,
            -'.qcow2'.length,
          ),
          modifiedMs: (await stat(path,)).mtimeMs,
          path,
        };
      },),
  );
  return templates.toSorted(function newestFirst(
    a,
    b,
  ) {
    return b.modifiedMs - a.modifiedMs;
  },);
}

/**
 Path of a failed build's record.

 @param buildId - the build's own name

 @returns the record's path

 @example
 ```ts
 failedRecordPath('0.4.17-dev-1443-ga9f9b6b');
 ```
 */
export function failedRecordPath(buildId: string,): string {
  return join(
    IMAGES_DIR,
    `${FAILED_RECORD_PREFIX}${buildId}.txt`,
  );
}

/**
 Records that a ReactOS build failed, creating the images folder when no image
 was downloaded here yet.

 @param buildId - the build's own name

 @param reason - what failed, in words

 @example
 ```ts
 await recordReactosBuildFailure({ buildId: '0.4.17-dev-1443-ga9f9b6b', reason: 'its install failed' });
 ```
 */
export async function recordReactosBuildFailure({
  buildId,
  reason,
}: {
  readonly buildId: string;
  readonly reason: string;
},): Promise<void> {
  await mkdir(
    IMAGES_DIR,
    { recursive: true, },
  );
  await writeFile(
    failedRecordPath(buildId,),
    `${reason}\n`,
  );
}
