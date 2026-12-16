/**
 What reading one source of this machine's secret values needs: the shapes a caller reports a source with, and the reading of the
 two kinds of file a value stands in beside the checkout's store.

 Pi's own files and the shell start-up files are read here, and neither stops a run when it cannot be read: each is a place a value
 may stand, and a run that says the place could not be read is a run that has said which of its values are not masked.

 @module
 */

import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { SecretEnvironmentUnreadableError, } from './secret-environment-unreadable-error.ts';
import { presenceFromFailure, } from './what-the-operating-system-answered.ts';
import { valuesInPiFile, } from './pi-credential-values.ts';
import { exportedCredentialValues, } from './shell-assignments-of-a-start-up-file.ts';
import { join, } from 'node:path';
import type { EnvLocalJsonEnvironment, } from '@monochromatic-dev/env-local-json-core/ts';
import { carriesCredentialName, } from './environment-without-credentials.ts';
import {
  isMaskableValue,
  MINIMUM_MASKED_VALUE_LENGTH,
  type SecretValue,
} from './secret-value-masking.ts';
import { plainCauseOf, } from './rules-for-secret-values-and-their-sources.ts';
import type {
  SecretValueSourceReport,
  TextOfAFile,
  UnreadSecretValueSource,
  ValuesAndTheirSources,
} from './the-shapes-of-secret-value-sources.ts';

export type {
  SecretValueSourceReport,
  TextOfAFile,
  UnreadSecretValueSource,
  ValuesAndTheirSources,
} from './the-shapes-of-secret-value-sources.ts';
export {
  isKeptDespiteItsName,
  isMissingPathFailure,
  plainCauseOf,
  withoutRepeatedValues,
} from './rules-for-secret-values-and-their-sources.ts';

//region Constants

/**
 The folder Pi keeps its own configuration in, under the home folder.
 */
const PI_AGENT_FOLDER = join(
  '.pi',
  'agent',
);

/**
 Pi's own files that hold a provider key in clear, which the rules file names beside the repository's store.
 */
const PI_CREDENTIAL_FILE_NAMES: readonly string[] = [
  'auth.json',
  'models.json',
];

/**
 The shell start-up files a terminal exports a token in, read from the home folder.
 */
const SHELL_START_FILE_NAMES: readonly string[] = [
  '.bashrc',
  '.bash_profile',
  '.profile',
];

/**
 The name every error of the environment store reader starts with. Those are built for a reader and never hold a value, so their
 message is what a run's own message says when one of them stops the run.
 */
const SAFE_SECRET_SOURCE_ERROR_NAME_PREFIX = 'EnvLocalJson';

//endregion Constants





//region Reading one file

/**
 Reads a file's text, saying which of the ways it can fail happened.

 @param path - the file

 @returns its text, that it is not there, or why it could not be read

 @example
 ```ts
 const read = await textOfAFile({ path: '/home/a/.pi/agent/auth.json', },);
 ```
 */
export async function textOfAFile({ path, }: { readonly path: string },): Promise<TextOfAFile> {
  try {
    // An ordinary file only, read without waiting: a named pipe at a source's path would otherwise hold the run's start open until
    // somebody wrote to it, and a device would read forever.
    return { text: await readOrdinaryFile(path,), };
  }
  catch (error) {
    // One place decides "not there" from "could not": only the operating system's own "no such file", with no parent denying the way.
    /**
     What the operating system answered about the path.
     */
    const presence = await presenceFromFailure({
      path,
      error,
    },);
    return ('absent' in presence) ? { absent: true, } : { cause: plainCauseOf(error,), };
  }
}

/**
 Reads a JSON file, saying which of the ways it can fail happened.

 @param path - the file

 @returns what it parsed to, that it is not there, or why it could not be read

 @example
 ```ts
 const read = await readJSONFile({ path: '/home/a/.pi/agent/auth.json', },);
 ```
 */
export async function readJSONFile({ path, }: { readonly path: string },): Promise<
  | {
    readonly parsed: unknown;

    /**
     The file's own text, which spells some values differently from the values themselves.
     */
    readonly text: string
  }
    | { readonly absent: true }
    | { readonly cause: string }
  > {
  /**
   The file's text, or why there is none.
   */
  const read = await textOfAFile({ path, },);
  if ('absent' in read) {
    return { absent: true, };
  }
  if ('cause' in read) {
    return { cause: read.cause, };
  }
  try {
    return {
      parsed: JSON.parse(read.text,),
      text: read.text,
    };
  }
  catch (error) {
    return { cause: `${path} is not JSON (${plainCauseOf(error,)})`, };
  }
}

