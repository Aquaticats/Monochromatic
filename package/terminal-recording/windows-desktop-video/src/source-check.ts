/**
 Checking a scenario's sentences against the source folder that prints them,
 without a guest.
 */

import type {
  Dirent,
} from 'node:fs';
import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  extname,
  isAbsolute,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';
import {
  pathToFileURL,
} from 'node:url';

import {
  WindowsDesktopVideoError,
} from './errors.ts';
import type {
  Scenario,
} from './scenario.ts';
import {
  isRecord,
  validateScenario,
} from './scenario-validation.ts';

/**
 Suffix a scenario file carries and a video path is derived from.
 */
export const SCENARIO_SUFFIX = '.scenario.ts';

/**
 Suffix of the video file a scenario drives.
 */
export const VIDEO_SUFFIX = '.mp4';

/**
 Folder names left out of source checks because they hold tests or build output.
 */
const SKIPPED_FOLDERS: ReadonlySet<string> = new Set([
  '.git',
  '__fixtures__',
  '__tests__',
  'coverage',
  'dist',
  'fixtures',
  'node_modules',
  'target',
  'test',
  'tests',
]);

/**
 Checked outcome for one scenario.
 */
export type SentenceCheck =
  | {
    readonly kind: 'match';
    readonly videoPath: string;
  }
    | {
      readonly kind: 'outdated';
      readonly videoPath: string;
      readonly missing: readonly string[];
    };

/**
 Whether a file name names test code rather than the tool's source.

 @param name - file name without folders

 @returns whether the file is a test file


 @example
 ```ts
 isTestFileName('demo.test.ts');
 ```
  */
export function isTestFileName(name: string,): boolean {
  /**
   Lower-case file name so test markers match either case.
   */
  const folded = name.toLowerCase();
  return folded.includes('.test.',)
    || folded.includes('.spec.',)
    || folded.includes('_test.',)
    || folded.includes('_tests.',)
    || folded.startsWith('test_',);
}

/**
 Reads one directory, reporting a failure with the folder name.

 @param folder - directory to read

 @returns directory entries

 @throws WindowsDesktopVideoError when the folder cannot be read
 */
