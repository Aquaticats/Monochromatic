/**
 What the plugins of this repository ask Pi to load, what this repository owes it, and the words a reader is given when that debt
 was paid or could not be.

 Pi loads each plugin from the file the plugin's `package.json` names under `pi.extensions`, and for this repository that file is a
 build product Git ignores (`../README.md`, "The built files Pi loads"). A merge changes sources and rebuilds nothing, so the file Pi
 loads can be older than the code it was made from. This module holds the half of that which reads no disk: which entry of a manifest
 owes a build, what the record of the last refresh says, and the lines a start prints. The half that reads and writes is
 `./bringing-the-built-files-of-the-pi-plugins-up-to-date.ts`.

 @module
 */

import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isRecord, } from './read-pi-fields.ts';

//region Constants

/**
 The path parts, below the main checkout, that hold every package whose built file Pi loads.
 */
export const PI_PLUGIN_FOLDER_PARTS: readonly string[] = [
  'package',
  'pi-plugin',
];

/**
 The manifest field Pi reads the entry points from, spelled as Pi's own loader spells it (`readPiManifest` in the installed
 `@earendil-works/pi-coding-agent`, `dist/core/pi-manifest.js`).
 */
export const PI_EXTENSIONS_FIELD = 'extensions';

/**
 The extension of an entry Pi runs by stripping its types, which is the one kind of entry no build owes.
 */
export const SOURCE_ENTRY_EXTENSION = '.ts';

/**
 The command a person mends one plugin with by hand, which the line naming a failed rebuild carries, spelled as the package's own
 `mise.toml` declares its build task.
 */
export const BUILD_TASK_OF_A_PLUGIN = 'build';

//endregion Constants

//region What one plugin folder asks Pi to load

/**
 One package of this repository whose built file Pi loads: the entry is a file a build writes, so it can be older than the sources.
 */
export type PiPluginBuiltFile = {
  /**
   The package's own name, without its scope, which is the last part of its folder and the word a reader is given.
   */
  readonly name: string;

  /**
   The folder the package's own files live in.
   */
  readonly folder: string;

  /**
   The file Pi loads, resolved against that folder.
   */
  readonly builtFile: string;
};

/**
 A `package.json` that cannot be read as the manifest it is.
 */
export class PluginManifestUnreadableError extends Error {
  /**
   The folder whose manifest could not be read.
   */
  readonly folder: string;

  /**
   @param folder - the package folder the manifest sits in

   @param reason - what the reader answered
   */
  constructor({
    folder,
    reason,
  }: {
    readonly folder: string;
    readonly reason: string
  },) {
    super(`the manifest of ${folder} cannot be read as a Pi package: ${reason}`,);
    this.name = 'PluginManifestUnreadableError';
    this.folder = folder;
  }
}

/**
 Reads what one plugin folder asks Pi to load, when that is a file a build writes.

 An entry that is TypeScript source owes no build, and a folder that names no entry owes none either: Pi would discover nothing for it,
 and nothing this repository could rebuild would change what a start loads.

 @param name - the package's own name, which the line naming it uses

 @param folder - the package folder the manifest sits in

 @param manifestText - the text of that folder's `package.json`

 @returns the built file Pi loads, or no entry when this folder owes no build

 @throws PluginManifestUnreadableError when the text is not a JSON object

 @example
 ```ts
 const built = builtFilesOfPluginFolder({ name: 'statusline', folder: '/repo/package/pi-plugin/statusline', manifestText, },);
 ```
 */
