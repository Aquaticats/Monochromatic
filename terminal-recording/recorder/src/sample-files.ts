/**
 Resolving a scenario's sample file declarations into text and placing them
 in the invented home folder.

 A sample file either carries its text inside the scenario or names a file
 beside the scenario module. Paths are normalized and checked here again so
 no declaration can leave the invented home folder.
 */

import {
  mkdir,
  readFile,
  utimes,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  isAbsolute,
  relative,
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { ScenarioError, } from './errors.ts';
import {
  normalizedHomeFilePath,
  UNSAFE_PATH,
} from './relative-file-path.ts';
import type {
  Scenario,
  ScenarioSampleFile,
} from './scenario.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 Name of the manifest staging sample file text for the in-container run.
 */
export const SAMPLE_FILES_MANIFEST_FILE = 'sample-files.json';

/**
 One sample file with its resolved text.
 */
export type ResolvedScenarioSampleFile = {
  readonly path: string;
  readonly content: string;
  readonly modifiedAt?: string;
};

/**
 Resolves every sample file a scenario declares, reading files beside it.

 @param scenario - validated scenario with optional sample files

 @param scenarioFilePath - host path of the scenario `.ts` module

 @returns sample files with safe paths and resolved text

 @throws ScenarioError when a path leaves its allowed folder or a beside file
   cannot be read

 @example
 ```ts
 const files = await resolveScenarioSampleFiles({ scenario, scenarioFilePath });
 ```
 */
export async function resolveScenarioSampleFiles({
  scenario,
  scenarioFilePath,
}: {
  readonly scenario: Scenario;
  readonly scenarioFilePath: string;
},): Promise<readonly ResolvedScenarioSampleFile[]> {
  /**
   Sample file declarations from the scenario.
   */
  const declared: readonly ScenarioSampleFile[] = scenario.sampleFiles ?? [];
  /**
   Folder holding the scenario module and its beside files.
   */
  const scenarioDirectory = dirname(resolve(scenarioFilePath,),);
  /**
   Resolved sample files in declaration order.
   */
  const resolved: ResolvedScenarioSampleFile[] = [];
  for (const file of declared) {
    /**
     Normalized path inside the invented home folder.
     */
    const path = normalizedHomeFilePath(file.path,);
    if (path === UNSAFE_PATH) {
      throw new ScenarioError(
        `sample file path "${file.path}" leaves the home folder`,
      );
    }
    if ((typeof file.content) === 'string') {
      resolved.push({
        path,
        content: file.content,
        ...file.modifiedAt === undefined ? {} : { modifiedAt: file.modifiedAt, },
      },);
      continue;
    }
    if ((typeof file.from) !== 'string') {
      throw new ScenarioError(
        `sample file "${file.path}" must declare either "content" or "from"`,
      );
    }
    /**
     Normalized source path relative to the scenario folder.
     */
    const sourceRelative = normalizedHomeFilePath(file.from,);
    if (sourceRelative === UNSAFE_PATH) {
      throw new ScenarioError(
        `sample file source "${file.from}" leaves the scenario folder`,
      );
    }
    /**
     Host path of the source text beside the scenario.
     */
    const sourcePath = resolve(
      scenarioDirectory,
      sourceRelative,
    );
    /**
     Source path relative to the scenario folder after resolution.
     */
    const inside = relative(
      scenarioDirectory,
      sourcePath,
    );
    if (inside.startsWith('..',) || isAbsolute(inside,)) {
      throw new ScenarioError(
        `sample file source "${file.from}" leaves the scenario folder`,
      );
    }
    try {
      /* oxlint-disable eslint/no-await-in-loop -- resolves each declared sample file in order. */
      /**
       File text read from beside the scenario.
       */
      const content = await readFile(
        sourcePath,
        'utf8',
      );
      /* oxlint-enable eslint/no-await-in-loop */
      resolved.push({
        path,
        content,
        ...file.modifiedAt === undefined ? {} : { modifiedAt: file.modifiedAt, },
      },);
    }
    catch (error) {
      throw new ScenarioError(
        `cannot read sample file "${file.from}" beside ${basename(scenarioFilePath,)}: ${caughtValueText(error,)}`,
      );
    }
  }
  return resolved;
}

/**
 Writes resolved sample files into the invented home folder with writable
 owner permissions and created parent folders.

 @param homeDirectory - invented home folder path

 @param files - resolved sample files to place

 @throws ScenarioError when a path leaves the home folder

 @example
 ```ts
 await placeScenarioSampleFiles({ homeDirectory: '/home/recorder', files });
 ```
 */
export async function placeScenarioSampleFiles({
  homeDirectory,
  files,
}: {
  readonly homeDirectory: string;
  readonly files: readonly ResolvedScenarioSampleFile[];
},): Promise<void> {
  /**
   Absolute invented home folder.
   */
  const homeRoot = resolve(homeDirectory,);
  for (const file of files) {
    /**
     Normalized path inside the invented home folder.
     */
    const path = normalizedHomeFilePath(file.path,);
    if (path === UNSAFE_PATH) {
      throw new ScenarioError(
        `sample file path "${file.path}" leaves the home folder`,
      );
    }
    /**
     Destination path under the invented home folder.
     */
    const destination = resolve(
      homeRoot,
      path,
    );
    /**
     Destination relative to the home folder after resolution.
     */
    const inside = relative(
      homeRoot,
      destination,
    );
    if (inside.startsWith('..',) || isAbsolute(inside,)) {
      throw new ScenarioError(
        `sample file path "${file.path}" leaves the home folder`,
      );
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- places each declared sample file in order.
    await mkdir(
      dirname(destination,),
      { recursive: true, },
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- writes the file whose folder was just created.
    await writeFile(
      destination,
      file.content,
      {
        encoding: 'utf8',
        mode: 0o644,
      },
    );
    if (file.modifiedAt !== undefined) {
      /**
       Modification time shared by the file and its parent folder.
       */
      const modified = new Date(file.modifiedAt,);
      // oxlint-disable-next-line eslint/no-await-in-loop -- sets time on the file whose folder was just created.
      await utimes(
        destination,
        modified,
        modified,
      );
      // oxlint-disable-next-line eslint/no-await-in-loop -- sets time on the folder holding that file.
      await utimes(
        dirname(destination,),
        modified,
        modified,
      );
    }
  }
}

/**
 Writes the sample files manifest staged beside the scenario for the
 in-container run.

 @param inputDirectory - staged input folder mounted beside the scenario

 @param files - resolved sample files

 @example
 ```ts
 await writeSampleFilesManifest({ inputDirectory, files });
 ```
 */
export async function writeSampleFilesManifest({
  inputDirectory,
  files,
}: {
  readonly inputDirectory: string;
  readonly files: readonly ResolvedScenarioSampleFile[];
},): Promise<void> {
  await writeFile(
    resolve(
      inputDirectory,
      SAMPLE_FILES_MANIFEST_FILE,
    ),
    JSON.stringify(files,),
    'utf8',
  );
}

/**
 Reads the manifest text of staged sample files.

 @param manifestPath - path of the staged manifest

 @returns manifest text
 */
async function readManifestText(manifestPath: string,): Promise<string> {
  try {
    return await readFile(
      manifestPath,
      'utf8',
    );
  }
  catch (error) {
    throw new ScenarioError(
      `cannot read staged sample files manifest ${manifestPath}: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Parses the JSON of the staged sample files manifest.

 @param text - manifest text

 @returns parsed JSON value
 */
function parseManifestJson(text: string,): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new ScenarioError(
      `staged sample files manifest is not JSON: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Reads the staged sample files manifest inside the recording container.

 @param inputDirectory - staged input folder mounted inside the container

 @returns sample files with safe paths, or an empty list when absent

 @throws ScenarioError when the manifest is malformed or a path leaves home

 @example
 ```ts
 const files = await readStagedSampleFiles('/recording/input');
 ```
 */
export async function readStagedSampleFiles(
  inputDirectory: string,
): Promise<readonly ResolvedScenarioSampleFile[]> {
  /**
   Manifest path inside the staged input folder.
   */
  const manifestPath = resolve(
    inputDirectory,
    SAMPLE_FILES_MANIFEST_FILE,
  );
  /**
   Manifest text read from the input folder.
   */
  const text = await readManifestText(manifestPath,);
  /**
   Parsed manifest value before checking.
   */
  const parsed = parseManifestJson(text,);
  if (!Array.isArray(parsed,))
    throw new ScenarioError('staged sample files manifest must be an array',);
  /**
   Checked sample files from the manifest.
   */
  const files: ResolvedScenarioSampleFile[] = [];
  for (const entry of parsed) {
    if (!isUnknownRecord(entry,)) {
      throw new ScenarioError('staged sample file entry must be an object',);
    }
    /**
     Path field of one manifest entry.
     */
    const { path, } = entry;
    /**
     Content field of one manifest entry.
     */
    const { content, } = entry;
    /**
     Optional modification timestamp of one manifest entry.
     */
    const { modifiedAt, } = entry;
    if ((typeof path) !== 'string') {
      throw new ScenarioError('staged sample file path must be a string',);
    }
    if ((typeof content) !== 'string') {
      throw new ScenarioError('staged sample file content must be a string',);
    }
    if ((modifiedAt !== undefined) && ((typeof modifiedAt) !== 'string')) {
      throw new ScenarioError('staged sample file modifiedAt must be a string',);
    }
    if ((modifiedAt !== undefined) && Number.isNaN(Date.parse(modifiedAt,))) {
      throw new ScenarioError(
        'staged sample file modifiedAt must be an ISO 8601 date time',
      );
    }
    /**
     Normalized path inside the invented home folder.
     */
    const normalized = normalizedHomeFilePath(path,);
    if (normalized === UNSAFE_PATH) {
      throw new ScenarioError(
        `sample file path "${path}" leaves the home folder`,
      );
    }
    files.push({
      path: normalized,
      content,
      ...modifiedAt === undefined ? {} : { modifiedAt, },
    },);
  }
  return files;
}