async function readDirectory(folder: string,): Promise<Dirent[]> {
  try {
    return await readdir(
      folder,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    throw new WindowsDesktopVideoError({
      cause: error,
      detail: `cannot read source folder ${folder}: ${String(error,)}`,
    },);
  }
}

/**
 Collects the source text of every non-test file under one folder.

 @param folder - absolute source folder

 @returns concatenated source text of eligible files

 @throws WindowsDesktopVideoError when the folder cannot be read


 @example
 ```ts
 await sourceTextOfFolder('package/demo/cli/src');
 ```
  */
export async function sourceTextOfFolder(folder: string,): Promise<string> {
  /**
   Source pieces collected from eligible files.
   */
  const pieces: string[] = [];
  /**
   Pending directories to walk.
   */
  const stack: string[] = [folder,];
  while (stack.length > 0) {
    /**
     Directory being walked now.
     */
    const current = stack.pop();
    if (current === undefined)
      continue;
    /**
     Entries in the current directory.
     */
    // oxlint-disable-next-line no-await-in-loop -- directories are walked one at a time.
    const entries = await readDirectory(current,);
    for (const entry of entries) {
      /**
       Full path of one directory entry.
       */
      const path = join(
        current,
        entry.name,
      );
      if (entry.isDirectory()) {
        if (!SKIPPED_FOLDERS.has(entry.name,))
          stack.push(path,);
        continue;
      }
      if ((!entry.isFile()) || isTestFileName(entry.name,))
        continue;
      /**
       Bytes of one candidate source file.
       */
      // oxlint-disable-next-line no-await-in-loop -- files are read one at a time.
      const bytes = await readFile(path,);
      if (bytes.includes(0,))
        continue;
      pieces.push(
        bytes.toString('utf8',),
        '\n',
      );
    }
  }
  return pieces.join('',);
}

/**
 Resolves a scenario's source folder against the repository root, or takes an
 absolute folder as given.

 @param repositoryRoot - absolute repository root

 @param sourceFolder - folder text from the scenario

 @returns absolute source folder

 @throws WindowsDesktopVideoError when a relative folder leaves the repository


 @example
 ```ts
 resolveSourceFolder({ repositoryRoot, sourceFolder: 'package/demo/cli' });
 ```
  */
export function resolveSourceFolder({
  repositoryRoot,
  sourceFolder,
}: {
  readonly repositoryRoot: string;
  readonly sourceFolder: string;
},): string {
  if (isAbsolute(sourceFolder,))
    return sourceFolder;
  /**
   Absolute folder resolved from the repository root.
   */
  const resolved = resolve(
    repositoryRoot,
    sourceFolder,
  );
  /**
   Path of the resolved folder relative to the repository root.
   */
  const rel = relative(
    repositoryRoot,
    resolved,
  );
  if ((rel === '..') || rel.startsWith(`..${sep}`,))
    throw new WindowsDesktopVideoError({
      detail: `sourceFolder "${sourceFolder}" leaves the repository root`,
    },);
  return resolved;
}

/**
 The committed video path for one scenario path.

 @param scenarioPath - `.scenario.ts` path, relative or absolute

 @returns the same path with `.mp4` in place of `.scenario.ts`

 @throws WindowsDesktopVideoError when the path does not end in `.scenario.ts`


 @example
 ```ts
 videoPathOfScenario('demo.scenario.ts');
 ```
  */
export function videoPathOfScenario(scenarioPath: string,): string {
  if (!scenarioPath.endsWith(SCENARIO_SUFFIX,)) {
    throw new WindowsDesktopVideoError({
      detail: `scenario path ${scenarioPath} does not end in ${SCENARIO_SUFFIX}`,
    },);
  }
  return `${scenarioPath.slice(
    0,
    -SCENARIO_SUFFIX.length,
  )}${VIDEO_SUFFIX}`;
}

/**
 Checks one loaded scenario's sentences against its source folder.

 @param repositoryRoot - absolute repository root for relative source folders

 @param scenario - checked scenario

 @param scenarioPath - path printed beside the result

 @returns match, or outdated with the missing sentences


 @example
 ```ts
 await checkScenarioSentences({ repositoryRoot, scenario });
 ```
  */
export async function checkScenarioSentences({
  repositoryRoot,
  scenario,
  scenarioPath,
}: {
  readonly repositoryRoot: string;
  readonly scenario: Scenario;
  readonly scenarioPath: string;
},): Promise<SentenceCheck> {
  /**
   Video path printed with the result.
   */
  const videoPath = videoPathOfScenario(scenarioPath,);
  /**
   Absolute source folder holding the tool's source.
   */
  const folder = resolveSourceFolder({
    repositoryRoot,
    sourceFolder: scenario.sourceFolder,
  },);
  /**
   Concatenated non-test source text.
   */
  const text = await sourceTextOfFolder(folder,);
  /**
   Sentences that no source file holds.
   */
  const missing = scenario.sentences
    .filter(function absent(sentence,): boolean {
      return !text.includes(sentence,);
    },);
  if (missing.length === 0)
    return {
      kind: 'match',
      videoPath,
    };
  return {
    kind: 'outdated',
    videoPath,
    missing,
  };
}

/**
 Formats one sentence check line for terminal output.

 @param check - checked outcome

 @returns `match: <path>` or `outdated: <path> (missing: ...)`

 @example
 ```ts
 describeSentenceCheck({ kind: 'match', videoPath: 'a.mp4' }); // 'match: a.mp4'
 ```
 */
export function describeSentenceCheck(check: SentenceCheck,): string {
  if (check.kind === 'match')
    return `match: ${check.videoPath}`;
  /**
   Missing sentences quoted for one line.
   */
  const missing = check.missing
    .map(function quoted(sentence,): string {
      return JSON.stringify(sentence,);
    },)
    .join(', ',);
  return `outdated: ${check.videoPath} (missing: ${missing})`;
}

/**
 Imports one scenario module and wraps a load failure.

 @param url - file URL of the scenario module

 @returns loaded module namespace

 @throws WindowsDesktopVideoError when the module cannot be imported
 */
async function importScenarioModule(url: URL,): Promise<unknown> {
  try {
    return await import(url.href,);
  }
  catch (error) {
    throw new WindowsDesktopVideoError({
      cause: error,
      detail: `cannot load scenario ${url.pathname}: ${String(error,)}`,
    },);
  }
}

/**
 Loads and validates a scenario file's default export.

 @param scenarioPath - absolute scenario file path

 @returns checked scenario

 @throws WindowsDesktopVideoError when the module cannot be loaded or its default export is invalid


 @example
 ```ts
 await loadScenarioFile('demo.scenario.ts');
 ```
  */
export async function loadScenarioFile(scenarioPath: string,): Promise<Scenario> {
  /**
   File URL Node imports the scenario through.
   */
  const url = pathToFileURL(resolve(scenarioPath,),);
  /**
   Loaded module namespace.
   */
  const loaded = await importScenarioModule(url,);
  if ((!isRecord(loaded,)) || (!('default' in loaded))) {
    throw new WindowsDesktopVideoError({
      detail: `scenario ${scenarioPath} has no default export`,
    },);
  }
  return validateScenario(loaded.default,);
}

/**
 Whether an error names a missing directory entry.

 @param error - caught error value

 @returns whether the error code is ENOENT
 */
function isMissingEntry(error: unknown,): boolean {
  return ((typeof error) === 'object') && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Finds every committed scenario under a repository's package folders.

 @param repositoryRoot - absolute repository root

 @returns repository-relative scenario paths in sorted order


 @example
 ```ts
 await discoverScenarioPaths(repositoryRoot);
 ```
  */
export async function discoverScenarioPaths(repositoryRoot: string,): Promise<readonly string[]> {
  /**
   Scenario paths found across packages.
   */
  const found: string[] = [];
  /**
   Repository package folder.
   */
  const packageFolder = join(
    repositoryRoot,
    'package',
  );
  /**
   Category folder names under package.
   */
  const categories = (await readDirectory(packageFolder,)).map(function name(entry,) {
    return entry.name;
  },)
    .toSorted();
  for (const category of categories) {
    if (category.startsWith('.',))
      continue;
    /**
     Path of one package category folder.
     */
    const categoryPath = join(
      packageFolder,
      category,
    );
    /**
     Metadata of the category folder.
     */
    // oxlint-disable-next-line no-await-in-loop -- category folders are checked one at a time.
    const info = await stat(categoryPath,);
    if (!info.isDirectory())
      continue;
    /**
     Package folder names in this category.
     */
    // oxlint-disable-next-line no-await-in-loop -- category folders are read one at a time.
    const packages = (await readdir(categoryPath,)).toSorted();
    for (const packageName of packages) {
      /**
       README video scenario folder of one package.
       */
      const readmeFolder = join(
        categoryPath,
        packageName,
        'asset',
        'readme',
        'videos',
      );
      /**
       File names in one package README folder.
       */
      let names: string[] = [];
      try {
        // oxlint-disable-next-line no-await-in-loop -- package README folders are listed one at a time.
        names = await readdir(readmeFolder,);
      }
      catch (error) {
        if (isMissingEntry(error,))
          continue;
        throw error;
      }
      for (const name of names) {
        if (name.endsWith(SCENARIO_SUFFIX,)) {
          found.push(`package/${category}/${packageName}/asset/readme/videos/${name}`,);
        }
      }
    }
  }
  return found;
}

/**
 Directory a scenario file sits in, used to resolve its pushed files.

 @param scenarioPath - scenario file path

 @returns absolute folder of the scenario


 @example
 ```ts
 scenarioFolderOf('demo.scenario.ts');
 ```
  */
export function scenarioFolderOf(scenarioPath: string,): string {
  return dirname(resolve(scenarioPath,),);
}

/**
 Base name of a file without its extension, for derived outputs.

 @param path - file path

 @returns basename without the last extension


 @example
 ```ts
 stemOf('demo.scenario.ts');
 ```
  */
export function stemOf(path: string,): string {
  /**
   Base name including extension.
   */
  const name = basename(path,);
  /**
   Last extension of the base name.
   */
  const extension = extname(name,);
  return extension.length === 0 ? name : name.slice(
    0,
    -extension.length,
  );
}
