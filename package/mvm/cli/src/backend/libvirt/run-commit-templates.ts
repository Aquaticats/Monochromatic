/**
 The per-worktree qcow2 templates of the local `run-commit` port: one standalone
 qcow2 file per worktree under `~/.local/share/mvm/run-commit/`, named after the
 template the core derived, published by an atomic rename and ignored by every
 listing while its hidden temporary name stands.

 @module
 */

import {
  link,
  readdir,
  rm,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import {
  DATA_DIR,
  validateName,
} from '../../config.ts';

//region Constants

/**
 Folder under mvm's data directory holding one qcow2 template per worktree.
 */
export const LOCAL_RUN_COMMIT_TEMPLATES_FOLDER_NAME = 'run-commit';

/**
 Suffix of every local `run-commit` template file.
 */
export const LOCAL_RUN_COMMIT_TEMPLATE_SUFFIX = '.qcow2';

//endregion Constants

//region Paths

/**
 Folder holding this account's local `run-commit` templates.

 @returns absolute folder path

 @example
 ```ts
 localRunCommitTemplatesDir(); // '~/.local/share/mvm/run-commit'
 ```
 */
export function localRunCommitTemplatesDir(): string {
  return join(
    DATA_DIR,
    LOCAL_RUN_COMMIT_TEMPLATES_FOLDER_NAME,
  );
}

/**
 Path of one worktree's qcow2 template.

 @param dir - folder holding templates

 @param templateName - worktree template name derived by the core

 @returns absolute template path

 @throws Error when the template name is not a valid machine name

 @example
 ```ts
 localRunCommitTemplatePath({ dir: '/data/run-commit', templateName: 'wt-0123456789ab' });
 ```
 */
export function localRunCommitTemplatePath({
  dir,
  templateName,
}: {
  readonly dir: string;
  readonly templateName: string;
},): string {
  validateName(templateName,);
  return join(
    dir,
    `${templateName}${LOCAL_RUN_COMMIT_TEMPLATE_SUFFIX}`,
  );
}

/**
 Hidden hard link one machine's overlay disk names as its backing file, so a
 template replaced under the same name while the machine stands leaves that
 machine's base whole.

 @param dir - folder holding templates

 @param templateName - worktree template name

 @param machineName - ephemeral machine name without mvm's prefix

 @returns absolute path of the private backing link

 @example
 ```ts
 localRunCommitBackingLinkPath({ dir: '/data/run-commit', machineName: 'wt-e1a2b3c4', templateName: 'wt-0123456789ab' });
 ```
 */
export function localRunCommitBackingLinkPath({
  dir,
  machineName,
  templateName,
}: {
  readonly dir: string;
  readonly machineName: string;
  readonly templateName: string;
},): string {
  validateName(machineName,);
  validateName(templateName,);
  return join(
    dir,
    `.${templateName}.${machineName}.backing${LOCAL_RUN_COMMIT_TEMPLATE_SUFFIX}`,
  );
}

/**
 Prefix writeCacheFileIntoPlace gives every hidden temporary file beside one
 destination.

 @param destPath - path the template is published under

 @returns name prefix of its temporary part files

 @example
 ```ts
 localTemplatePartPrefixOf('/data/run-commit/wt-0123456789ab.qcow2'); // '.wt-0123456789ab.qcow2.part-'
 ```
 */
function localTemplatePartPrefixOf(destPath: string,): string {
  return `.${basename(destPath,)}.part-`;
}

//endregion Paths

//region Reading and writing

/**
 Links one worktree template into a hidden private name for one machine's
 backing chain, so replacing the template's own name cannot change that
 machine's base.

 @param templatePath - template path the name points at now

 @param backingLinkPath - hidden link path the machine's overlay records

 @throws Error when the link cannot be made, such as a missing template

 @example
 ```ts
 await linkRunCommitTemplate({ backingLinkPath, templatePath });
 ```
 */
export async function linkRunCommitTemplate({
  backingLinkPath,
  templatePath,
}: {
  readonly backingLinkPath: string;
  readonly templatePath: string;
},): Promise<void> {
  await link(
    templatePath,
    backingLinkPath,
  );
}

/**
 Every worktree template name this host holds, ignoring hidden temporary and
 backing files.

 @param dir - folder holding templates

 @returns template names, sorted

 @example
 ```ts
 await listLocalRunCommitTemplates({ dir: '/data/run-commit' }); // ['wt-0123456789ab']
 ```
 */
export async function listLocalRunCommitTemplates({
  dir,
}: {
  readonly dir: string;
},): Promise<readonly string[]> {
  try {
    /**
     Entries of the templates folder, files and folders alike.
     */
    const entries = await readdir(dir,);
    return entries
      .filter(function isTemplateFile(entry,) {
        return (!entry.startsWith('.',)) && entry.endsWith(LOCAL_RUN_COMMIT_TEMPLATE_SUFFIX,);
      },)
      .map(function nameOf(entry,) {
        return entry.slice(
          0,
          -LOCAL_RUN_COMMIT_TEMPLATE_SUFFIX.length,
        );
      },)
      .toSorted();
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Removes one worktree template and any hidden part file its publish left.

 @param dir - folder holding templates

 @param templateName - worktree template name

 @example
 ```ts
 await removeLocalRunCommitTemplate({ dir: '/data/run-commit', templateName: 'wt-0123456789ab' });
 ```
 */
export async function removeLocalRunCommitTemplate({
  dir,
  templateName,
}: {
  readonly dir: string;
  readonly templateName: string;
},): Promise<void> {
  /**
   Path of the template itself.
   */
  /**
   Path of the template itself.
   */
  const templatePath = localRunCommitTemplatePath({
    dir,
    templateName,
  },);
  await rm(
    templatePath,
    { force: true, },
  );
  await removeLocalRunCommitTemplateParts({
    dir,
    templateName,
  },);
}

/**
 Removes hidden part files a killed publish of one template left beside it, so a
 fresh publish does not leave them there for good.

 @param dir - folder holding templates

 @param templateName - worktree template name

 @example
 ```ts
 await removeLocalRunCommitTemplateParts({ dir: '/data/run-commit', templateName: 'wt-0123456789ab' });
 ```
 */
export async function removeLocalRunCommitTemplateParts({
  dir,
  templateName,
}: {
  readonly dir: string;
  readonly templateName: string;
},): Promise<void> {
  /**
   Path of the template whose part files are removed.
   */
  const templatePath = localRunCommitTemplatePath({
    dir,
    templateName,
  },);
  /**
   Prefix of the part files written beside it.
   */
  const partPrefix = localTemplatePartPrefixOf(templatePath,);
  try {
    /**
     Entries of the templates folder.
     */
    const entries = await readdir(dir,);
    for (const entry of entries) {
      if (!entry.startsWith(partPrefix,))
        continue;
      // oxlint-disable-next-line no-await-in-loop -- one stale part file at a time
      await rm(
        join(
          dir,
          entry,
        ),
        { force: true, },
      );
    }
  }
  catch (error: unknown) {
    if (!(Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')))
      throw error;
  }
}

/**
 Removes the hidden backing links one machine's overlay named, once the machine
 is confirmed gone.

 @param dir - folder holding templates

 @param machineName - ephemeral machine name without mvm's prefix

 @example
 ```ts
 await removeLocalRunCommitBackingLinks({ dir: '/data/run-commit', machineName: 'wt-e1a2b3c4' });
 ```
 */
export async function removeLocalRunCommitBackingLinks({
  dir,
  machineName,
}: {
  readonly dir: string;
  readonly machineName: string;
},): Promise<void> {
  /**
   Suffix every backing link of this machine ends with.
   */
  const suffix = `.${machineName}.backing${LOCAL_RUN_COMMIT_TEMPLATE_SUFFIX}`;
  try {
    /**
     Entries of the templates folder.
     */
    const entries = await readdir(dir,);
    for (const entry of entries) {
      if (!entry.endsWith(suffix,))
        continue;
      // oxlint-disable-next-line no-await-in-loop -- one stale backing link at a time
      await rm(
        join(
          dir,
          entry,
        ),
        { force: true, },
      );
    }
  }
  catch (error: unknown) {
    if (!(Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')))
      throw error;
  }
}

/**
 One hidden backing link of a worktree template and the machine whose overlay
 names it.
 */
export type LocalRunCommitBackingLink = {
  /**
   Machine name without mvm's prefix.
   */
  readonly machineName: string;
  /**
   Absolute path of the hidden hard link.
   */
  readonly path: string;
};

/**
 Every hidden backing link of one template, with the machine each names.

 @param dir - folder holding templates

 @param templateName - worktree template name

 @returns backing links, sorted by machine name

 @example
 ```ts
 await localRunCommitBackingLinks({ dir: '/data/run-commit', templateName: 'wt-a' });
 ```
 */
export async function localRunCommitBackingLinks({
  dir,
  templateName,
}: {
  readonly dir: string;
  readonly templateName: string;
},): Promise<readonly LocalRunCommitBackingLink[]> {
  validateName(templateName,);
  /**
   Prefix every backing link of this template begins with.
   */
  const prefix = `.${templateName}.`;
  /**
   Suffix every backing link ends with.
   */
  const suffix = `.backing${LOCAL_RUN_COMMIT_TEMPLATE_SUFFIX}`;
  try {
    /**
     Entries of the templates folder.
     */
    const entries = await readdir(dir,);
    return entries
      .filter(function isBackingLinkOfTemplate(entry,) {
        return entry.startsWith(prefix,) && entry.endsWith(suffix,)
          && (entry.length > (prefix.length + suffix.length));
      },)
      .map(function linkOf(entry,): LocalRunCommitBackingLink {
        return {
          machineName: entry.slice(
            prefix.length,
            -suffix.length,
          ),
          path: join(
            dir,
            entry,
          ),
        };
      },)
      .toSorted(function byMachineName(
        first,
        second,
      ) {
        return first.machineName
          .localeCompare(second.machineName,);
      },);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Removes one hidden backing link of one template, leaving its template and every
 other link alone.

 @param dir - folder holding templates

 @param templateName - worktree template name

 @param machineName - machine name without mvm's prefix

 @example
 ```ts
 await removeLocalRunCommitBackingLink({ dir: '/data/run-commit', machineName: 'wt-e1a2b3c4', templateName: 'wt-a' });
 ```
 */
export async function removeLocalRunCommitBackingLink({
  dir,
  machineName,
  templateName,
}: {
  readonly dir: string;
  readonly machineName: string;
  readonly templateName: string;
},): Promise<void> {
  await rm(
    localRunCommitBackingLinkPath({
      dir,
      machineName,
      templateName,
    },),
    { force: true, },
  );
}

/**
 The names of the machines whose hidden backing links still point at one
 template, read from the hidden link names in the templates folder.

 @param dir - folder holding templates

 @param templateName - worktree template name

 @returns machine names, sorted

 @example
 ```ts
 await localRunCommitBackingMachineNames({ dir: '/data/run-commit', templateName: 'wt-a' });
 ```
 */
export async function localRunCommitBackingMachineNames({
  dir,
  templateName,
}: {
  readonly dir: string;
  readonly templateName: string;
},): Promise<readonly string[]> {
  return (await localRunCommitBackingLinks({
    dir,
    templateName,
  },)).map(function machineOf(machineLink,) {
    return machineLink.machineName;
  },);
}

/**
 One description per kept worktree template, naming its path so a person sees
 what stays on this host.

 @param dir - folder holding templates

 @param name - template name

 @returns the template's display line

 @example
 ```ts
 localRunCommitTemplateDisplay({ dir: '/data/run-commit', name: 'wt-a' });
 ```
 */
export function localRunCommitTemplateDisplay({
  dir,
  name,
}: {
  readonly dir: string;
  readonly name: string;
},): string {
  return `run-commit template ${name} at ${localRunCommitTemplatePath({
    dir,
    templateName: name,
  },)} (a warm cache, not a machine)`;
}

/**
 One line per kept worktree template, naming its path so a person sees what
 stays on this host.

 @param dir - folder holding templates

 @returns one line per template, in sorted name order

 @example
 ```ts
 await localRunCommitTemplateLines({ dir: '/data/run-commit' });
 ```
 */
export async function localRunCommitTemplateLines({
  dir,
}: {
  readonly dir: string;
},): Promise<readonly string[]> {
  return (await listLocalRunCommitTemplates({ dir, },)).map(function lineOf(name,) {
    return localRunCommitTemplateDisplay({
      dir,
      name,
    },);
  },);
}

//endregion Reading and writing
