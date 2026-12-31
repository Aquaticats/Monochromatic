/**
 Recording a scenario into a package's `asset/readme/` folder.

 The flow loads and validates the committed scenario, asks the recording
 environment for a cast in a staging folder, scans that cast for private data
 and only then writes the final `.cast` file. A finding leaves the destination
 untouched.
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rename,
  rm,
} from 'node:fs/promises';
import {
  homedir,
  hostname,
} from 'node:os';
import {
  basename,
  dirname,
  join,
  resolve,
  sep,
} from 'node:path';
import {
  pathToFileURL,
} from 'node:url';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ContainerLimits, } from '@monochromatic-dev/container-limit-core/ts';

import type { BashCommandPartsReader, } from './bash-command-coloring.ts';
import {
  createBashCommandPartsReader,
} from './bash-command-parts-program.ts';
import {
  RecordingPathError,
  ScenarioError,
} from './errors.ts';
import {
  createPodmanRecordingEnvironment,
  createStagingDirectory,
  INVENTED_IDENTITY,
  type RecordingEnvironment,
} from './environment.ts';
import { finishedCastText, } from './finished-cast-text.ts';
import {
  assertNoPrivateData,
  type PrivateDataScanOptions,
  writeScannedCast,
} from './private-data-scan.ts';
import type { RecordedShellName, } from './recorded-shell.ts';
import {
  validateScenario,
  type Scenario,
} from './scenario.ts';
import {
  scenarioInShell,
  shellsOfScenario,
} from './scenario-in-shell.ts';

/**
 Depth of path segments naming an `asset/readme/<name>.cast` file.
 */
const README_ASSET_DEPTH = 3;

/**
 Minimum length of a host identifier worth scanning for.
 */
const MINIMUM_HOST_VALUE_LENGTH = 4;

/**
 Result of one successful recording.
 */
export type RecordedCast = {
  readonly castPath: string;
  readonly imageReference: string;
};

/**
 Options for {@link recordScenarioToReadme}.
 */
export type RecordScenarioOptions = {
  readonly scenarioFilePath: string;
  readonly cliExecutablePath: string;
  readonly commandName: string;
  readonly commandAliases?: readonly string[];
  readonly outputPath: string;
  readonly recorderBundlePath: string;
  readonly image?: string;
  readonly limits?: ContainerLimits;
  readonly environment?: RecordingEnvironment;
  readonly scanOptions?: PrivateDataScanOptions;
  readonly stagingRoot?: string;
  readonly installInHome?: boolean;
  readonly stagePackageSource?: boolean;
  readonly readBashCommandParts?: BashCommandPartsReader;
  /**
   Shell to record in, needed when the scenario names none.
   */
  readonly shell?: RecordedShellName;
};

/**
 Whether a loaded module namespace has a default export field.

 @param value - loaded module

 @returns whether the value is an object carrying `default`
 */
function hasDefaultExport(value: unknown,): value is { readonly default: unknown } {
  return ((typeof value) === 'object') && (value !== null)
    && ('default' in value);
}

/**
 Imports a scenario module and reports a load failure as a scenario error.

 @param moduleUrl - file URL of the scenario module

 @returns the loaded module namespace

 @throws ScenarioError when the module cannot be imported
 */
async function importScenarioModule(moduleUrl: URL,): Promise<unknown> {
  try {
    return await import(moduleUrl.href,);
  }
  catch (error) {
    throw new ScenarioError(
      `cannot load scenario ${moduleUrl.pathname}: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Loads and validates one committed scenario module.

 Node strips the scenario's types when it imports the `.ts` file. The module's
 modification time is part of the URL so a rewritten fixture in one process is
 loaded fresh.

 @param scenarioFilePath - host path of the scenario `.ts` file

 @returns the validated scenario

 @throws ScenarioError when the module does not export a valid scenario

 @example
 ```ts
 const scenario = await loadScenarioFile('tests/fixtures/sample.scenario.ts');
 ```
 */
export async function loadScenarioFile(scenarioFilePath: string,): Promise<Scenario> {
  /**
   Absolute path of the scenario file.
   */
  const absolute = resolve(scenarioFilePath,);
  /**
   File URL used to import the scenario module.
   */
  const moduleUrl = pathToFileURL(absolute,);
  /**
   Loaded module namespace.
   */
  const loaded = await importScenarioModule(moduleUrl,);
  if (!hasDefaultExport(loaded,)) {
    throw new ScenarioError(
      `scenario ${absolute} must export a default scenario object`,
    );
  }
  return validateScenario(loaded.default,);
}

/**
 Checks that an output path names a package's `asset/readme/<name>.cast`.

 @param outputPath - path the caller asked to write

 @returns the absolute destination path

 @throws RecordingPathError when the path is not under an `asset/readme` folder
   or does not end in `.cast`

 @example
 ```ts
 const destination = validateReadmeCastPath('package/demo/asset/readme/demo.cast');
 ```
 */
export function validateReadmeCastPath(outputPath: string,): string {
  /**
   Absolute form of the requested output path.
   */
  const absolute = resolve(outputPath,);
  /**
   Path segments of the absolute output path.
   */
  const segments = absolute.split(sep,);
  /**
   Final file name segment.
   */
  const fileName = segments.at(-1,) ?? '';
  /**
   Folder immediately containing the cast file.
   */
  const parent = segments.at(-(README_ASSET_DEPTH - 1),);
  /**
   Folder two levels above the cast file.
   */
  const grandparent = segments.at(-README_ASSET_DEPTH,);
  if ((grandparent !== 'asset') || (parent !== 'readme')) {
    throw new RecordingPathError(
      `cast output must be written in a package's asset/readme/ folder, got ${outputPath}`,
    );
  }
  if ((!fileName.endsWith('.cast',)) || (fileName.length <= '.cast'.length)) {
    throw new RecordingPathError(
      `cast output must be a .cast file, got ${outputPath}`,
    );
  }
  return absolute;
}