//endregion Reading one file

//region Pi's own credential files

/**
 Walks a parsed file and returns every string that stands under a field whose own name marks a credential.

 A field's name is what says whether its value is a key: `models.json` holds provider names, model identifiers and base URLs
 beside the keys, and masking those would hide what an agent needs to work while protecting nothing.

 @param name - what a marker names the file as

 @param value - the parsed file

 @returns the values under credential-named fields

 @example
 ```ts
 const declared = valuesUnderCredentialFields({ name: 'auth.json', value: JSON.parse(text), },);
 ```
 */
export function valuesUnderCredentialFields({
  name,
  value,
}: {
  readonly name: string;
  readonly value: unknown;
},): readonly SecretValue[] {
  /**
   The values found so far.
   */
  const found: SecretValue[] = [];

  /**
   Walks one part, keeping the field path a marker names.

   @param part - the part of the file being walked

   @param fieldPath - the fields this part stands under
   */
  function walk({
    part,
    fieldPath,
  }: {
    readonly part: unknown;
    readonly fieldPath: readonly string[];
  },): void {
    if ((typeof part) === 'string') {
      /**
       The field this string stands in.
       */
      const field = fieldPath.at(-1,);
      if ((field === undefined) || (!carriesCredentialName({ name: field, },))
        || (!isMaskableValue(part,))) {
        return;
      }
      found.push({
        name: `${name} ${fieldPath.join('.',)}`,
        value: part,
      },);
      return;
    }
    if (Array.isArray(part,)) {
      part.forEach(function walkPart(
        element,
        index,
      ) {
        walk({
          part: element,
          fieldPath: [
            ...fieldPath,
            String(index,),
          ],
        },);
      },);
      return;
    }
    if (((typeof part) === 'object') && (part !== null)) {
      for (const [key, field] of Object.entries(part,)) {
        walk({
          part: field,
          fieldPath: [
            ...fieldPath,
            key,
          ],
        },);
      }
    }
  }

  walk({
    part: value,
    fieldPath: [],
  },);
  return found;
}

/**
 Reads one of Pi's own credential files.

 @param home - the home folder Pi's agent folder is in

 @param fileName - the file's name inside that folder

 @returns the values it declares, that it is not there, or why it could not be read

 @example
 ```ts
 const read = await valuesInOnePiCredentialFile({ home: '/home/a', fileName: 'auth.json', },);
 ```
 */
async function valuesInOnePiCredentialFile({
  home,
  fileName,
}: {
  readonly home: string;
  readonly fileName: string;
},): Promise<
  | { readonly values: readonly SecretValue[] }
    | { readonly absent: true }
    | { readonly cause: string }
  > {
  /**
   What the file parsed to, or why there is nothing to parse.
   */
  const read = await readJSONFile({ path: join(
    home,
    PI_AGENT_FOLDER,
    fileName,
  ), },);
  if ('absent' in read) {
    return { absent: true, };
  }
  if ('cause' in read) {
    return { cause: read.cause, };
  }
  return { values: valuesInPiFile({
    fileName,
    parsed: read.parsed,
    text: read.text,
  },), };
}

/**
 Reads the provider keys Pi keeps in clear in its own files, naming each by the file and the field it stands in.

 @param home - the home folder Pi's agent folder is in

 @returns the values, what each file gave, and the files that could not be read

 @example
 ```ts
 const read = await valuesInPiCredentialFiles({ home: '/home/a', },);
 ```
 */
