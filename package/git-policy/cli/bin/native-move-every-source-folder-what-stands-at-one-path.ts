/**
 What the filesystem holds at one path: whether an entry stands there, and the names of one folder's entries.

 Every reading here answers a missing path as an answer and not as a fault, because a walk of a source tree meets
 folders a sweep has already moved and folders the data names and the tree never held. The two readings stand in place
 of Node's synchronous predicates, which this package's lint refuses: a synchronous read blocks the whole process on a
 tree another session may be writing.

 A path this account may not examine is not the same answer as a path that stands nowhere, so only the kernel's "no
 such file" reads as absence and every other refusal is thrown to the caller.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  readdir,
  stat,
} from 'node:fs/promises';

/**
 Whether the filesystem holds an entry at one path.

 @param path - the path to look for, which an entry of any kind may answer

 @returns whether an entry stands there

 @throws the kernel's own refusal when the path can be neither found nor read

 @example
 ```ts
 const stands = await standsAt({ path: join(crateRoot, 'src', 'native') });
 ```
 */
export async function standsAt({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (error) {
    if (!isAbsence({ error, })) throw error;
    return false;
  }
}

/**
 The names one folder's entries carry, or none when no folder stands at the path.

 @param path - the folder's path

 @returns the entry names in the order the kernel lists them, and an empty list when no folder stands there

 @throws the kernel's own refusal when the folder stands and cannot be read

 @example
 ```ts
 const linkNames = await entriesUnder({ path: join(crateRoot, 'src', folder, 'uses') });
 ```
 */
export async function entriesUnder({ path, }: {
  readonly path: string;
},): Promise<readonly string[]> {
  try {
    return await readdir(path,);
  }
  catch (error) {
    if (!isAbsence({ error, })) throw error;
    return [];
  }
}

/**
 Whether a caught value is the kernel's answer that nothing stands at a path.

 @param error - the caught value

 @returns whether the value is a Node error whose `code` names `ENOENT`

 @example
 ```ts
 isAbsence({ error: Object.assign(new Error('gone'), { code: 'ENOENT' }) }); // true
 ```
 */
export function isAbsence({ error, }: {
  readonly error: unknown;
},): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === 'ENOENT');
}
