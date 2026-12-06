/**
 Which plugin verifications still fake Pi's extension interface by hand.

 The owner decided on 2026-12-01 that every plugin's verification becomes a call
 to this package, and the twelve verifications that moved after the first two now
 do. Nothing held that state: a plugin arriving with a hand-written fake compiles,
 because twenty-two of the fakes counted on 2026-12-01 cast a partial object with
 `as unknown as ExtensionAPI`, and a cast partial object reports no member Pi adds
 or removes. That class of drift reached the repository twice, on
 `registerEntryRenderer` and on `appendUsage`
 (`doc/troubleshooting/pi-0-87-extension-api-breakage.md`).

 So this file walks the two folders that hold Pi plugins and refuses any
 `verify:extension` file that holds one of the two fake signs or imports nothing
 from this package. One verification fakes nothing at all and is named below.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

//region The folders and the file this check walks

/**
 Folders whose subfolders are Pi plugins.

 `package/search-fetch` holds its plugin directly, `package/pi-plugin` holds one
 folder per plugin, so a plugin sits at the same depth under either.
 */
const FOLDERS_THAT_HOLD_PI_PLUGINS = [
  'package/pi-plugin',
  'package/search-fetch',
] as const;

/**
 Name of the file a plugin's `verify:extension` task runs.
 */
const VERIFICATION_FILE_NAME = 'mise.verify-extension.ts';

/**
 The package every plugin's verification calls.
 */
export const PACKAGE_EVERY_VERIFICATION_CALLS
  = '@monochromatic-dev/pi-shared-extension-verification';

/**
 Verifications that fake nothing, and so import this package nowhere.

 `rate-limit-fallback`'s verification starts two real `pi` processes in a
 disposable `HOME` and reads what they printed, so it has no interface to fake
 and nothing to call here. It is walked with every other file all the same, and
 must hold neither fake sign.
 */
export const VERIFICATIONS_THAT_FAKE_NOTHING: readonly string[] = [
  'package/pi-plugin/rate-limit-fallback/src/mise.verify-extension.ts',
];

//endregion The folders and the file this check walks

//region The two signs of a hand-written fake

/**
 The two ways the fakes counted on 2026-12-01 declared themselves.

 Twenty-two cast a partial object with the first and six restated the whole
 interface with the second. A cast partial object answers no member Pi adds, and
 a typed object answers one Pi adds only until the interface changes again; both
 are refusals here, because the point is that the verification calls this package
 for the interface rather than writing one.
 */
const FAKE_SIGNS = [
  'as unknown as ExtensionAPI',
  ': ExtensionAPI = {',
] as const;

/**
 Names the signs of a hand-written fake a verification file's text holds.

 The text is read, not compiled: a file that mentions a sign anywhere has it
 reported, because the moved files hold neither and a mention is the copy that
 comes back.

 @param source - whole text of one `mise.verify-extension.ts`

 @returns the signs the text holds, in the order above, or none

 @example
 ```ts
 fakingSignsInVerificationSource({ source: 'const api = {} as unknown as ExtensionAPI;' });
 ```
 */
export function fakingSignsInVerificationSource(
  {
    source,
  }: {
    readonly source: string;
  },
): readonly string[] {
  return FAKE_SIGNS.filter(function holds(sign,) {
    return source.includes(sign,);
  },);
}

/**
 Whether a verification file's text imports this package.

 The specifier is looked for with its quote, so a doc comment that names the
 package in backticks is not an import, and the `/ts` subpath counts, which is the
 form every moved file uses.

 @param source - whole text of one `mise.verify-extension.ts`

 @returns whether it imports this package

 @example
 ```ts
 callsThisPackage("import { verifyBuiltExtension } from '@monochromatic-dev/pi-shared-extension-verification/ts';");
 ```
 */
function callsThisPackage(source: string,): boolean {
  return source.includes(`'${PACKAGE_EVERY_VERIFICATION_CALLS}`,)
    || source.includes(`"${PACKAGE_EVERY_VERIFICATION_CALLS}`,);
}

//endregion The two signs of a hand-written fake

//region Walking the plugin folders

/**
 One verification file the walk found.

 @example
 ```ts
 const file: PluginVerificationFile = { path: 'package/pi-plugin/goal/src/mise.verify-extension.ts', source };
 ```
 */
type PluginVerificationFile = {
  /**
   Path from the repository root, with `/` as the separator.
   */
  readonly path: string;
  /**
   Whole text the file holds.
   */
  readonly source: string;
};

/**
 Reads the text of every verification file under the two plugin folders.

 A subfolder of a plugin folder that holds no verification is not a plugin with
 a `verify:extension` task and is passed over; a plugin folder that is not there
 fails the walk with the path it looked in.

 @param root - folder the paths are relative to

 @returns each verification file's path and text

 @example
 ```ts
 const files = await readingPluginVerificationFiles({ root: '/home/user/Monochromatic' });
 ```
 */
