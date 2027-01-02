/**
 Installs the staged Node, removal scripts and remove command over an earlier
 attempt's files, and restores the earlier files when any step fails.

 @module
 */

import {
  access,
  rename,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  JOB_USER_REMOVAL_SCRIPT_NAMES,
  jobUserInstalledNode,
  jobUserRemoveCommandPath,
  jobUserToolsFolder,
} from './macos-job-user-tools.ts';

//region Constants

/**
 Staging name of the new tools folder.
 */
const STAGING_TOOLS_NAME = '.tools.new';

/**
 Staging name of the new remove command.
 */
const STAGING_COMMAND_NAME = 'remove-the-job-user.new';

/**
 Backup name of an earlier tools folder while the new one is installed.
 */
const OLD_TOOLS_NAME = '.tools.before-setup';

/**
 Backup name of an earlier remove command while the new one is installed.
 */
const OLD_COMMAND_NAME = 'remove-the-job-user.before-setup';

//endregion Constants

//region Helpers

/**
 Whether a path stands on the filesystem.

 @param path - path to test

 @returns whether the path can be reached
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    return false;
  }
}

/**
 Throws when an installed Node, removal script or remove command is not at its
 final path.

 @param markerDir - folder holding the marker folder's contents
 */
async function assertInstalledTools(markerDir: string,): Promise<void> {
  /**
   Folder holding the installed Node and scripts.
   */
  const toolsFolder = jobUserToolsFolder(markerDir,);
  /**
   Every path the install had to leave behind.
   */
  const paths = [
    jobUserInstalledNode(markerDir,),
    ...JOB_USER_REMOVAL_SCRIPT_NAMES.map(function scriptPath(script: string,): string {
      return join(
        toolsFolder,
        script,
      );
    },),
    jobUserRemoveCommandPath(markerDir,),
  ];
  /**
   Whether each installed path stands.
   */
  const checked = await Promise.all(
    paths.map(async function checkPath(path: string,) {
      return {
        ok: await pathStands(path,),
        path,
      };
    },),
  );
  /**
   Paths that are missing.
   */
  const missing = checked
    .filter(function notPresent(entry: { readonly ok: boolean },): boolean {
      return !entry.ok;
    },)
    .map(function pathOf(entry: { readonly path: string },): string {
      return entry.path;
    },);
  if (missing.length > 0)
    throw new Error(`installed file ${missing.join(', ')} is missing`,);
}

//endregion Helpers

//region Installing the staged tools

/**
 Replaces earlier tools and remove command with the staged ones, putting the
 earlier files back when the replacement or the check fails.

 @param markerDir - folder holding the marker folder's contents

 @example
 ```ts
 await installStagedTools('/var/db/macos-job-users');
 ```
 */
export async function installStagedTools(markerDir: string,): Promise<void> {
  /**
   Final tools folder path.
   */
  const toolsFolder = jobUserToolsFolder(markerDir,);
  /**
   Final remove command path.
   */
  const commandPath = jobUserRemoveCommandPath(markerDir,);
  /**
   Staged tools folder path.
   */
  const stagingTools = join(
    markerDir,
    STAGING_TOOLS_NAME,
  );
  /**
   Staged command path.
   */
  const stagingCommand = join(
    markerDir,
    STAGING_COMMAND_NAME,
  );
  /**
   Backup path of an earlier tools folder.
   */
  const oldTools = join(
    markerDir,
    OLD_TOOLS_NAME,
  );
  /**
   Backup path of an earlier remove command.
   */
  const oldCommand = join(
    markerDir,
    OLD_COMMAND_NAME,
  );
  await Promise.all([
    rm(
      oldTools,
      {
        force: true,
        recursive: true,
      },
    ),
    rm(
      oldCommand,
      {
        force: true,
      },
    ),
  ],);
  /**
   Whether an earlier tools folder stood.
   */
  const hadTools = await pathStands(toolsFolder,);
  /**
   Whether an earlier remove command stood.
   */
  const hadCommand = await pathStands(commandPath,);
  if (hadTools) {
    await rename(
      toolsFolder,
      oldTools,
    );
  }
  if (hadCommand) {
    await rename(
      commandPath,
      oldCommand,
    );
  }
  try {
    await rename(
      stagingTools,
      toolsFolder,
    );
    await rename(
      stagingCommand,
      commandPath,
    );
    await assertInstalledTools(markerDir,);
  }
  catch (error: unknown) {
    await Promise.all([
      rm(
        toolsFolder,
        {
          force: true,
          recursive: true,
        },
      ),
      rm(
        commandPath,
        {
          force: true,
        },
      ),
    ],);
    if (hadTools) {
      await rename(
        oldTools,
        toolsFolder,
      );
    }
    if (hadCommand) {
      await rename(
        oldCommand,
        commandPath,
      );
    }
    throw error;
  }
  await Promise.all([
    rm(
      oldTools,
      {
        force: true,
        recursive: true,
      },
    ),
    rm(
      oldCommand,
      {
        force: true,
      },
    ),
  ],);
}

//endregion Installing the staged tools
