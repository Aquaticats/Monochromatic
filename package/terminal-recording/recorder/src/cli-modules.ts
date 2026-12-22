/**
 Staging the relative chunks a split built CLI entry imports into the
 recording input folder.

 The container mounts no host folder, so a generated entry that imports a
 sibling chunk cannot run unless that chunk sits at the same relative path
 beside the staged command.
 */

import {
  copyFile,
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  importSpecifiersOf,
  isRelativeSpecifier,
} from './generated-module-imports.ts';

/**
 Reads one generated module's text, naming the module in the error.

 @param modulePath - host path of the generated module

 @returns module text

 @throws RecordingEnvironmentError when the module cannot be read
 */
async function readModuleText(modulePath: string,): Promise<string> {
  try {
    return await readFile(
      modulePath,
      'utf8',
    );
  }
  catch (error: unknown) {
    throw new RecordingEnvironmentError(
      `cannot read built CLI module ${modulePath}: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Copies the relative modules a built CLI entry imports into the staged bin
 folder, at the relative path the entry's import specifiers name.

 @param cliExecutablePath - host path of the built CLI entry

 @param binDirectory - staged input bin folder that receives the chunks

 @throws RecordingEnvironmentError when a relative import leaves the entry
   folder or a module cannot be staged

 @example
 ```ts
 await stageCliModules({ cliExecutablePath, binDirectory });
 ```
 */
export async function stageCliModules({
  cliExecutablePath,
  binDirectory,
}: {
  readonly cliExecutablePath: string;
  readonly binDirectory: string;
},): Promise<void> {
  /**
   Absolute path of the built CLI entry.
   */
  const entryPath = resolve(cliExecutablePath,);
  /**
   Folder the relative specifiers are resolved against and mirrored into.
   */
  const entryDirectory = dirname(entryPath,);
  /**
   Module paths still to read and scan; entries appended during the walk are
   visited in this same loop.
   */
  const pending = [entryPath,];
  /**
   Module paths already staged or queued, so shared chunks are copied once.
   */
  const seen = new Set<string>([entryPath,],);
  for (const modulePath of pending) {
    /**
     Generated module text.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- reads each reachable module before scanning it.
    const text = await readModuleText(modulePath,);
    for (const specifier of importSpecifiersOf(text,)) {
      if (!isRelativeSpecifier(specifier,))
        continue;
      /**
       Host path the relative specifier names.
       */
      const resolvedPath = resolve(
        dirname(modulePath,),
        specifier,
      );
      if (seen.has(resolvedPath,))
        continue;
      /**
       Path the module takes relative to the entry folder.
       */
      const relativePath = relative(
        entryDirectory,
        resolvedPath,
      );
      if (relativePath.startsWith('..',) || isAbsolute(relativePath,)) {
        throw new RecordingEnvironmentError(
          `built CLI module ${modulePath} imports "${specifier}", which leaves ${entryDirectory}`,
        );
      }
      seen.add(resolvedPath,);
      /**
       Destination beside the staged command.
       */
      const destination = join(
        binDirectory,
        relativePath,
      );
      try {
        // oxlint-disable-next-line eslint/no-await-in-loop -- stages each reachable chunk before scanning its imports.
        await mkdir(
          dirname(destination,),
          { recursive: true, },
        );
        // oxlint-disable-next-line eslint/no-await-in-loop -- copies the chunk whose folder was just created.
        await copyFile(
          resolvedPath,
          destination,
        );
      }
      catch (error: unknown) {
        throw new RecordingEnvironmentError(
          `cannot stage built CLI module ${resolvedPath}: ${caughtValueText(error,)}`,
        );
      }
      pending.push(resolvedPath,);
    }
  }
}
