/**
 The extension list of the account's Pi settings, and the one place this plugin has to be in it to be imported first.

 Pi imports extensions in the order they are listed, and the settings entry list is imported before anything Pi discovers in a folder
 (`package-manager.js` of the installed `@earendil-works/pi-coding-agent` 1.7.0 ranks a settings entry 2 and an auto-discovered
 folder 3). So a plugin that must run before the sixteen plugins of this repository has to be the first entry of `extensions`, and
 putting it last there would leave it too late: Pi has already imported the file it was going to rebuild.

 Measured on 2026-11-30 in a disposable home, with a guard plugin listed first: it ran before every other plugin and its rebuild was in
 place for the next import, and the same guard listed last ran after them all.
 Measured there too: a plugin in a repository's own `.pi/extensions/` is imported before the settings entries only when the session
 starts already trusted, because Pi imports the user-scope extensions first while the project's trust is still being resolved.

 @module
 */

import {
  mkdir,
  readFile,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 The folder Pi keeps its configuration in, inside the account's home, when the environment names none.
 */
const PI_AGENT_FOLDER: readonly string[] = [
  '.pi',
  'agent',
];

/**
 The environment variable Pi reads its configuration folder from.
 */
const AGENT_DIR_VARIABLE = 'PI_CODING_AGENT_DIR';

/**
 The settings file inside the configuration folder.
 */
const SETTINGS_FILE_NAME = 'settings.json';

/**
 The file a settings write is built in before it is renamed over the settings file, so a reader never reads half of one.
 */
const TEMPORARY_FILE_NAME = 'settings.json.refresh-before-load.tmp';

/**
 The indentation the settings file is written with, which is what Pi's own writer uses.
 */
const INDENT = 2;

/**
 The position at the top of a list, which is where this plugin has to be.
 */
const FIRST_POSITION = 0;

/**
 The position no list holds, which is what a search for an entry that is not there answers.
 */
const NOT_IN_THE_LIST = -1;

/**
 The path of the filesystem root, which is the one path whose trailing separator is not a spelling of the same folder.
 */
const THE_ROOT = '/';

//endregion Constants

//region The refusal

/**
 A settings file that is there and cannot be read, which is a stop: a file that is absent is the ordinary case of an account that has
 never run Pi, and one that is unreadable must not be overwritten with a file holding only this plugin.

 @example
 ```ts
 throw new SettingsFileUnreadableError({ settingsPath, reason: 'it is not JSON' },);
 ```
 */
export class SettingsFileUnreadableError extends Error {
  /**
   The file that could not be read.
   */
  readonly settingsPath: string;

  /**
   @param settingsPath - the file that could not be read

   @param reason - why it could not be read, in words a person reads

   @param cause - the error underneath, when one was thrown

   @example
   ```ts
   new SettingsFileUnreadableError({ settingsPath, reason: 'it is not JSON' },);
   ```
   */
  constructor({
    settingsPath,
    reason,
    cause,
  }: {
    readonly settingsPath: string;
    readonly reason: string;
    readonly cause?: unknown;
  },) {
    super(
      `The Pi settings file ${settingsPath} is there and could not be read: ${reason}. Nothing was written.`,
      { cause, },
    );
    this.name = 'SettingsFileUnreadableError';
    this.settingsPath = settingsPath;
  }
}

//endregion The refusal

//region Where the settings are

/**
 The folder holding the account's Pi settings.

 @param environment - the variables to read, which a test replaces with its own

 @param home - the account's home folder, used when the environment names none

 @returns the absolute path of the configuration folder

 @example
 ```ts
 const folder = settingsFolderOf({ environment: process.env, home: homedir(), },);
 ```
 */
export function settingsFolderOf({
  environment,
  home,
}: {
  readonly environment: Readonly<Record<string, string>>;
  readonly home: string;
},): string {
  /**
   What the environment names, which is an empty string when it names nothing.
   */
  const named = environment[AGENT_DIR_VARIABLE] ?? '';
  if (named.length > 0) {
    return resolve(named,);
  }
  return resolve(
    home,
    ...PI_AGENT_FOLDER,
  );
}

/**
 The settings file of a configuration folder.

 @param folder - the configuration folder

 @returns the absolute path of `settings.json`

 @example
 ```ts
 const settingsPath = settingsPathIn({ folder: '/home/user/.pi/agent', },);
 ```
 */
export function settingsPathIn({ folder, }: { readonly folder: string; },): string {
  return join(
    folder,
    SETTINGS_FILE_NAME,
  );
}

/**
 The text a settings file holds.

 The two fields say which of the two states a folder is in, rather than one field standing for a value and its absence.
 */
export type SettingsText = {
  /**
   Whether a settings file is there at all.
   */
  readonly found: boolean;

  /**
   What the file holds, which is an empty string when no file is there.
   */
  readonly text: string;
};

/**
 The text of a settings file, or the news that the account has none yet.

 @param settingsPath - the file to read

 @returns what the file holds, and whether it is there

 @throws SettingsFileUnreadableError when the file is there and its text cannot be read

 @example
 ```ts
 const held = await settingsTextOf({ settingsPath, },);
 ```
 */
async function settingsTextOf({ settingsPath, }: { readonly settingsPath: string; },): Promise<SettingsText> {
  try {
    return {
      found: true,
      text: await readFile(
        settingsPath,
        { encoding: 'utf8', },
      ),
    };
  }
  catch (error) {
    // A file that is not there is the ordinary case of an account that has never run Pi, and every other failure is a stop: writing
    // over a file that could not be read would lose what it holds.
    /**
     What the operating system's own message says about the failure.
     */
    const reason = caughtValueText(error,);
    if (reason.includes('ENOENT',)) {
      return {
        found: false,
        text: '',
      };
    }
    throw new SettingsFileUnreadableError({
      settingsPath,
      reason,
      cause: error,
    },);
  }
}

/**
 The object a settings file's text holds.

 @param text - the text as the file holds it

 @param settingsPath - the file, named in the refusal

 @returns the object the text parses to

 @throws SettingsFileUnreadableError when the text is not a JSON object

 @example
 ```ts
 const settings = settingsObjectOf({ text: '{}', settingsPath },);
 ```
 */
function settingsObjectOf({
  text,
  settingsPath,
}: {
  readonly text: string;
  readonly settingsPath: string;
},): Readonly<Record<string, unknown>> {
  /**
   What the text parsed to, before its shape is known.
   */
  const parsed: unknown = parseOrRefuse({
    text,
    settingsPath,
  },);
  if (!isASettingsObject(parsed,)) {
    throw new SettingsFileUnreadableError({
      settingsPath,
      reason: 'it holds no JSON object at the top level',
    },);
  }
  return parsed;
}

/**
 Parses a settings file's text, or refuses it with the file's own name.

 @param text - the text as the file holds it

 @param settingsPath - the file, named in the refusal

 @returns what the text parsed to

 @throws SettingsFileUnreadableError when the text is not JSON

 @example
 ```ts
 const parsed = parseOrRefuse({ text: '{}', settingsPath },);
 ```
 */
function parseOrRefuse({
  text,
  settingsPath,
}: {
  readonly text: string;
  readonly settingsPath: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new SettingsFileUnreadableError({
      settingsPath,
      reason: `it is not JSON (${caughtValueText(error,)})`,
      cause: error,
    },);
  }
}

/**
 Says whether what a settings file parsed to is the object Pi reads.

 @param value - what the file parsed to

 @returns whether it is a JSON object, which is the only shape a settings file has

 @example
 ```ts
 const usable = isASettingsObject(parsed,);
 ```
 */
function isASettingsObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  if ((typeof value) !== 'object') {
    return false;
  }
  if (value === null) {
    return false;
  }
  return !Array.isArray(value,);
}

