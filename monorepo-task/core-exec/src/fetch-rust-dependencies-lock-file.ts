/**
 Reads the package entries of a Cargo lock file and the Cargo-home markers that decide whether its crates are present.

 The markers are Cargo's own, read from its source on 2026-11-13: a registry crate's source folder gets `.cargo-ok`
 holding `{"v":1}` only after its last file is unpacked (`src/sources/registry/mod.rs`, `unpack_package`), and a git
 checkout's folder gets an empty `.cargo-ok` only after its reset finished (`src/sources/git/utils.rs`,
 `CheckoutGuard`). A folder without its marker is absent or half written, and a concurrent Cargo can make a reader see
 exactly that, so a missing or unknown marker yields a fetch rather than trust.
 */

import type {
  Dirent,
  Stats,
} from 'node:fs';
import {
  open,
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';

/**
 Cargo's completion marker inside an unpacked registry crate's source folder.
 */
export const REGISTRY_UNPACK_MARKER = '.cargo-ok';
/**
 The marker text Cargo writes after unpacking; a wrong value marks a format this reader does not know.
 */
export const REGISTRY_UNPACK_MARKER_CONTENT = '{"v":1}';
/**
 Cargo's completion marker inside a finished git checkout; it is empty and its existence is the promise.
 */
export const GIT_CHECKOUT_MARKER = '.cargo-ok';
/**
 The two lock-file source spellings of crates.io's registry, git-protocol and sparse.
 */
export const CRATES_IO_SOURCES: ReadonlySet<string> = new Set([
  'registry+https://github.com/rust-lang/crates.io-index',
  'registry+sparse+https://index.crates.io/',
],);
/**
 Cargo names its crates.io cache folders after the index host plus a hash of the URL.
 */
export const CRATES_IO_FOLDER_PREFIXES: readonly string[] = [
  'index.crates.io-',
  'github.com-',
];
/**
 The sparse index's config; `cargo metadata --offline` cannot resolve without a non-empty one.
 */
export const INDEX_CONFIG_FILE = 'config.json';
/**
 The sparse index stores cached crate summaries under this folder.
 */
export const SPARSE_SUMMARY_FOLDER = '.cache';
/**
 First byte of a cached sparse summary; 3 is Cargo's `CURRENT_CACHE_VERSION` in the 1.101.0-nightly source read.
 */
export const SUMMARY_CACHE_VERSION: number = 3;
/**
 Longest git revision accepted: a SHA-256 repository's 64 hex digits.
 */
export const MAX_GIT_REVISION_LENGTH: number = 64;
/**
 A failed stat, distinct from a successful stat of an empty path.
 */
export const NO_STAT: unique symbol = Symbol('NO_STAT: the stat could not be read',);
/**
 A failed text read, distinct from an empty file.
 */
export const NO_TEXT: unique symbol = Symbol('NO_TEXT: the text file could not be read',);
/**
 A failed first-byte read, distinct from a zero byte.
 */
export const NO_BYTE: unique symbol = Symbol('NO_BYTE: the first byte could not be read',);
/**
 Every marker is present, so the crate needs no fetch.
 */
export const NO_REASON: unique symbol = Symbol('NO_REASON: every marker is present',);
/**
 No single crates.io registry index was found under the Cargo home.
 */
export const NO_INDEX: unique symbol = Symbol('NO_INDEX: no single crates.io registry index was found',);
/**
 The lock file could not be parsed into packages.
 */
export const NOT_A_LOCK: unique symbol = Symbol('NOT_A_LOCK: the lock file was not understood',);
/**
 The package entry carries no source text, meaning it is a path package.
 */
export const NO_SOURCE: unique symbol = Symbol('NO_SOURCE: the package has no source text',);
/**
 Shortest git revision, and the abbreviated name Cargo gives a checkout folder.
 */
export const SHORTEST_GIT_CHECKOUT_NAME = 7;
/**
 Ceiling for asking a git database about a revision; a `git cat-file` took 30 to 40 ms on this machine in 2026.
 */
export const GIT_QUESTION_CEILING_MILLISECONDS = 10_000;

/**
 Parsed package row needed by the fetch judgment.
 */
export type LockPackage = {
  readonly name: string;
  readonly version: string;
  readonly source?: string;
};

/**
 One git database directory and the upstream URLs its `FETCH_HEAD` records.
 */
export type GitDatabase = {
  readonly folder: string;
  readonly upstreamUrls?: ReadonlySet<string>;
};

/**
 Registry index paths and whether the two files the offline reader needs are present.
 */
export type RegistryIndex = {
  readonly indexFolder: string;
  readonly summaryFolder: string;
  readonly indexConfigPresent: boolean;
  readonly sparseSummary: boolean;
};

/**
 Cargo-home facts read once for every lock file of one pass.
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
 Whether `cargo fetch --locked` has anything to download for a lock file, and the reason shown to the reader.
 */
export type FetchDecision = {
  readonly fetch: boolean;
  readonly reason: string;
};

/**
 Answers whether a git database holds a revision, injected by tests in place of the real git question.
 */
export type HoldsRevision = (question: {
  readonly databaseFolder: string;
  readonly revision: string;
}) => Promise<boolean>;

/**
 Tells whether text consists only of lowercase hex digits.

 @param text - text to check

 @returns true when every character is `0` to `9` or `a` to `f`

 @internal
 */
export function isHexText(text: string,): boolean {
  for (const character of text) {
    if (!'0123456789abcdef'.includes(character,)) return false;
  }
  return true;
}

/**
 Tells whether text has the length and digits of a git revision, from seven digits up to SHA-256's 64.

 @param text - text to check

 @returns true when the text can name a git revision

 @internal
 */
export function isGitRevision(text: string,): boolean {
  if ((text.length < SHORTEST_GIT_CHECKOUT_NAME) || (text.length > MAX_GIT_REVISION_LENGTH)) return false;
  return isHexText(text,);
}

/**
 Reads a path's metadata, treating an unreadable path as absent.

 @param path - file or directory to stat

 @returns its stats, or the absence marker

 @internal
 */
export async function statOf(path: string,): Promise<Stats | typeof NO_STAT> {
  try {
    return await stat(path,);
  }
  catch (error) {
    if (Error.isError(error,)) return NO_STAT;
    throw error;
  }
}

/**
 Reads a directory's entries, treating an unreadable directory as empty.

 @param path - directory to list

 @returns its entries, or an empty list

 @internal
 */
export async function entriesOf(path: string,): Promise<Dirent[]> {
  try {
    return await readdir(
      path,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (Error.isError(error,)) return [];
    throw error;
  }
}

/**
 Reads a UTF-8 text file, treating an unreadable file as absent.

 @param path - file to read

 @returns its text, or the absence marker

 @internal
 */
export async function textOf(path: string,): Promise<string | typeof NO_TEXT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,)) return NO_TEXT;
    throw error;
  }
}