/**
 Reads one host identifier file, returning an empty string when absent.

 @param path - file path such as `/etc/machine-id`

 @returns trimmed file contents, or an empty string when the file does not exist
 */
async function readHostIdentifier(path: string,): Promise<string> {
  try {
    return (await readFile(
      path,
      'utf8',
    )).trim();
  }
  catch (error) {
    /**
     Whether the identifier file simply does not exist.
     */
    const absent = ((typeof error) === 'object')
      && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT');
    if (absent)
      return '';
    throw error;
  }
}

/**
 Builds the forbidden host values the default scan refuses to find in a cast.

 @returns named host values (home folder, host name, machine id, boot id,
   working folder) for the scan

 @example
 ```ts
 const values = await defaultHostPrivateValues();
 ```
 */
export async function defaultHostPrivateValues(): Promise<
  readonly {
    readonly label: string;
    readonly value: string;
  }[]
  > {
  /**
   Machine id read from the host, when present.
   */
  const machineId = await readHostIdentifier('/etc/machine-id',);
  /**
   Boot id read from the host kernel, when present.
   */
  const bootId = await readHostIdentifier('/proc/sys/kernel/random/boot_id',);
  /**
   Boot id as hexadecimal without its hyphens, the form session metadata
   such as a terminal OSC 3008 sequence carries.
   */
  const bareBootId = bootId.replaceAll(
    '-',
    '',
  );
  /**
   Named host-private values to refuse in a cast.
   */
  const values: readonly {
    readonly label: string;
    readonly value: string;
  }[] = [
    {
      label: 'host home folder',
      value: homedir(),
    },
    {
      label: 'host name',
      value: hostname(),
    },
    {
      label: 'host machine id',
      value: machineId,
    },
    {
      label: 'host boot id',
      value: bootId,
    },
    ...bareBootId === bootId ? [] : [
      {
        label: 'host boot id without hyphens',
        value: bareBootId,
      },
    ],
    {
      label: 'host working folder',
      value: process.cwd(),
    },
  ];
  return values.filter(function nonEmpty(entry,): boolean {
    return entry.value
      .length
      >= MINIMUM_HOST_VALUE_LENGTH;
  },);
}

/**
 Builds the default scan options: host values forbidden, the invented home
 allowed.

 @returns scan options for a recording made by this repository

 @example
 ```ts
 const options = await defaultPrivateDataScanOptions();
 ```
 */
export async function defaultPrivateDataScanOptions(): Promise<PrivateDataScanOptions> {
  return {
    forbiddenValues: await defaultHostPrivateValues(),
    allowedHomePaths: [INVENTED_IDENTITY.home,],
  };
}

/**
 Creates a unique staging folder, optionally under a caller-chosen root.

 @param stagingRoot - parent folder, or absent for the default cache base

 @returns absolute path of the fresh staging folder

 @example
 ```ts
 const staging = await createRecordingStagingFolder();
 ```
 */
export async function createRecordingStagingFolder(stagingRoot?: string,): Promise<string> {
  if (stagingRoot === undefined)
    return createStagingDirectory();
  await mkdir(
    stagingRoot,
    { recursive: true, },
  );
  return mkdtemp(join(
    stagingRoot,
    'recording-',
  ),);
}

/**
 Records one committed scenario in a throwaway environment, scans the cast and
 writes it to the package's `asset/readme/` folder.

 @param options - recording request: scenario path, built CLI and command name,
   output path, recorder bundle, optional image, limits, environment, scan
   options and staging root

 @returns the final cast path and the image reference recorded in its header

 @throws RecordingPathError for an output path outside `asset/readme`
 
 @throws ScenarioError for an invalid scenario
 
 @throws PrivateDataError when the scan finds a forbidden value; the
   destination is not written
 
 @throws RecordingEnvironmentError when the environment fails

 @example
 ```ts
 const recorded = await recordScenarioToReadme({
   scenarioFilePath: 'tests/fixtures/sample.scenario.ts',
   cliExecutablePath: 'dist/final/node/cli.mjs',
   commandName: 'terminal-recorder',
   outputPath: 'package/demo/asset/readme/demo.cast',
   recorderBundlePath: 'dist/final/node/cli.mjs',
 });
 ```
 */