/**
 Reads the settings file, or answers an empty object when there is none.

 @param settingsPath - the file to read

 @returns the parsed settings, which holds whatever the file held

 @throws SettingsFileUnreadableError when the file is there and cannot be read or parsed, which is not the same as absent

 @example
 ```ts
 const settings = await readSettingsOf({ settingsPath, },);
 ```
 */
export async function readSettingsOf({ settingsPath, }: { readonly settingsPath: string; },): Promise<Readonly<Record<string, unknown>>> {
  /**
   What the file holds, and whether it is there.
   */
  const held = await settingsTextOf({ settingsPath, },);
  if (!held.found) {
    return {};
  }
  return settingsObjectOf({
    text: held.text,
    settingsPath,
  },);
}

/**
 Writes the settings file through a temporary file and a rename, so a Pi starting while this runs reads one whole file.

 @param settingsPath - the file to write

 @param settings - what to write

 @throws when the file cannot be written or renamed into place, after the temporary file is removed again

 @example
 ```ts
 await writeSettingsOf({ settingsPath, settings, },);
 ```
 */
export async function writeSettingsOf({
  settingsPath,
  settings,
}: {
  readonly settingsPath: string;
  readonly settings: Readonly<Record<string, unknown>>;
},): Promise<void> {
  /**
   The folder the settings file lives in, which may not exist yet.
   */
  const folder = dirname(settingsPath,);
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The file this write is built in, named so a reader of the folder knows what it is.
   */
  const temporary = join(
    folder,
    TEMPORARY_FILE_NAME,
  );
  await writeFile(
    temporary,
    `${JSON.stringify(
      settings,
      null,
      INDENT,
    )}\n`,
    { encoding: 'utf8', },
  );
  try {
    await rename(
      temporary,
      settingsPath,
    );
  }
  catch (error) {
    // The settings file is never left half-written, and the file this write was built in is not left behind either.
    await unlink(temporary,);
    throw error;
  }
}