export function builtFilesOfPluginFolder({
  name,
  folder,
  manifestText,
}: {
  readonly name: string;
  readonly folder: string;
  readonly manifestText: string;
},): readonly PiPluginBuiltFile[] {
  /**
   The manifest as a value, which is what the text parses to.
   */
  const manifest = parsedJsonOf({
    folder,
    manifestText,
  },);
  /**
   The `pi` field, which Pi reads the entry points from.
   */
  const pi = isRecord(manifest,) ? manifest.pi : undefined;
  if (!isRecord(pi,)) {
    return [];
  }
  /**
   The entries Pi would load, keeping only the ones the manifest spells as text.
   */
  const declared = pi[PI_EXTENSIONS_FIELD];
  if (!Array.isArray(declared,)) {
    return [];
  }
  /**
   The same entries, read as values of no stated kind so nothing they hold is trusted.
   */
  const entries: readonly unknown[] = declared;
  /**
   The first declared entry a build writes, which is the one Pi loads first and the one this repository owes.
   */
  const built = entries.find(function isABuiltEntry(entry: unknown,): boolean {
    return ((typeof entry) === 'string') && (!entry.endsWith(SOURCE_ENTRY_EXTENSION,));
  },);
  if ((typeof built) !== 'string') {
    return [];
  }
  return [{
    name,
    folder,
    builtFile: join(
      folder,
      built,
    ),
  },];
}

/**
 Reads a manifest's text as the JSON value it holds.

 @param folder - the package folder the manifest sits in, which the complaint names

 @param manifestText - the text of that folder's `package.json`

 @returns what the text parses to

 @throws PluginManifestUnreadableError when the text is not a JSON object

 @example
 ```ts
 const manifest = parsedJsonOf({ folder: '/repo/package/pi-plugin/x', manifestText, },);
 ```
 */
function parsedJsonOf({
  folder,
  manifestText,
}: {
  readonly folder: string;
  readonly manifestText: string;
},): unknown {
  try {
    /**
     The text as a value, which is anything until it is asked what it is.
     */
    const parsed = JSON.parse(manifestText,) as unknown;
    if (!isRecord(parsed,)) {
      throw new PluginManifestUnreadableError({
        folder,
        reason: 'it does not hold a JSON object',
      },);
    }
    return parsed;
  }
  catch (error) {
    if (error instanceof PluginManifestUnreadableError) {
      throw error;
    }
    throw new PluginManifestUnreadableError({
      folder,
      reason: caughtValueText(error,),
    },);
  }
}

//endregion What one plugin folder asks Pi to load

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

//region The lines a start prints

/**
 The line naming the files a refresh brought up to date, or no line when it brought none.

 A merge that changed no source a bundle is made from leaves every file as it was, and a start that printed that would teach a reader
 to skip the line that matters.

 @param mainCheckout - the checkout whose built files were rebuilt

 @param head - the commit they were brought to

 @param rebuilt - the plugins whose built file changed, in the order the folders were read

 @param offered - how many plugins this repository asked a build of

 @returns the line, or no lines when no built file changed

 @example
 ```ts
 const lines = linesOfTheFilesRebuilt({ mainCheckout: '/repo', head: 'deadbeef', rebuilt: ['statusline'], offered: 17, },);
 ```
 */
export function linesOfTheFilesRebuilt({
  mainCheckout,
  head,
  rebuilt,
  offered,
}: {
  readonly mainCheckout: string;
  readonly head: string;
  readonly rebuilt: readonly string[];
  readonly offered: number;
},): readonly string[] {
  if (rebuilt.length === 0) {
    return [];
  }
  return [
    `pi plugins: ${String(rebuilt.length,)} of ${String(offered,)} built files in ${mainCheckout} were older than main at ${head}`
      + ` and were rebuilt, so this start loads them: ${rebuilt.join(', ',)}`,
  ];
}

/**
 The line naming one plugin whose rebuild failed, which says why and the command that mends it by hand.

 The start goes ahead on the file that was there: a broken source in `main` stops no run, and the line is what a person needs to know
 that the code this start loads is not the code `main` holds.

 @param mainCheckout - the checkout the rebuild was asked of

 @param name - the plugin whose build failed

 @param head - the commit the rebuild was asked to bring the files to

 @param reason - what the build answered

 @returns the line

 @example
 ```ts
 const line = lineOfAFailedRebuild({ mainCheckout: '/repo', name: 'statusline', head: 'deadbeef', reason: 'exit status 1', },);
 ```
 */