export async function valuesInPiCredentialFiles({ home, }: { readonly home: string },): Promise<ValuesAndTheirSources> {
  /**
   Every value of every file that could be read.
   */
  const values: SecretValue[] = [];
  /**
   What each file gave.
   */
  const sources: SecretValueSourceReport[] = [];
  /**
   The files that hold keys and could not be read.
   */
  const unread: UnreadSecretValueSource[] = [];
  for (const fileName of PI_CREDENTIAL_FILE_NAMES) {
    /* oxlint-disable eslint/no-await-in-loop -- one file at a time, so the ones a reader has to be told about are named in the
       order they are read. See doc/lint/sequential-awaits.md. */
    /**
     What this file gave, or why there was nothing to read.
     */
    const read = await valuesInOnePiCredentialFile({
      fileName,
      home,
    },);
    /* oxlint-enable eslint/no-await-in-loop */
    if ('absent' in read) {
      continue;
    }
    if ('cause' in read) {
      // A file that is there and cannot be read is a place a value stands that this code would not know: the run does not start.
      throw new SecretEnvironmentUnreadableError({
        source: fileName,
        cause: read.cause,
      },);
    }
    values.push(...read.values,);
    sources.push({
      source: fileName,
      count: read.values
        .length,
    },);
  }
  return {
    values,
    sources,
    unread,
  };
}

//endregion Pi's own credential files

//region A shell start-up file of this machine

/**
 Reads the assignments of one shell start-up file that export a credential-named variable, as written.

 A value the shell computes (a variable reference, a command substitution) is skipped: this code cannot know what it becomes,
 and a wrong guess would mask ordinary text. A value written in quotes is unquoted, because that is what the shell exports.

 @param path - the start-up file

 @param fileName - what a marker names the file as

 @returns the values it exports, that it is not there, or why it could not be read

 @example
 ```ts
 const read = await valuesInOneShellStartFile({ path: '/home/a/.bashrc', fileName: '.bashrc', },);
 ```
 */
async function valuesInOneShellStartFile({
  path,
  fileName,
  environment,
}: {
  readonly path: string;
  readonly fileName: string;
  readonly environment: EnvironmentOfThisMachine;
},): Promise<
  | { readonly values: readonly SecretValue[] }
    | { readonly absent: true }
    | { readonly cause: string }
  > {
  /**
   The file's text, or why there is none.
   */
  const read = await textOfAFile({ path, },);
  if ('absent' in read) {
    return { absent: true, };
  }
  if ('cause' in read) {
    return { cause: read.cause, };
  }
  /**
   The values the file exports.
   */
  const values: SecretValue[] = [];
  for (const {
    name,
    value,
  } of exportedCredentialValues({
    text: read.text,
    fileName,
    environment,
  },)) {
    if (!isMaskableValue(value,)) {
      continue;
    }
    values.push({
      name,
      value,
    },);
  }
  return { values, };
}

/**
 Reads every shell start-up file of the home folder that exports a credential-named variable.

 @param home - the home folder

 @returns the values, what each file gave, and the files that could not be read

 @example
 ```ts
 const read = await valuesInShellStartFiles({ home: '/home/a', },);
 ```
 */
export async function valuesInShellStartFiles({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: EnvironmentOfThisMachine;
},): Promise<ValuesAndTheirSources> {
  /**
   Every value the start-up files export.
   */
  const values: SecretValue[] = [];
  /**
   What each file gave.
   */
  const sources: SecretValueSourceReport[] = [];
  /**
   The files that could not be read.
   */
  const unread: UnreadSecretValueSource[] = [];
  for (const fileName of SHELL_START_FILE_NAMES) {
    /* oxlint-disable eslint/no-await-in-loop -- one file at a time, so the ones a reader has to be told about are named in the
       order they are read. See doc/lint/sequential-awaits.md. */
    /**
     What this file exports, or why there was nothing to read.
     */
    const read = await valuesInOneShellStartFile({
      fileName,
      path: join(
        home,
        fileName,
      ),
      environment,
    },);
    /* oxlint-enable eslint/no-await-in-loop */
    if ('absent' in read) {
      continue;
    }
    if ('cause' in read) {
      // A file that is there and cannot be read is a place a value stands that this code would not know: the run does not start.
      throw new SecretEnvironmentUnreadableError({
        source: fileName,
        cause: read.cause,
      },);
    }
    values.push(...read.values,);
    sources.push({
      source: fileName,
      count: read.values
        .length,
    },);
  }
  return {
    values,
    sources,
    unread,
  };
}

//endregion A shell start-up file of this machine

/**
 The environment type this package reads: the driver's own, read-only, which is what the store reader asks a caller for.
 */
export type EnvironmentOfThisMachine = EnvLocalJsonEnvironment;
