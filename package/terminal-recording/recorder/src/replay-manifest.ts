/**
 Reading a package's committed recordings manifest.

 Every package that holds a README recording scenario declares how its command
 is built and named in `asset/readme/recordings.json`, so the replay check
 needs no list of packages.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isSafeCommandName,
} from './environment-arguments.ts';
import {
  RecordingsManifestError,
} from './errors.ts';
import {
  normalizedHomeFilePath,
  UNSAFE_PATH,
} from './relative-file-path.ts';
import {
  isUnknownRecord,
} from './unknown-record.ts';

/**
 File name of a package's recordings manifest inside `asset/readme/`.
 */
export const README_RECORDINGS_MANIFEST_FILE = 'recordings.json';

/**
 One command that builds a package's recorded program from current source.
 */
export type ReplayBuildStep = {
  readonly program: string;
  readonly arguments: readonly string[];
};

/**
 A package's declaration of how its recorded command is built and named.
 */
export type ReplayManifest = {
  readonly command: string;
  readonly aliases?: readonly string[];
  readonly entry: string;
  readonly build: readonly ReplayBuildStep[];
  readonly installInHome?: boolean;
  readonly packageFiles?: readonly string[];
};

/**
 Path of a package's recordings manifest.

 @param packageDirectory - package folder holding `asset/readme/`

 @returns `<packageDirectory>/asset/readme/recordings.json`

 @example
 ```ts
 const path = replayManifestPath('package/demo/cli');
 ```
 */
export function replayManifestPath(packageDirectory: string,): string {
  return join(
    packageDirectory,
    'asset',
    'readme',
    README_RECORDINGS_MANIFEST_FILE,
  );
}

/**
 Reads one build step from a parsed manifest.

 @param value - raw step value

 @param where - manifest location named in an error

 @returns validated build step

 @throws RecordingsManifestError when a field has the wrong type or is empty
 */
function buildStepOf({
  value,
  where,
}: {
  readonly value: unknown;
  readonly where: string;
},): ReplayBuildStep {
  if (!isUnknownRecord(value,)) {
    throw new RecordingsManifestError(
      `${where} must be an object with "program" and "arguments"`,
    );
  }
  /**
   Raw program name from the manifest.
   */
  const { program, } = value;
  if (((typeof program) !== 'string')
    || (program.length === 0)
    || program.includes('\0',))
    throw new RecordingsManifestError(
      `${where}: "program" must be a non-empty program name`,
    );
  /**
   Raw arguments from the manifest.
   */
  const { arguments: rawArguments, } = value;
  if (!Array.isArray(rawArguments,)) {
    throw new RecordingsManifestError(
      `${where}: "arguments" must be an array of strings`,
    );
  }
  /**
   Checked argument strings in declared order.
   */
  const argumentsList: string[] = [];
  for (const argument of rawArguments) {
    if ((typeof argument) !== 'string') {
      throw new RecordingsManifestError(
        `${where}: "arguments" must hold strings only`,
      );
    }
    argumentsList.push(argument,);
  }
  return {
    program,
    arguments: argumentsList,
  };
}

/**
 Validates a parsed recordings manifest.

 @param value - parsed JSON value of `recordings.json`

 @param sourceName - file path named in an error

 @returns checked manifest

 @throws RecordingsManifestError when a required field is missing or invalid

 @example
 ```ts
 const manifest = parseReplayManifest({
   value: { command: 'demo', entry: 'dist/cli.mjs', build: [] },
   sourceName: 'recordings.json',
 });
 ```
 */
