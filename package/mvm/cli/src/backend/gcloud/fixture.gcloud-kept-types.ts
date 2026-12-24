/**
 The kept machine types of one case's sandbox: where they stand, and making them
 a day old.

 @module
 */

import {
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { KEPT_MACHINE_TYPES_MAX_AGE_MS, } from '../../../dist/final/node/index.mjs';
import type { Sandbox, } from '../../fixture.cli-harness.ts';

/**
 Paths of the kept answers a case's `mvm` wrote.

 @param sandbox - sandbox of the case

 @returns one path for each project read, or none before any read

 @example
 ```ts
 const paths = await keptTypesFiles({ sandbox });
 ```
 */
export async function keptTypesFiles({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<readonly string[]> {
  /**
   Folder under the sandbox's cache home.
   */
  const dir = join(
    sandbox.home,
    '.cache',
    'mvm',
    'gcloud-machine-types',
  );
  try {
    return (await readdir(dir,)).map(function pathOf(name,) {
      return join(
        dir,
        name,
      );
    },);
  }
  catch (error: unknown) {
    if (hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      return [];
    throw error;
  }
}

/**
 Rewrites kept zones' read time to a day ago, the age at which a zone is asked
 again.

 @param sandbox - sandbox of the case

 @param zone - the one zone to age, or omitted for every zone

 @throws Error when nothing is kept, since the case would then show nothing

 @example
 ```ts
 await ageKeptTypes({ sandbox });
 ```
 */
export async function ageKeptTypes({
  sandbox,
  zone,
}: {
  readonly sandbox: Sandbox;
  readonly zone?: string;
},): Promise<void> {
  /**
   Files to age.
   */
  const paths = await keptTypesFiles({ sandbox, },);
  if (paths.length === 0)
    throw new Error('no kept machine types to age',);
  /**
   A day ago, the first moment an answer is too old.
   */
  const readAt = new Date(Date.now() - KEPT_MACHINE_TYPES_MAX_AGE_MS,).toISOString();
  await Promise.all(paths.map(async function age(path,) {
    /**
     Content as mvm wrote it.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    /**
     The same content with every zone's read time replaced.
     */
    const aged: unknown = JSON.parse(
      text,
      function olderReadAt(
        key: string,
        value: unknown,
      ): unknown {
        // A zone's own object is met after its members, so its time is replaced where its name stands.
        if ((zone !== undefined) && (key !== zone))
          return value;
        if (((typeof value) !== 'object') || (value === null))
          return value;
        if (!('readAt' in value))
          return value;
        return {
          ...value,
          readAt,
        };
      },
    );
    await writeFile(
      path,
      JSON.stringify(aged,),
    );
  },),);
}