export function lineOfAFailedRebuild({
  mainCheckout,
  name,
  head,
  reason,
}: {
  readonly mainCheckout: string;
  readonly name: string;
  readonly head: string;
  readonly reason: string;
},): string {
  return `pi plugins: could not rebuild ${name} in ${mainCheckout} for main at ${head} (${reason}), so this start loads the file`
    + ` built before it; mend it by hand with mise run //package/pi-plugin/${name}:${BUILD_TASK_OF_A_PLUGIN}`;
}

/**
 The line naming a plugin whose own manifest cannot be read, which no build can mend.

 @param mainCheckout - the checkout the manifest sits in

 @param name - the plugin whose manifest cannot be read

 @param reason - what the reader answered

 @returns the line

 @example
 ```ts
 const line = lineOfAnUnreadableManifest({ mainCheckout: '/repo', name: 'statusline', reason: 'Unexpected token', },);
 ```
 */
export function lineOfAnUnreadableManifest({
  mainCheckout,
  name,
  reason,
}: {
  readonly mainCheckout: string;
  readonly name: string;
  readonly reason: string;
},): string {
  return `pi plugins: ${join(
    mainCheckout,
    'package',
    'pi-plugin',
    name,
    'package.json',
  )} cannot be read (${reason}),`
    + ' so this start loads whatever file that folder named before';
}

/**
 The line naming a refresh another start is still doing when this one stops waiting for it.

 @param mainCheckout - the checkout the other refresh is rebuilding

 @returns the line

 @example
 ```ts
 const line = lineOfARefreshAnotherStartIsDoing({ mainCheckout: '/repo', },);
 ```
 */
export function lineOfARefreshAnotherStartIsDoing({ mainCheckout, }: { readonly mainCheckout: string },): string {
  return `pi plugins: another start is still rebuilding the built files in ${mainCheckout},`
    + ' so this start loads the files that were there before it ended';
}

/**
 The line naming a claim that could not be taken for a reason other than another start holding it, which is the checkout's own state.

 @param mainCheckout - the checkout a refresh would build in

 @param reason - what the operating system answered

 @returns the line

 @example
 ```ts
 const line = lineOfAClaimThatCouldNotBeMade({ mainCheckout: '/repo', reason: 'EACCES: permission denied', },);
 ```
 */
export function lineOfAClaimThatCouldNotBeMade({
  mainCheckout,
  reason,
}: {
  readonly mainCheckout: string;
  readonly reason: string;
},): string {
  return `pi plugins: no start may claim the refresh of the built files in ${mainCheckout} (${reason}),`
    + ' so this start loads the files that are there';
}

/**
 The line naming a record that is there and cannot be read, which makes every plugin's file be built again.

 @param mainCheckout - the checkout whose record cannot be read

 @param reason - what the reader answered

 @returns the line

 @example
 ```ts
 const line = lineOfAnUnreadableRecord({ mainCheckout: '/repo', reason: 'Unexpected token', },);
 ```
 */
export function lineOfAnUnreadableRecord({
  mainCheckout,
  reason,
}: {
  readonly mainCheckout: string;
  readonly reason: string;
},): string {
  return `pi plugins: the record of the last refresh in ${mainCheckout} cannot be read (${reason}),`
    + ' so every built file it names is built again';
}

/**
 The line naming a refresh that ended on something it did not expect, which is every failure this work answers with rather than
 letting it stop a start: a folder, a record or a claim the operating system refused.

 @param mainCheckout - the checkout whose built files were being brought up to date

 @param reason - what the refresh was stopped by

 @returns the line

 @example
 ```ts
 const line = lineOfARefreshThatStopped({ mainCheckout: '/repo', reason: 'EACCES: permission denied, scandir', },);
 ```
 */
export function lineOfARefreshThatStopped({
  mainCheckout,
  reason,
}: {
  readonly mainCheckout: string;
  readonly reason: string;
},): string {
  return `pi plugins: the refresh of the built files in ${mainCheckout} stopped (${reason}),`
    + ' so this start loads the files that are there';
}

//endregion The lines a start prints