/**
 Reads the first byte of a file without loading the rest.

 @param path - file to open

 @returns its first byte, or the absence marker when unreadable or empty

 @internal
 */
export async function firstByteOf(path: string,): Promise<number | typeof NO_BYTE> {
  try {
    /**
     Open handle, closed on both the success and the failure path.
     */
    const handle = await open(path,);
    try {
      /**
       One-byte window the read fills.
       */
      const buffer = Buffer.alloc(1,);
      /**
       How many bytes the file supplied, zero for an empty file.
       */
      const read = await handle.read(
        buffer,
        0,
        1,
        0,
      );
      await handle.close();
      return (read.bytesRead === 1) && (buffer[0] !== undefined) ? buffer[0] : NO_BYTE;
    }
    catch (error) {
      await handle.close();
      if (Error.isError(error,)) return NO_BYTE;
      throw error;
    }
  }
  catch (error) {
    if (Error.isError(error,)) return NO_BYTE;
    throw error;
  }
}

/**
 Reads one `[[package]]` block's double-quoted `name`, `version` and `source` fields.

 @param block - text following a `[[package]]` header

 @returns the fields found before the next table header

 */
function fieldsOfBlock(block: string,): Map<string, string> {
  /**
   Collected fields of this package block.
   */
  const fields = new Map<string, string>();
  for (const rawLine of block.split('\n',)) {
    /**
     Trimmed line; a new table header ends this package's fields.
     */
    const line = rawLine.trim();
    if (line.startsWith('[',)) break;
    /**
     Position of the separator; a line without it is not a string field.
     */
    const at = line.indexOf(' = "',);
    if (at === (-1)) continue;
    /**
     Text after the opening quote, which must end in the closing quote.
     */
    const rest = line.slice(at + ' = "'.length,);
    if (!rest.endsWith('"',)) continue;
    /**
     Field name before the separator, kept only for the three fields this reader needs.
     */
    const key = line.slice(
      0,
      at,
    );
    /**
     Unquoted field value; one holding a quote is not a plain lock-file string.
     */
    const value = rest.slice(
      0,
      -1,
    );
    if ((!value.includes('"',)) && ((key === 'name') || (key === 'version')
      || (key === 'source')))
      fields.set(
        key,
        value,
      );
  }
  return fields;
}

/**
 Turns one parsed field map into a package row, refusing a block without its name or version.

 @param fields - fields of one package block

 @returns the row, or the malformed-lock marker

 */
function packageOfFields(fields: Map<string, string>,): LockPackage | typeof NO_SOURCE {
  /**
   Package name; every lock entry needs one.
   */
  const name = fields.get('name',);
  /**
   Locked version; every lock entry needs one.
   */
  const version = fields.get('version',);
  if ((name === undefined) || (version === undefined)) return NO_SOURCE;
  /**
   Optional source; path packages carry none.
   */
  const source = fields.get('source',);
  return {
    name,
    version,
    ...(source === undefined ? {} : { source, }),
  };
}

/**
 Parses the `[[package]]` entries of a lock file.

 @param text - whole lock-file text

 @returns package rows, or the malformed-lock marker when a block lacks its required fields

 @internal
 */
export function lockPackages(text: string,): readonly LockPackage[] | typeof NOT_A_LOCK {
  /**
   One block per package, without the file's leading text.
   */
  const blocks = text.split('[[package]]',)
    .slice(1,);
  /**
   Parsed packages in lock-file order.
   */
  const packages: LockPackage[] = [];
  for (const block of blocks) {
    /**
     Result of this block's fields.
     */
    const parsed = packageOfFields(fieldsOfBlock(block,),);
    if (parsed === NO_SOURCE) return NOT_A_LOCK;
    packages.push(parsed,);
  }
  return packages;
}

/**
 Tells whether a package row names a registry source.

 @param entry - parsed package row

 @returns true when its source begins with `registry+`

 @internal
 */
export function isRegistryPackage(entry: LockPackage,): boolean {
  return entry.source
    ?.startsWith('registry+',)
    === true;
}

/**
 Tells whether a package row names a git source.

 @param entry - parsed package row

 @returns true when its source begins with `git+`

 @internal
 */
export function isGitPackage(entry: LockPackage,): boolean {
  return entry.source
    ?.startsWith('git+',)
    === true;
}

/**
 Returns a package row's source text, or the no-source marker for a path package.

 @param entry - parsed package row

 @returns the source text or the marker

 @internal
 */
export function sourceOf(entry: LockPackage,): string | typeof NO_SOURCE {
  return entry.source ?? NO_SOURCE;
}
