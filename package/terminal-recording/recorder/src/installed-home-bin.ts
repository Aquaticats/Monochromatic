/**
 Staging the command names a package manifest declares under `bin` as small
 wrappers in the recording input bin folder, calling the installed entry under
 the invented home folder.
 */

import {
  access,
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  constants,
} from 'node:fs';
import {
  join,
} from 'node:path';

import {
  isSafeCommandName,
  STAGED_COMMAND_MODE,
} from './environment-arguments.ts';
import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  normalizedHomeFilePath,
  UNSAFE_PATH,
} from './relative-file-path.ts';
import {
  isUnknownRecord,
} from './unknown-record.ts';

/**
 Quotes text as one shell word with single quotes.

 @param text - literal text placed in the script

 @returns shell-quoted form of that text

 @example
 ```ts
 const quoted = shellSingleQuoted("a'b");
 ```
 */
function shellSingleQuoted(text: string,): string {
  /**
   Single quote character wrapping the shell word.
   */
  const quote = "'";
  /**
   Single quote encoded inside a shell word.
   */
  const escapedQuote = String.raw`'\''`;
  return `${quote}${text.replaceAll(
    quote,
    escapedQuote,
  )}${quote}`;
}

/**
 One executable command declared by the package manifest's `bin` field.
 */
type PackageBinEntry = {
  readonly name: string;
  readonly target: string;
};

/**
 Reads the manifest object of the package being staged.

 @param packageDirectory - package folder holding the manifest

 @returns parsed manifest object

 @throws RecordingEnvironmentError when the manifest is not a JSON object
 */
async function manifestRecordOf(packageDirectory: string,): Promise<Record<string, unknown>> {
  /**
   Manifest text of the package being staged.
   */
  const text = await readFile(
    join(
      packageDirectory,
      'package.json',
    ),
    'utf8',
  );
  /**
   Parsed manifest value before checking its shape.
   */
  const value: unknown = JSON.parse(text,);
  if (!isUnknownRecord(value,)) {
    throw new RecordingEnvironmentError(
      `package.json of ${packageDirectory} is not an object`,
    );
  }
  return value;
}

/**
 Turns a manifest `bin` target into a safe path inside the package folder.

 @param packageDirectory - package folder named in the error

 @param target - raw manifest target path

 @returns normalized relative target path

 @throws RecordingEnvironmentError when the target leaves the package
 */
function normalizedBinTarget({
  packageDirectory,
  target,
}: {
  readonly packageDirectory: string;
  readonly target: string;
},): string {
  /**
   Normalized relative path of the manifest bin target.
   */
  const normalized = normalizedHomeFilePath(target,);
  if (normalized === UNSAFE_PATH) {
    throw new RecordingEnvironmentError(
      `package.json of ${packageDirectory} names bin target "${target}" outside the package`,
    );
  }
  return normalized;
}

/**
 Reads the `bin` entries of a package manifest.

 @param packageDirectory - package folder holding the manifest

 @param packageName - installed package name used for a string-form bin

 @returns command names and their relative targets

 @throws RecordingEnvironmentError when `bin` is malformed or unsafe
 */
async function packageBinEntries({
  packageDirectory,
  packageName,
}: {
  readonly packageDirectory: string;
  readonly packageName: string;
},): Promise<readonly PackageBinEntry[]> {
  /**
   Parsed manifest object.
   */
  const manifest = await manifestRecordOf(packageDirectory,);
  /**
   Raw `bin` field, absent for packages without a command.
   */
  const { bin, } = manifest;
  if ((bin === undefined) || (bin === null))
    return [];
  if ((typeof bin) === 'string') {
    return [
      {
        name: packageName.split('/',)
          .at(-1,)
          ?? packageName,
        target: normalizedBinTarget({
          packageDirectory,
          target: bin,
        },),
      },
    ];
  }
  if (!isUnknownRecord(bin,)) {
    throw new RecordingEnvironmentError(
      `package.json of ${packageDirectory} has a malformed bin field`,
    );
  }
  /**
   Checked bin entries in manifest order.
   */
  const entries: PackageBinEntry[] = [];
  for (const [name, target,] of Object.entries(bin,)) {
    if (!isSafeCommandName(name,)) {
      throw new RecordingEnvironmentError(
        `package.json of ${packageDirectory} names bin command "${name}" that is not a plain command name`,
      );
    }
    if ((typeof target) !== 'string') {
      throw new RecordingEnvironmentError(
        `package.json of ${packageDirectory} has a non-string bin target for "${name}"`,
      );
    }
    entries.push({
      name,
      target: normalizedBinTarget({
        packageDirectory,
        target,
      },),
    },);
  }
  return entries;
}

/**
 Stages executable wrappers for the package manifest's `bin` commands into the
 recording input bin folder, calling the installed target under the invented
 home folder.

 @param inputDirectory - staged input folder mounted read-only inside the container

 @param packageDirectory - host package folder holding the manifest

 @param packageName - installed package name under the invented home node_modules

 @throws RecordingEnvironmentError when the manifest bin field or target is unsafe or a target is missing

 @example
 ```ts
 await stageInstalledBinWrappers({ inputDirectory: '/staging/input', packageDirectory: '/repo/pkg', packageName: '@scope/demo' });
 ```
 */
export async function stageInstalledBinWrappers({
  inputDirectory,
  packageDirectory,
  packageName,
}: {
  readonly inputDirectory: string;
  readonly packageDirectory: string;
  readonly packageName: string;
},): Promise<void> {
  /**
   Command entries declared by the manifest.
   */
  const entries = await packageBinEntries({
    packageDirectory,
    packageName,
  },);
  /**
   Staged bin folder receiving the command wrappers.
   */
  const binDirectory = join(
    inputDirectory,
    'bin',
  );
  await mkdir(
    binDirectory,
    { recursive: true, },
  );
  for (const entry of entries) {
    /**
     Host path of the bin target inside the package folder.
     */
    const targetPath = join(
      packageDirectory,
      entry.target,
    );
    /**
     Whether the package contains the declared bin target.
     */
    let targetPresent = true;
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- checks each bin target before writing its wrapper.
      await access(
        targetPath,
        constants.R_OK,
      );
    }
    catch (error) {
      if (((typeof error) === 'object')
        && (error !== null)
        && ('code' in error)
        && (error.code === 'ENOENT'))
        targetPresent = false;
      else
        throw error;
    }
    if (!targetPresent) {
      throw new RecordingEnvironmentError(
        `package.json of ${packageDirectory} names missing bin target "${entry.target}"`,
      );
    }
    /**
     Staged wrapper path in the recording input bin folder.
     */
    const wrapperPath = join(
      binDirectory,
      entry.name,
    );
    /**
     Installed target path relative to the invented home.
     */
    const installedRelative = `${packageName}/${entry.target}`;
    // oxlint-disable-next-line eslint/no-await-in-loop -- writes each command wrapper in manifest order.
    await writeFile(
      wrapperPath,
      `#!/bin/sh\nexec node "$HOME"/node_modules/${shellSingleQuoted(installedRelative,)} "$@"\n`,
      'utf8',
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- makes each written command wrapper executable.
    await chmod(
      wrapperPath,
      STAGED_COMMAND_MODE,
    );
  }
}
