/**
 Check whether the legacy Linkup file is present before choosing migration.

 @module
 */

import { access, } from 'node:fs/promises';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { FILE_NOT_FOUND_CODE, } from './config-constants.ts';

/**
 Report whether a path exists without exposing read errors as absence.
 
 @param filePath - absolute or relative path to probe
 
 @returns whether the path exists
 
 @throws when access fails for a reason other than missing file
 
 @example
 ```ts
 await fileExists({ filePath: '/tmp/pi-search-fetch.json' });
 ```
 */
export async function fileExists({ filePath, }: { readonly filePath: string; }): Promise<boolean> {
  try {
    await access(filePath,);
    return true;
  }
  catch (error: unknown) {
    if (hasErrorCode({
      error,
      code: FILE_NOT_FOUND_CODE,
    },))
      return false;
    throw error;
  }
}
