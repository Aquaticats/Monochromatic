/**
 Pi Search Fetch config file parsing.
 
 @module
 */

import {
  access,
  readFile,
} from 'node:fs/promises';
import { basename, } from 'node:path';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { FILE_NOT_FOUND_CODE, } from './config-constants.ts';
import type { ConfigJsonReadResult, } from './config-types.ts';

/**
 Read and parse optional config JSON.
 
 @param configPath - absolute config path
 
 @returns parsed JSON result, or absent result when file is absent
 
 @throws when reading fails for reason other than missing file or JSON parsing fails
 
 @example
 ```ts
 await readOptionalConfigJson({ configPath: '/tmp/pi-search-fetch.json' });
 ```
 */
async function readOptionalConfigJson(
  { configPath, }: { readonly configPath: string; },
): Promise<ConfigJsonReadResult> {
  try {
    /**
     Local value for content.
     */
    const content = await readFile(
      configPath,
      'utf8',
    );
    return {
      loaded: true,
      value: parseConfigJson({
        content,
        configPath,
      },),
    };
  }
  catch (error: unknown) {
    if (hasErrorCode({
      error,
      code: FILE_NOT_FOUND_CODE,
    },))
      return { loaded: false, };
    throw error;
  }
}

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
async function fileExists({ filePath, }: { readonly filePath: string; }): Promise<boolean> {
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

/**
 Build a config parse failure that names the file without retaining parser details.
 
 The cause keeps only the parser error class name so file contents
 and the native parser message stay out of rendered errors.
 
 @param parserErrorName - class name of the caught parser error
 
 @param configPath - config file path used in diagnostics
 
 @returns parse failure error
 */
function configParseErrorWithoutParserInput(
  {
    parserErrorName,
    configPath,
  }: {
    readonly parserErrorName: string;
    readonly configPath: string;
  },
): Error {
  return new Error(
    `${basename(configPath,)} parsing failed at ${configPath}`,
    { cause: { name: parserErrorName, }, },
  );
}

/**
 Parse config JSON content.
 
 The parse failure message and cause deliberately omit parser detail and input:
 a pre-migration Pi config can contain plaintext keys,
 and Node's JSON parser includes an input snippet in its message.
 The cause retains only the parser error class name.
 
 @param content - raw file content
 
 @param configPath - config path used in diagnostics
 
 @returns parsed JSON value
 
 @throws when content is not valid JSON
 */
function parseConfigJson(
  {
    content,
    configPath,
  }: {
    readonly content: string;
    readonly configPath: string;
  },
): unknown {
  try {
    return JSON.parse(content,) as unknown;
  }
  catch (error: unknown) {
    if (!(error instanceof SyntaxError))
      throw error;
    throw configParseErrorWithoutParserInput({
      parserErrorName: error.name,
      configPath,
    },);
  }
}


export {
  fileExists,
  readOptionalConfigJson,
};
