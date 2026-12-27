/**
 The record of the last refresh of the Pi plugins' built files: what commit it brought them to, when, and the fingerprint of each file.

 `built-files-of-the-pi-plugins.ts` re-exports these at the path callers knew.

 @module
 */

import {
  stat,
} from 'node:fs/promises';
import {
  join,
  relative,
  sep,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { isRecord, } from './read-pi-fields.ts';

/**
 How many tab-separated fields one built-file stamp holds: its path, size, modification time and inode.
 */
const STAMP_FIELD_COUNT = 4;

//region The record of the last refresh

/**
 What one refresh wrote: the commit of the main checkout it brought the built files to, when it ended, and the fingerprint of every
 file it left behind.
 */
export type BuiltFilesStamp = {
  /**
   The commit the main checkout stood at when the refresh ended, as `git rev-parse HEAD` answered.
   */
  readonly head: string;

  /**
   When the refresh ended, as an ISO 8601 instant, which a reader of the record needs and no decision rests on.
   */
  readonly refreshedAt: string;

  /**
   Each plugin's name against the fingerprint of the built file the refresh left, so a later reader can tell one build from another.
   */
  readonly files: Readonly<Record<string, string>>;

  /**
   Each plugin's name against the path, size, modification time and inode of its built file when the refresh ended, so a start can
   ask one cheap question by stat alone and skip the walk and hashing when every file is still the one this record left.
   */
  readonly stamps?: Readonly<Record<string, string>>;
};

/**
 Reads the record a refresh wrote, when the file holds one.

 A record this cannot read is no record: the caller refreshes, which is the safe direction, because a rebuild that changes nothing
 costs the build and a start that loads code older than main costs the run.

 @param text - what the record file holds

 @returns the record, or no record when the text is not one

 @example
 ```ts
 const { stamp } = readsAsBuiltFilesStamp({ text: await readFile(path, 'utf8',), },);
 ```
 */
export function readsAsBuiltFilesStamp({ text, }: { readonly text: string },): { readonly stamp?: BuiltFilesStamp } {
  /**
   The file as a value, which is what the text parses to.
   */
  const read = attemptToParse({ text, },);
  if (!read.ok) {
    return {};
  }
  /**
   The parsed value, which is a record when the file is one.
   */
  const parsed = read.value;
  if (!isRecord(parsed,)) {
    return {};
  }
  /**
   The commit the record names.
   */
  const {head} = parsed;
  /**
   The instant the record names.
   */
  const {refreshedAt} = parsed;
  /**
   The fingerprints the record names.
   */
  const {files} = parsed;
  /**
   The metadata stamps the record names, of another version of this record or none at all.
   */
  const {stamps} = parsed;
  if (((typeof head) !== 'string') || ((typeof refreshedAt) !== 'string')
    || (!isRecord(files,))) {
    return {};
  }
  /**
   The fingerprints as a map of plugin name to fingerprint, keeping only the entries spelled as text.
   */
  const fingerprints: Record<string, string> = {};
  for (const [name, fingerprint,] of Object.entries(files,)) {
    if ((typeof fingerprint) === 'string') {
      fingerprints[name] = fingerprint;
    }
  }
  /**
   The metadata stamps as a map of plugin name to stamp text, when the record carries one.
   */
  const metadataStamps: Record<string, string> = {};
  if (isRecord(stamps,)) {
    for (const [name, stamp] of Object.entries(stamps,)) {
      if ((typeof stamp) === 'string') {
        metadataStamps[name] = stamp;
      }
    }
  }
  return { stamp: {
    head,
    refreshedAt,
    files: fingerprints,
    ...((isRecord(stamps,)) ? { stamps: metadataStamps, } : {}),
  }, };
}

/**
 One plugin's built file as the record names it: the plugin's name and the file a build wrote.
 */
export type BuiltFileOfAPlugin = {
  /**
   The plugin's folder below the checkout, which the record keys on.
   */
  readonly name: string;

  /**
   The built file's absolute path.
   */
  readonly builtFile: string;
};

/**
 The metadata stamp of one built file: its path below the checkout, size, modification time and inode.

 @param mainCheckout - the checkout the built file belongs to

 @param builtFile - the built file's absolute path

 @returns the stamp, absent when no ordinary file is there

 @example
 ```ts
 const { stamp } = await builtFileStampOf({ mainCheckout: '/repo', builtFile: '/repo/package/x/dist/index.mjs', });
 ```
 */
async function builtFileStampOf({
  mainCheckout,
  builtFile,
}: {
  readonly mainCheckout: string;
  readonly builtFile: string;
},): Promise<{ readonly stamp?: string }> {
  try {
    /**
     The built file's metadata, which needs no opening of the file.
     */
    const found = await stat(
      builtFile,
      { bigint: true, },
    );
    if (!found.isFile()) {
      return {};
    }
    /**
     The file's path below the checkout, with forward slashes whatever the platform's separator is.
     */
    const path = relative(
      mainCheckout,
      builtFile,
    )
      .split(sep,)
      .join('/',);
    return { stamp: `${path}\t${String(found.size,)}\t${String(found.mtimeNs,)}\t${String(found.ino,)}`, };
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') {
      return {};
    }
    throw error;
  }
}

