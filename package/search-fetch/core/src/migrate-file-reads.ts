/**
 Reads and presence checks the old files of the one-time credential migration.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';

//region Constants

/**
 Mode for a disposable fixture or backup directory.
 */
export const PRIVATE_DIRECTORY_MODE = 0o700;

/**
 Mode for private migration files.
 */
export const PRIVATE_FILE_MODE = 0o600;

/**
 Mode for a shell profile that already exists.
 */
export const SHELL_PROFILE_MODE = 0o644;

/**
 Permission mask for an existing file mode.
 */
export const FILE_MODE_MASK = 0o777;

/**
 Backup root below home, matching the repo's scratch convention.
 */
export const BACKUP_ROOT = 'temp/agent';

//endregion Constants


//region Types

/**
 One backed-up file and its original path.
 */
export type BackupEntry = {
  /**
   File name inside the backup directory.
   */
  readonly name: string;
  /**
   Original absolute path restored on failure.
   */
  readonly source: string;
};

/**
 Presence-tagged value; the repo models absence without nullish unions.
 */
export type Present<T> = {
  /**
   Value was absent.
   */
  readonly present: false;
} | {
  /**
   Value was present.
   */
  readonly present: true;
  /**
   The value itself.
   */
  readonly value: T;
};

/**
 Error raised when a file cannot be read or parsed for migration.
 */
export class MigrationReadError extends Error {
  /**
   Creates a read or parse failure with the affected path.
 
   @param message - value-free failure description
 
   @param path - affected path
 
   @param options - original failure, never carrying credential output
   */
  public constructor(
    message: string,
    path: string,
    options?: ErrorOptions,
  ) {
    super(
      `${message}: ${path}`,
      options,
    );
    this.name = 'MigrationReadError';
  }
}

//endregion Types


/**
 Return whether value is a non-null object record.
 
 @param value - unknown value
 
 @returns whether value is a record
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return (value !== null)
    && ((typeof value) === 'object')
    && (!Array.isArray(value,));
}

/**
 Return whether a filesystem error is a missing-file error.
 
 @param error - unknown error
 
 @returns whether error has the ENOENT code

 @example
 ```ts
 isMissingFile(error);
 ```
 */
export function isMissingFile(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

//region Files

/**
 Read optional text.
 
 @param path - text file path
 
 @returns presence-tagged text
 
 @throws when the file is unreadable for a reason other than absence
  
 @example
 ```ts
 const text = await readTextIfPresent({ path: '/tmp/profile' });
 ```
 */
export async function readTextIfPresent(
  { path, }: { readonly path: string; },
): Promise<Present<string>> {
  try {
    return {
      present: true,
      value: await readFile(
        path,
        'utf8',
      ),
    };
  }
  catch (error: unknown) {
    if (isMissingFile(error,))
      return { present: false, };
    throw new MigrationReadError(
      'cannot read text',
      path,
      { cause: error, },
    );
  }
}

/**
 Parse JSON text as an object without exposing parser input in diagnostics.
 
 @param text - raw file text
 
 @param path - path used in diagnostics
 
 @returns parsed object
 
 @throws when the text is not a JSON object
 */
function parseJsonObject(
  {
    text,
    path,
  }: {
    readonly text: string;
    readonly path: string;
  },
): Readonly<Record<string, unknown>> {
  try {
    /**
     Local value for parsed.
     */
    const parsed = JSON.parse(text,) as unknown;
    if (!isRecord(parsed,))
      throw new MigrationReadError(
        'JSON root must be an object',
        path,
      );
    return parsed;
  }
  catch (error: unknown) {
    if (error instanceof MigrationReadError)
      throw error;
    throw new MigrationReadError(
      'cannot parse JSON',
      path,
      { cause: error, },
    );
  }
}

/**
 Read optional JSON text and parse it as an object.
 
 @param path - JSON file path
 
 @returns presence-tagged parsed record
 
 @throws when the file is unreadable or not a JSON object
  
 @example
 ```ts
 const record = await readJsonIfPresent({ path: '/tmp/config.json' });
 ```
 */
export async function readJsonIfPresent(
  { path, }: { readonly path: string; },
): Promise<Present<Readonly<Record<string, unknown>>>> {
  /**
   Local value for text.
   */
  const text = await readTextIfPresent({ path, },);
  if (!text.present)
    return { present: false, };
  return {
    present: true,
    value: parseJsonObject({
      text: text.value,
      path,
    }),
  };
}

/**
 Require an existing regular file.
 
 @param path - candidate path
 
 @param description - human-readable file kind
 
 @throws when the path is absent or not a regular file
  
 @example
 ```ts
 await requireFile({ path: '/repo/.env.local.json', description: 'store' });
 ```
 */
export async function requireFile(
  {
    path,
    description,
  }: {
    readonly path: string;
    readonly description: string;
  },
): Promise<void> {
  try {
    /**
     Local value for metadata.
     */
    const metadata = await stat(path,);
    if (metadata.isFile())
      return;
  }
  catch (error: unknown) {
    if (!isMissingFile(error,))
      throw error;
  }
  throw new MigrationReadError(
    `missing ${description}`,
    path,
  );
}

/**
 Read one optional credential string from a config record.
 
 @param record - presence-tagged config record
 
 @param key - top-level key to read
 
 @param path - config path used in diagnostics
 
 @returns presence-tagged trimmed credential
 
 @throws when the field is present but not a non-empty string
  
 @example
 ```ts
 const value = credentialValue({ record, key: 'exaApiKey', path });
 ```
 */
export function credentialValue(
  {
    record,
    key,
    path,
  }: {
    readonly record: Present<Readonly<Record<string, unknown>>>;
    readonly key: string;
    readonly path: string;
  },
): Present<string> {
  if (!record.present)
    return { present: false, };
  /**
   Local value for value.
   */
  const value = record.value[key];
  if (value === undefined)
    return { present: false, };
  if ((typeof value) !== 'string')
    throw new MigrationReadError(
      `${key} must be a string`,
      path,
    );
  /**
   Local value for trimmed.
   */
  const trimmed = value.trim();
  if (trimmed === '')
    throw new MigrationReadError(
      `${key} must not be blank`,
      path,
    );
  return {
    present: true,
    value: trimmed,
  };
}

//endregion Files