export function parseReplayManifest({
  value,
  sourceName,
}: {
  readonly value: unknown;
  readonly sourceName: string;
},): ReplayManifest {
  if (!isUnknownRecord(value,)) {
    throw new RecordingsManifestError(
      `${sourceName} must hold a JSON object`,
    );
  }
  /**
   Raw recorded command name from the manifest.
   */
  const { command, } = value;
  if (((typeof command) !== 'string') || (!isSafeCommandName(command,))) {
    throw new RecordingsManifestError(
      `${sourceName}: "command" must be one plain command name without path separators`,
    );
  }
  /**
   Raw recorded entry path from the manifest.
   */
  const { entry, } = value;
  if ((typeof entry) !== 'string') {
    throw new RecordingsManifestError(
      `${sourceName}: "entry" must be a relative file path`,
    );
  }
  /**
   Normalized entry path relative to the package folder.
   */
  const normalizedEntry = normalizedHomeFilePath(entry,);
  if (normalizedEntry === UNSAFE_PATH) {
    throw new RecordingsManifestError(
      `${sourceName}: "entry" must stay inside the package folder without ".."`,
    );
  }
  /**
   Raw install-in-home flag from the manifest.
   */
  const { installInHome, } = value;
  if ((installInHome !== undefined) && ((typeof installInHome) !== 'boolean')) {
    throw new RecordingsManifestError(
      `${sourceName}: "installInHome" must be a boolean`,
    );
  }
  /**
   Raw alias command names from the manifest.
   */
  const { aliases: rawAliases, } = value;
  /**
   Checked alias names in declaration order.
   */
  const aliases: string[] = [];
  if (rawAliases !== undefined) {
    if (!Array.isArray(rawAliases,))
      throw new RecordingsManifestError(
        `${sourceName}: "aliases" must be an array of command names`,
      );
    for (const alias of rawAliases) {
      if (((typeof alias) !== 'string') || (!isSafeCommandName(alias,)))
        throw new RecordingsManifestError(
          `${sourceName}: "aliases" entries must be plain command names without path separators`,
        );
      if (alias === command)
        throw new RecordingsManifestError(
          `${sourceName}: "aliases" repeats the command name "${command}"`,
        );
      if (aliases.includes(alias,))
        throw new RecordingsManifestError(
          `${sourceName}: "aliases" repeats "${alias}"`,
        );
      aliases.push(alias,);
    }
  }
  if ((installInHome === true) && (aliases.length > 0))
    throw new RecordingsManifestError(
      `${sourceName}: "aliases" cannot be combined with "installInHome"`,
    );
  /**
   Raw package manifest file paths shipped beside the installed entry.
   */
  const { packageFiles: rawPackageFiles, } = value;
  /**
   Whether the manifest declares any package files, even an empty list.
   */
  const declaresPackageFiles = rawPackageFiles !== undefined;
  /**
   Checked package file paths in declaration order.
   */
  const packageFiles: string[] = [];
  if (rawPackageFiles !== undefined) {
    if (!Array.isArray(rawPackageFiles,))
      throw new RecordingsManifestError(
        `${sourceName}: "packageFiles" must be an array of package file paths`,
      );
    if (installInHome !== true)
      throw new RecordingsManifestError(
        `${sourceName}: "packageFiles" requires "installInHome": true`,
      );
    for (const packageFile of rawPackageFiles) {
      if ((typeof packageFile) !== 'string')
        throw new RecordingsManifestError(
          `${sourceName}: "packageFiles" entries must be strings`,
        );
      /**
       Normalized package file path relative to the package folder.
       */
      const normalizedPackageFile = normalizedHomeFilePath(packageFile,);
      if (normalizedPackageFile === UNSAFE_PATH)
        throw new RecordingsManifestError(
          `${sourceName}: "packageFiles" entries must stay inside the package folder without ".."`,
        );
      if (packageFiles.includes(normalizedPackageFile,))
        throw new RecordingsManifestError(
          `${sourceName}: "packageFiles" repeats "${normalizedPackageFile}"`,
        );
      packageFiles.push(normalizedPackageFile,);
    }
  }
  /**
   Raw build steps from the manifest.
   */
  const { build, } = value;
  if (!Array.isArray(build,)) {
    throw new RecordingsManifestError(
      `${sourceName}: "build" must be an array of build steps`,
    );
  }
  if (build.length === 0) {
    throw new RecordingsManifestError(
      `${sourceName}: "build" must declare at least one build step`,
    );
  }
  /**
   Checked build steps in declared order.
   */
  const steps: ReplayBuildStep[] = [];
  for (const [index, step,] of build.entries()) {
    steps.push(buildStepOf({
      value: step,
      where: `${sourceName}: build step ${String(index + 1,)}`,
    },),);
  }
  return {
    command,
    ...rawAliases === undefined ? {} : { aliases, },
    entry: normalizedEntry,
    build: steps,
    ...installInHome === undefined ? {} : { installInHome, },
    ...declaresPackageFiles ? { packageFiles, } : {},
  };
}

/**
 Reads a manifest file and reports a readable failure.

 @param manifestPath - path of the manifest file

 @returns manifest file text

 @throws RecordingsManifestError when the file cannot be read
 */
async function readManifestText(manifestPath: string,): Promise<string> {
  try {
    return await readFile(
      manifestPath,
      'utf8',
    );
  }
  catch (error) {
    throw new RecordingsManifestError(
      `cannot read recordings manifest ${manifestPath}: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Parses manifest JSON text and reports a readable failure.

 @param manifestPath - path of the manifest file
 
 @param text - manifest file text

 @returns parsed JSON value

 @throws RecordingsManifestError when the text is not JSON
 */
function parseManifestJson({
  manifestPath,
  text,
}: {
  readonly manifestPath: string;
  readonly text: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new RecordingsManifestError(
      `recordings manifest ${manifestPath} is not JSON: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Loads and validates a package's committed recordings manifest.

 @param packageDirectory - package folder holding `asset/readme/recordings.json`

 @returns validated manifest

 @throws RecordingsManifestError when the file is absent, not JSON or malformed

 @example
 ```ts
 const manifest = await loadReplayManifest('package/demo/cli');
 ```
 */
export async function loadReplayManifest(
  packageDirectory: string,
): Promise<ReplayManifest> {
  /**
   Path of the manifest file.
   */
  const manifestPath = replayManifestPath(packageDirectory,);
  /**
   Manifest file text.
   */
  const text = await readManifestText(manifestPath,);
  return parseReplayManifest({
    value: parseManifestJson({
      manifestPath,
      text,
    },),
    sourceName: manifestPath,
  },);
}