async function readingPluginVerificationFiles(
  {
    root,
  }: {
    readonly root: string;
  },
): Promise<readonly PluginVerificationFile[]> {
  /**
   Every path the two folders could hold a verification at.
   */
  const candidates = await Promise.all(FOLDERS_THAT_HOLD_PI_PLUGINS.map(async function pathsIn(folder,) {
    /**
     Entries of one folder, each a plugin folder or a file beside the plugins.
     */
    const entries = await readdir(
      join(
        root,
        folder,
      ),
      { withFileTypes: true, },
    );
    return entries
      .filter(function isAFolder(entry,) {
        return entry.isDirectory();
      },)
      .map(function pathOf(entry,) {
        return posix.join(
          folder,
          entry.name,
          'src',
          VERIFICATION_FILE_NAME,
        );
      },);
  },));

  /**
   Every path a verification could sit at, in the order the folders were walked.
   */
  const everyCandidate = candidates.flat();
  /**
   Each candidate's text, in a list of one, or in no list when the file is not
   there: absence is an empty answer here, never a missing value.
   */
  const readings = await Promise.all(everyCandidate.map(
    async function readsOne(path,): Promise<readonly PluginVerificationFile[]> {
      try {
        return [{
          path,
          source: await readFile(
            join(
              root,
              path,
            ),
            'utf8',
          ),
        },];
      }
      catch (error) {
        if (!isMissingPath(error,))
          throw error;
        return [];
      }
    },
  ),);

  return readings.flat();
}

/**
 Whether a failed read failed because the file is not there.

 @param error - value a rejected file read threw

 @returns whether it carries the operating system's missing-path code

 @example
 ```ts
 isMissingPath(Object.assign(new Error('gone'), { code: 'ENOENT' }));
 ```
 */
function isMissingPath(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ((Reflect.get(
      error,
      'code',
    )) === 'ENOENT');
}

/**
 Names every `verify:extension` file the two plugin folders hold.

 @param root - folder the paths are relative to, which is the checkout and never
   the working folder

 @returns each verification file's path from the root, sorted

 @example
 ```ts
 const paths = await pluginVerificationFiles({ root: '/home/user/Monochromatic' });
 ```
 */
export async function pluginVerificationFiles(
  {
    root,
  }: {
    readonly root: string;
  },
): Promise<readonly string[]> {
  /**
   Every verification file the walk found.
   */
  const files = await readingPluginVerificationFiles({ root, },);
  return files
    .map(function pathOf(file,) {
      return file.path;
    },)
    .toSorted();
}

/**
 One verification file this check refuses, and why.

 @example
 ```ts
 const refused: RefusedVerificationFile = {
   path: 'package/pi-plugin/advisor/src/mise.verify-extension.ts',
   reasons: ['holds a hand-written fake (`as unknown as ExtensionAPI`)'],
 };
 ```
 */
export type RefusedVerificationFile = {
  /**
   Path of the file from the repository root.
   */
  readonly path: string;
  /**
   What is wrong with it, one sentence per finding.
   */
  readonly reasons: readonly string[];
};

/**
 Names every verification file that still fakes Pi by hand or calls nothing here.

 @param root - folder the paths are relative to, which is the checkout and never
   the working folder

 @returns one entry per refused file, in the walk's order, each naming the file
   and what is wrong with it; empty when every plugin's verification calls this
   package

 @example
 ```ts
 const refused = await pluginVerificationsThatFakePiByHand({ root: '/home/user/Monochromatic' });
 ```
 */
export async function pluginVerificationsThatFakePiByHand(
  {
    root,
  }: {
    readonly root: string;
  },
): Promise<readonly RefusedVerificationFile[]> {
  /**
   Every verification file the walk found.
   */
  const files = await readingPluginVerificationFiles({ root, },);
  /**
   Files that failed one of the two rules.
   */
  const refused: RefusedVerificationFile[] = [];
  for (const file of files) {
    /**
     What is wrong with this file.
     */
    const reasons: string[] = fakingSignsInVerificationSource({ source: file.source, },)
      .map(function namesTheSign(sign,) {
        return `holds a hand-written fake (\`${sign}\`)`;
      },);
    if ((!VERIFICATIONS_THAT_FAKE_NOTHING.includes(file.path,))
      && (!callsThisPackage(file.source,)))
      reasons.push(`imports nothing from ${PACKAGE_EVERY_VERIFICATION_CALLS}`,);
    if (reasons.length === 0)
      continue;
    refused.push({
      path: file.path,
      reasons,
    },);
  }
  return refused;
}

//endregion Walking the plugin folders
