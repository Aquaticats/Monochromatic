
import type {
  Dirent,
  Stats,
} from 'node:fs';
import {
  open,
  readFile,
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { NO_SOURCE, } from './fetch-rust-dependencies-lock-file.ts';

export {
  isGitPackage,
  isRegistryPackage,
  lockPackages,
  NOT_A_LOCK,
  NO_SOURCE,
  sourceOf,
  type LockPackage,
} from './fetch-rust-dependencies-lock-file.ts';

//region Constants

/**
 What `REGISTRY_UNPACK_MARKER` holds at this step.
 */
export const REGISTRY_UNPACK_MARKER = '.cargo-ok';
/**
 What `REGISTRY_UNPACK_MARKER_CONTENT` holds at this step.
 */
export const REGISTRY_UNPACK_MARKER_CONTENT = '{"v":1}';
/**
 What `GIT_CHECKOUT_MARKER` holds at this step.
 */
export const GIT_CHECKOUT_MARKER = '.cargo-ok';
/**
 What `CRATES_IO_SOURCES` holds at this step.
 */
export const CRATES_IO_SOURCES: ReadonlySet<string> = new Set([
  'registry+https://github.com/rust-lang/crates.io-index',
  'registry+sparse+https://index.crates.io/',
],);
/**
 What `CRATES_IO_FOLDER_PREFIXES` holds at this step.
 */
export const CRATES_IO_FOLDER_PREFIXES: readonly string[] = [
  'index.crates.io-',
  'github.com-',
];
/**
 What `INDEX_CONFIG_FILE` holds at this step.
 */
export const INDEX_CONFIG_FILE = 'config.json';
/**
 What `SPARSE_SUMMARY_FOLDER` holds at this step.
 */
export const SPARSE_SUMMARY_FOLDER = '.cache';
/**
 What `SUMMARY_CACHE_VERSION` holds at this step.
 */
export const SUMMARY_CACHE_VERSION: number = 3;
/**
 What `MAX_GIT_REVISION_LENGTH` holds at this step.
 */
export const MAX_GIT_REVISION_LENGTH: number = 64;
/**
 What `NO_STAT` holds at this step.
 */
export const NO_STAT: unique symbol = Symbol('NO_STAT: the stat could not be read',);
/**
 What `NO_TEXT` holds at this step.
 */
export const NO_TEXT: unique symbol = Symbol('NO_TEXT: the text file could not be read',);
/**
 What `NO_BYTE` holds at this step.
 */
export const NO_BYTE: unique symbol = Symbol('NO_BYTE: the first byte could not be read',);
/**
 What `NO_REASON` holds at this step.
 */
export const NO_REASON: unique symbol = Symbol('NO_REASON: every marker is present',);
/**
 What `NO_INDEX` holds at this step.
 */
export const NO_INDEX: unique symbol = Symbol('NO_INDEX: no single crates.io registry index was found',);

//endregion Constants

//region Types

/**
 What `value` holds at this step.
 */
export type GitDatabase = {
  readonly folder: string;
  readonly upstreamUrls?: ReadonlySet<string>;
};

/**
 What `value` holds at this step.
 */
export type RegistryIndex = {
  readonly indexFolder: string;
  readonly summaryFolder: string;
  readonly indexConfigPresent: boolean;
  readonly sparseSummary: boolean;
};

/**
 What `value` holds at this step.
 */
export type CargoHome = {
  readonly registryName?: string;
  readonly index?: RegistryIndex;
  readonly readyGitCheckouts: ReadonlyMap<string, ReadonlySet<string>>;
  readonly gitDatabases: ReadonlyMap<string, readonly GitDatabase[]>;
  readonly summaryChecks: Map<string, string | typeof NO_REASON>;
  readonly crateChecks: Map<string, string | typeof NO_REASON>;
  readonly revisionQuestions: Map<string, Promise<boolean>>;
};

/**
 What `value` holds at this step.
 */
export type FetchDecision = {
  readonly fetch: boolean;
  readonly reason: string;
};

/**
 What `value` holds at this step.
 */
export type HoldsRevision = (question: {
  readonly databaseFolder: string;
  readonly revision: string;
}) => Promise<boolean>;

//endregion Types

//region Shared file reads

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = isHexText;
 ```

 @param text - The text input.

 @returns The result of this step.
 */
export function isHexText(text: string,): boolean {
  /**
   What `hex` holds at this step.
   */
  const hex = '0123456789abcdef';
  for (const character of text) {
    if (!hex.includes(character,))
      return false;
  }
  return true;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = isGitRevision;
 ```

 @param text - The text input.

 @returns The result of this step.
 */
export function isGitRevision(text: string,): boolean {
  if ((text.length < MINIMUM_GIT_REVISION_LENGTH) || (text.length > MAX_GIT_REVISION_LENGTH))
    return false;
  return isHexText(text,);
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = statOf;
 ```

 @param path - The path input.

 @returns The result of this step.
 */
export async function statOf(path: string,): Promise<Stats | typeof NO_STAT> {
  try {
    return await stat(path,);
  }
  catch (error) {
    if (Error.isError(error,))
      return NO_STAT;
    throw error;
  }
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = entriesOf;
 ```

 @param path - The path input.

 @returns The result of this step.
 */
export async function entriesOf(path: string,): Promise<Dirent[]> {
  try {
    return await readdir(
      path,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = textOf;
 ```

 @param path - The path input.

 @returns The result of this step.
 */
export async function textOf(path: string,): Promise<string | typeof NO_TEXT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,))
      return NO_TEXT;
    throw error;
  }
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = firstByteOf;
 ```

 @param path - The path input.

 @returns The result of this step.
 */
export async function firstByteOf(path: string,): Promise<number | typeof NO_BYTE> {
  try {
    /**
     What `handle` holds at this step.
     */
    const handle = await open(
      path,
      'r',
    );
    try {
      /**
       What `buffer` holds at this step.
       */
      const buffer = Buffer.alloc(1,);
      /**
       What `read` holds at this step.
       */
      const read = await handle.read(
        buffer,
        0,
        1,
        0,
      );
      /**
       What `anonymous` holds at this step.
       */
      const [byte] = buffer;
      await handle.close();
      return (read.bytesRead === 1) && (byte !== undefined) ? byte : NO_BYTE;
    }
    catch (error) {
      await handle.close();
      if (Error.isError(error,))
        return NO_BYTE;
      throw error;
    }
  }
  catch (error) {
    if (Error.isError(error,))
      return NO_BYTE;
    throw error;
  }
}

//endregion Shared file reads

/**
 What `SHORTEST_GIT_CHECKOUT_NAME` holds at this step.
 */
export const SHORTEST_GIT_CHECKOUT_NAME = 7;
/**
 What `GIT_QUESTION_CEILING_MILLISECONDS` holds at this step.
 */
export const GIT_QUESTION_CEILING_MILLISECONDS = 10_000;
/**
 What `MINIMUM_GIT_REVISION_LENGTH` holds at this step.
 */
const MINIMUM_GIT_REVISION_LENGTH = 7;