//endregion Where the settings are

//region The extension list

/**
 The extension list a settings file holds, which is empty when it names none.

 @param settings - what the file held

 @returns the entries, keeping only the ones that are text

 @example
 ```ts
 const listed = extensionsIn({ settings: { extensions: ['/repo/package/pi-plugin/refresh-before-load'] }, },);
 ```
 */
export function extensionsIn({ settings, }: { readonly settings: Readonly<Record<string, unknown>>; },): readonly string[] {
  /**
   What the settings file holds under `extensions`, which is not a list in every file.
   */
  const listed = settings.extensions;
  if (!Array.isArray(listed,)) {
    return [];
  }
  return listed.filter(function isText(entry,) {
    return (typeof entry) === 'string';
  },);
}

/**
 A path written so two spellings of one folder compare equal.

 @param path - the path as the settings or the caller spell it

 @returns the absolute path with no trailing separator

 @example
 ```ts
 const same = comparablePathOf({ path: '/repo/package/pi-plugin/refresh-before-load/', },);
 ```
 */
export function comparablePathOf({ path, }: { readonly path: string; },): string {
  /**
   The path resolved, which drops a trailing separator and every `.` and `..` step.
   */
  const resolved = resolve(path,);
  return resolved.length > 0 ? resolved : THE_ROOT;
}

/**
 The position of a path in an extension list.

 @param extensions - the extension list

 @param path - the folder this plugin sits in

 @returns the position of the first entry naming that folder, counting from zero, or {@link NOT_IN_THE_LIST} when it is nowhere

 @example
 ```ts
 const position = positionOf({ extensions: listed, path: '/repo/package/pi-plugin/refresh-before-load', },);
 ```
 */
export function positionOf({
  extensions,
  path,
}: {
  readonly extensions: readonly string[];
  readonly path: string;
},): number {
  /**
   The folder as both the list and the caller spell it.
   */
  const wanted = comparablePathOf({ path, },);
  return extensions.findIndex(function isTheWantedFolder(entry,) {
    return comparablePathOf({ path: entry, },) === wanted;
  },);
}

/**
 Says whether a path is the first extension the settings name.

 @param extensions - the extension list

 @param path - the folder this plugin sits in

 @returns whether the first entry is that folder

 @example
 ```ts
 const first = isTheFirstExtension({ extensions: listed, path: '/repo/package/pi-plugin/refresh-before-load', },);
 ```
 */
export function isTheFirstExtension({
  extensions,
  path,
}: {
  readonly extensions: readonly string[];
  readonly path: string;
},): boolean {
  return positionOf({
    extensions,
    path,
  },) === FIRST_POSITION;
}

/**
 The extension list with a path taken out.

 @param extensions - the extension list as it stands

 @param path - the folder this plugin sits in

 @returns the list without that folder

 @example
 ```ts
 const listed = withoutTheExtension({ extensions: named, path: '/repo/package/pi-plugin/refresh-before-load', },);
 ```
 */
export function withoutTheExtension({
  extensions,
  path,
}: {
  readonly extensions: readonly string[];
  readonly path: string;
},): readonly string[] {
  /**
   The folder as both the list and the caller spell it.
   */
  const unwanted = comparablePathOf({ path, },);
  return extensions.filter(function isAnotherFolder(entry,) {
    return comparablePathOf({ path: entry, },) !== unwanted;
  },);
}

/**
 The extension list with a path first and named once.

 Any earlier occurrence is dropped, so a path listed last and then made first is not loaded twice.

 @param extensions - the extension list as it stands

 @param path - the folder this plugin sits in

 @returns the list with that folder first

 @example
 ```ts
 const listed = withTheExtensionFirst({ extensions: [], path: '/repo/package/pi-plugin/refresh-before-load', },);
 ```
 */
export function withTheExtensionFirst({
  extensions,
  path,
}: {
  readonly extensions: readonly string[];
  readonly path: string;
},): readonly string[] {
  return [
    path,
    ...withoutTheExtension({
      extensions,
      path,
    },),
  ];
}

//endregion The extension list
