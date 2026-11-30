/**
 The name of the repository's own settings file, as the gate image receives it.
 */
import { access, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The settings file name of the current program.
 */
const CURRENT_SETTINGS_FILE = 'monochromatic-git-policy-cli.config.jsonc';

/**
 The settings file name an earlier release of the program read, which a repository that was not renamed yet still keeps
 (this repository renamed its file in step 3 of `doc/planning/git-policy-cli-program-rename.md`).
 */
const EARLIER_SETTINGS_FILE = 'cli-git.config.jsonc';

/**
 Report whether a file exists.

 @param path - the file to look for

 @returns whether it exists

 @throws The error of the look when it is not "no such file", so a permission problem is not read as absence
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    if (!('code' in error))
      throw error;
    if (error.code !== 'ENOENT')
      throw error;
    return false;
  }
}

/**
 The repository root this package's tasks work in, which is where the settings file sits.
 */
const DEFAULT_ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Find the repository's settings file the way the wrapper does: the current name when it exists, else the earlier name.

 @param root - the repository root to look in, which a caller states so the answer never depends on its working directory

 @returns the file name, relative to the repository root, that the gate image copies to its `/work`

 @example
 ```ts
 await repositorySettingsFileName(); // => 'monochromatic-git-policy-cli.config.jsonc' here, 'cli-git.config.jsonc' in a repository not renamed yet
 ```
 */
export async function repositorySettingsFileName({
  root = DEFAULT_ROOT,
}: {
  readonly root?: string;
} = {},): Promise<string> {
  if (await fileExists(join(
    root,
    CURRENT_SETTINGS_FILE,
  ),))
    return CURRENT_SETTINGS_FILE;
  if (await fileExists(join(
    root,
    EARLIER_SETTINGS_FILE,
  ),))
    return EARLIER_SETTINGS_FILE;
  return CURRENT_SETTINGS_FILE;
}
