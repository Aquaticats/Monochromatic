/**
 Pi guardrail config file reading and JSON parsing.
 
 @module
 */

import { readFile, } from 'node:fs/promises';
import { basename, } from 'node:path';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { FILE_NOT_FOUND_CODE, } from './constants.ts';

//region Types

/**
 Config file read result.
 */
type ConfigReadResult =
  | {
    /**
     Whether config file existed.
     */
    readonly loaded: false;
  }
    | {
    /**
     Whether config file existed.
     */
      readonly loaded: true;
    /**
     Parsed JSON value.
     */
      readonly value: unknown;
    };

//endregion Types

//region File parsing

/**
 Default config file reader.
 
 @param path - absolute file path
 
 @returns UTF-8 file contents as a Promise
 
 @example
 ```typescript
 await defaultReadConfigFile('~/.pi/agent/extensions/pi-guardrail.json');
 ```
 */
function defaultReadConfigFile(path: string,): Promise<string> {
  return readFile(
    path,
    'utf8',
  );
}

/**
 Reads optional JSON config from disk.
 
 @param configPath - absolute config path
 
 @param readConfigFile - file reader dependency
 
 @returns parsed config read result
 
 @example
 ```typescript
 await readOptionalConfigJson({ configPath: '/tmp/pi-guardrail.json', readConfigFile });
 ```
 */
async function readOptionalConfigJson(
  {
    configPath,
    readConfigFile,
  }: {
    readonly configPath: string;
    readonly readConfigFile: (path: string) => Promise<string>;
  },
): Promise<ConfigReadResult> {
  try {
    /**
     Raw config file contents.
     */
    const content = await readConfigFile(configPath,);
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
 Build a config parse failure that names the file without retaining parser details.
 
 The cause keeps only the parser error class name so file contents
 and the native parser message stay out of rendered errors.
 
 @param parserErrorName - class name of the caught parser error
 
 @param configPath - config file path used in diagnostics
 
 @returns parse failure error
 
 @example
 ```typescript
 configParseErrorWithoutParserInput({ parserErrorName: 'SyntaxError', configPath: '/tmp/pi-guardrail.json' });
 ```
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
 Parses config JSON with file-path context in errors.
 
 @param content - raw JSON text
 
 @param configPath - config file path used in diagnostics
 
 @returns parsed JSON value
 
 @example
 ```typescript
 parseConfigJson({ content: '{}', configPath: '/tmp/pi-guardrail.json' });
 ```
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

//endregion File parsing


export {
  defaultReadConfigFile,
  parseConfigJson,
  readOptionalConfigJson,
};
export type { ConfigReadResult, };
