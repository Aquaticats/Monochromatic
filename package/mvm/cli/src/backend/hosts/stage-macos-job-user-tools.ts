/**
 Stages the installed Node, removal scripts and remove command with root
 ownership beside the final paths, then replaces an earlier attempt's files
 while keeping the earlier files for a failed setup.

 @module
 */

import {
  access,
  chmod,
  copyFile,
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  posixQuote,
} from './host-files.ts';
import {
  JOB_USER_REMOVAL_SCRIPT_NAMES,
  jobUserInstalledNode,
  jobUserToolsFolder,
} from './macos-job-user-tools.ts';
import {
  requireOk,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Constants

/**
 Root's user and group ids as one owner argument.
 */
const ROOT_IDS = '0:0';

/**
 Mode of the folder holding the installed Node and removal scripts.
 */
const TOOLS_FOLDER_MODE = 0o700;

/**
 Mode of the installed Node binary and remove command.
 */
const TOOLS_EXECUTABLE_MODE = 0o700;

/**
 Mode of an installed removal script.
 */
const TOOLS_SCRIPT_MODE = 0o600;

/**
 Staging name of the new tools folder.
 */
const STAGING_TOOLS_NAME = '.tools.new';

/**
 Staging name of the new remove command.
 */
const STAGING_COMMAND_NAME = 'remove-the-job-user.new';

/**
 Name of the installed remove script inside the tools folder.
 */
const INSTALLED_REMOVE_SCRIPT = 'remove-the-job-user.ts';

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

//endregion Helpers

//region Staging the tools

/**
 Removes any staging tools folder and command a failed setup left.

 @param markerDir - folder holding the marker folder's contents

 @example
 ```ts
 await removeStaging('/var/db/macos-job-users');
 ```
 */
export async function removeStaging(markerDir: string,): Promise<void> {
  /**
   Staging tools folder path.
   */
  const stagingTools = join(
    markerDir,
    STAGING_TOOLS_NAME,
  );
  /**
   Staging command path.
   */
  const stagingCommand = join(
    markerDir,
    STAGING_COMMAND_NAME,
  );
  await Promise.all([
    rm(
      stagingTools,
      {
        force: true,
        recursive: true,
      },
    ),
    rm(
      stagingCommand,
      { force: true, },
    ),
  ],);
}

/**
 Stages the installed Node, removal scripts and remove command beside the
 final paths.

 @param markerDir - folder holding the marker folder's contents

 @param name - user name the installed remove command removes

 @param nodePath - Node binary to install

 @param run - stand-in for running a program

 @param scriptDir - folder holding the removal scripts

 @example
 ```ts
 await stageRemovalTools({ markerDir, name: 'jobuser', nodePath, run, scriptDir });
 ```
 */
export async function stageRemovalTools({
  markerDir,
  name,
  nodePath,
  run,
  scriptDir,
}: {
  readonly markerDir: string;
  readonly name: string;
  readonly nodePath: string;
  readonly run: CommandRunner;
  readonly scriptDir: string;
},): Promise<void> {
  await removeStaging(markerDir,);
  /**
   Staging tools folder path.
   */
  const stagingTools = join(
    markerDir,
    STAGING_TOOLS_NAME,
  );
  /**
   Staging command path.
   */
  const stagingCommand = join(
    markerDir,
    STAGING_COMMAND_NAME,
  );
  /**
   Installed Node path inside the staging folder.
   */
  const stagedNode = join(
    stagingTools,
    'node',
  );
  await mkdir(
    stagingTools,
    { recursive: true, },
  );
  await copyFile(
    nodePath,
    stagedNode,
  );
  await Promise.all(
    JOB_USER_REMOVAL_SCRIPT_NAMES.map(async function copyScript(script,) {
      await copyFile(
        join(
          scriptDir,
          script,
        ),
        join(
          stagingTools,
          script,
        ),
      );
    },),
  );
  /**
   Shell wrapper of the installed remove command.
   */
  const command = [
    '#!/bin/sh',
    `exec ${posixQuote(jobUserInstalledNode(markerDir,),)} ${posixQuote(join(
      jobUserToolsFolder(markerDir,),
      INSTALLED_REMOVE_SCRIPT,
    ),)} ${posixQuote(name,)} ${posixQuote(markerDir,)}`,
    '',
  ].join('\n',);
  await writeFile(
    stagingCommand,
    command,
    { mode: TOOLS_EXECUTABLE_MODE, },
  );
  await chmod(
    stagingTools,
    TOOLS_FOLDER_MODE,
  );
  await chmod(
    stagedNode,
    TOOLS_EXECUTABLE_MODE,
  );
  await Promise.all(
    JOB_USER_REMOVAL_SCRIPT_NAMES.map(async function chmodScript(script,) {
      await chmod(
        join(
          stagingTools,
          script,
        ),
        TOOLS_SCRIPT_MODE,
      );
    },),
  );
  await chmod(
    stagingCommand,
    TOOLS_EXECUTABLE_MODE,
  );
  requireOk({
    answer: await run({
      args: [
        '-R',
        ROOT_IDS,
        stagingTools,
      ],
      command: 'chown',
    },),
    what: 'own removal tools',
  },);
  requireOk({
    answer: await run({
      args: [
        ROOT_IDS,
        stagingCommand,
      ],
      command: 'chown',
    },),
    what: 'own remove command',
  },);
}

//endregion Staging the tools
