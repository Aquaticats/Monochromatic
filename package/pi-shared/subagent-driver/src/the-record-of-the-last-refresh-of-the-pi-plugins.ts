/**
 The record of the last refresh of the Pi plugins' built files: what commit it brought them to, when, and the fingerprint of each file.

 `built-files-of-the-pi-plugins.ts` re-exports these at the path callers knew.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isRecord, } from './read-pi-fields.ts';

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
  return { stamp: {
    head,
    refreshedAt,
    files: fingerprints,
  }, };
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