export async function recordScenarioToReadme(
  options: RecordScenarioOptions,
): Promise<RecordedCast> {
  /**
   Absolute destination path inside a package's `asset/readme/` folder.
   */
  const destinationPath = validateReadmeCastPath(options.outputPath,);
  /**
   Absolute path of the committed scenario file.
   */
  const scenarioAbsolutePath = resolve(options.scenarioFilePath,);
  /**
   Absolute path of the built CLI staged as the recorded command.
   */
  const cliExecutablePath = resolve(options.cliExecutablePath,);
  /**
   Absolute path of the built recorder bundle run in the container.
   */
  const recorderBundlePath = resolve(options.recorderBundlePath,);
  /**
   Validated scenario loaded from the committed module.
   */
  const loadedScenario = await loadScenarioFile(scenarioAbsolutePath,);
  /**
   Shell the caller or the scenario names.
   */
  const shell = options.shell ?? loadedScenario.shell;
  if ((shell === undefined) || (!shellsOfScenario(loadedScenario,)
    .includes(shell,))) {
    throw new ScenarioError(
      `scenario "${loadedScenario.name}" is recorded in ${shellsOfScenario(loadedScenario,)
        .join(', ',)}; name one of them with --shell`,
    );
  }
  /**
   Scenario with the commands of this shell.
   */
  const scenario = scenarioInShell({
    scenario: loadedScenario,
    shell,
  },);
  /**
   Temporary host folder holding staged inputs and the recorded cast.
   */
  const stagingDirectory = await createRecordingStagingFolder(options.stagingRoot,);
  /**
   Environment that records the scenario into the staging folder.
   */
  const environment = options.environment
    ?? createPodmanRecordingEnvironment({
      ...options.image === undefined ? {} : { image: options.image, },
      ...options.limits === undefined ? {} : { limits: options.limits, },
    },);
  try {
    /**
     Result returned by the recording environment.
     */
    const result = await environment.recordScenario({
      scenario,
      scenarioFilePath: scenarioAbsolutePath,
      cliExecutablePath,
      commandName: options.commandName,
      ...options.commandAliases === undefined ? {} : { commandAliases: options.commandAliases, },
      castFileName: basename(destinationPath,),
      stagingDirectory,
      recorderBundlePath,
      ...options.image === undefined ? {} : { image: options.image, },
      ...options.limits === undefined ? {} : { limits: options.limits, },
      ...options.installInHome === undefined ? {} : { installInHome: options.installInHome, },
      ...options.stagePackageSource === undefined ? {} : { stagePackageSource: options.stagePackageSource, },
    },);
    /**
     Cast text written by asciinema in the staging folder, then finished.
     */
    const castText = await finishedCastText({
      castText: await readFile(
        result.castPath,
        'utf8',
      ),
      scenario,
      readBashCommandParts: options.readBashCommandParts
        ?? createBashCommandPartsReader({ checkoutFilePath: recorderBundlePath, },),
    },);
    /**
     Scan options applied before the cast reaches its destination.
     */
    const scanOptions = options.scanOptions
      ?? await defaultPrivateDataScanOptions();
    assertNoPrivateData({
      text: castText,
      options: scanOptions,
      sourceName: basename(destinationPath,),
    },);
    /**
     Folder that receives the final cast file.
     */
    const destinationDirectory = dirname(destinationPath,);
    await mkdir(
      destinationDirectory,
      { recursive: true, },
    );
    /**
     Temporary file renamed to the destination after the clean write.
     */
    const stagedDestination = join(
      destinationDirectory,
      `.${basename(destinationPath,)}.${String(process.pid,)}.tmp`,
    );
    await writeScannedCast({
      text: castText,
      destinationPath: stagedDestination,
      options: scanOptions,
      sourceName: basename(destinationPath,),
    },);
    await rename(
      stagedDestination,
      destinationPath,
    );
    await rm(
      stagingDirectory,
      {
        recursive: true,
        force: true,
      },
    );
    return {
      castPath: destinationPath,
      imageReference: result.imageReference,
    };
  }
  catch (error) {
    await rm(
      stagingDirectory,
      {
        recursive: true,
        force: true,
      },
    );
    throw error;
  }
}

/**
 Suggests where a package's recording cast belongs.

 @param packageDirectory - package folder
 
 @param castFileName - `.cast` file name

 @returns `<packageDirectory>/asset/readme/<castFileName>`

 @example
 ```ts
 const out = readmeCastPath({ packageDirectory: 'package/demo', castFileName: 'demo.cast' });
 ```
 */
export function readmeCastPath({
  packageDirectory,
  castFileName,
}: {
  readonly packageDirectory: string;
  readonly castFileName: string;
},): string {
  return join(
    packageDirectory,
    'asset',
    'readme',
    castFileName,
  );
}