/**
 The metadata stamps of every plugin's built file.

 @param mainCheckout - the checkout the built files belong to

 @param plugins - the plugins whose built files are stamped

 @returns each plugin's name against its built file's stamp, at most one entry per plugin

 @throws whatever a look gave other than a missing built file

 @example
 ```ts
 const stamps = await builtFileStampsOf({ mainCheckout: '/repo', plugins, });
 ```
 */
export async function builtFileStampsOf({
  mainCheckout,
  plugins,
}: {
  readonly mainCheckout: string;
  readonly plugins: readonly BuiltFileOfAPlugin[];
},): Promise<Record<string, string>> {
  /**
   What every plugin's built file answered.
   */
  const answers = await Promise.all(plugins.map(async function stampOf(plugin,) {
    return {
      name: plugin.name,
      ...(await builtFileStampOf({
        mainCheckout,
        builtFile: plugin.builtFile,
      },)),
    };
  },));
  /**
   The stamps, keyed by plugin name, with a missing built file left out.
   */
  const stamps: Record<string, string> = {};
  for (const answer of answers) {
    if (answer.stamp !== undefined) {
      stamps[answer.name] = answer.stamp;
    }
  }
  return stamps;
}

/**
 Says whether every built file the record names still has the metadata stamp the record wrote.

 @param mainCheckout - the checkout the built files belong to

 @param stamps - the stamps the record holds, absent when it holds none

 @param names - the plugin names the record's fingerprints name

 @returns whether every named plugin has a stamp and its built file matches it now

 @example
 ```ts
 const same = await builtFilesMatchStamps({ mainCheckout: '/repo', stamps, names: ['package/pi-plugin/x',], });
 ```
 */
export async function builtFilesMatchStamps({
  mainCheckout,
  stamps,
  names,
}: {
  readonly mainCheckout: string;
  readonly stamps?: Readonly<Record<string, string>>;
  readonly names: readonly string[];
},): Promise<boolean> {
  if (stamps === undefined) {
    return false;
  }
  /**
   The plugins the record's stamps cover.
   */
  const stampedNames = Object.keys(stamps,);
  if (stampedNames.length !== names.length) {
    return false;
  }
  /**
   Whether each named plugin's built file still matches its stamp.
   */
  const matches = await Promise.all(names.map(async function matchesOne(name,) {
    /**
     The stamp the record holds for that plugin.
     */
    const stamp = stamps[name];
    if (stamp === undefined) {
      return false;
    }
    /**
     The stamp's fields: path, size, modification time and inode.
     */
    const fields = stamp.split('\t',);
    if (fields.length !== STAMP_FIELD_COUNT) {
      return false;
    }
    /**
     The four fields of one stamp: path, size, modification time and inode.
     */
    const [path, size, mtime, inode,] = fields;
    if (path === undefined) {
      return false;
    }
    if (size === undefined) {
      return false;
    }
    if (mtime === undefined) {
      return false;
    }
    if (inode === undefined) {
      return false;
    }
    try {
      /**
       The built file's metadata now.
       */
      const found = await stat(
        join(
          mainCheckout,
          path,
        ),
        { bigint: true, },
      );
      return found.isFile()
        && (String(found.size,) === size)
        && (String(found.mtimeNs,) === mtime)
        && (String(found.ino,) === inode);
    }
    catch (error) {
      // A built file that is gone or cannot be stat-ed is one the cheap question cannot prove unchanged.
      void caughtValueText(error,);
      return false;
    }
  },));
  return matches.every(Boolean,);
}

/**
 What a text parsed to, which is either a value or the complaint of a text that is not JSON at all.
 */
type ParsedText =
  | {
    readonly ok: true;
    readonly value: unknown
  }
    | {
      readonly ok: false;
      readonly reason: string
    };

/**
 Parses a text that may be no JSON at all.

 @param text - what the file holds

 @returns the value, or why the text is not JSON

 @example
 ```ts
 const read = attemptToParse({ text: await readFile(path, 'utf8',), },);
 ```
 */
function attemptToParse({ text, }: { readonly text: string },): ParsedText {
  try {
    return {
      ok: true,
      value: JSON.parse(text,) as unknown,
    };
  }
  catch (error) {
    // A text that is not JSON is a record this refresh writes again, and the reason is what the caller tells a reader.
    return {
      ok: false,
      reason: caughtValueText(error,),
    };
  }
}

/**
 Says whether the record is the one this start may trust.

 A record belongs to one commit: another commit changed sources this repository's bundles are made from, and nothing but a refresh at
 that commit knows what the files hold.

 @param recorded - what the checkout's record said, which holds no record when the folder holds none

 @param head - the commit the main checkout stands at now

 @returns whether the built files are the ones this commit would produce, as far as a record can say

 @example
 ```ts
 const current = stampIsCurrentFor({ recorded, head: 'deadbeef', },);
 ```
 */
export function stampIsCurrentFor({
  recorded,
  head,
}: {
  readonly recorded: { readonly stamp?: BuiltFilesStamp };
  readonly head: string;
},): boolean {
  return (recorded.stamp !== undefined) && (recorded.stamp
    .head
    === head);
}

//endregion The record of the last refresh
