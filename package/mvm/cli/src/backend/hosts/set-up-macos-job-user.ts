/**
 Sets up the Mac for jobs in one run as root: installs the Node it was started
 with, the scripts that remove the job user and the remove command below the
 marker folder, creates the job user, and checks each part afterwards.

 @module
 */

import {
  access,
  chmod,
  copyFile,
  mkdir,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createMacosJobUser,
} from './create-macos-job-user.ts';
import {
  deleteJobUserGroup,
  deleteJobUserRecord,
  removeSshSignInGroup,
} from './delete-macos-job-user-account.ts';
import {
  posixQuote,
} from './host-files.ts';
import {
  attributeNumber,
  type DirectoryRecordWait,
} from './macos-job-user-directory-record.ts';
import {
  assertJobUserName,
  DEFAULT_JOB_USER_ROOT,
  DEFAULT_MARKER_DIR,
  jobUserMarkerPath,
  readJobUserMarker,
} from './macos-job-user-marker.ts';
import {
  jobUserSandboxProfile,
} from './macos-job-user-sandbox-profile.ts';
import {
  JOB_USER_REMOVAL_SCRIPT_NAMES,
  jobUserInstalledNode,
  jobUserRemoveCommandPath,
  jobUserToolsFolder,
} from './macos-job-user-tools.ts';
import {
  jobUserFolders,
} from './make-macos-job-user-folders.ts';
import {
  defaultRunner,
  requireOk,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Types

/**
 What setting up the Mac needs; tests replace the runner, paths and source
 folder.
 */
export type SetUpJobUserOptions = {
  /**
   User name to create and check.
   */
  readonly name: string;
  /**
   Root folder every job user's folder lies under, absent for the default.
   */
  readonly root?: string;
  /**
   Folder holding one marker per user and the installed tools, absent for the
   default.
   */
  readonly markerDir?: string;
  /**
   Stand-in for running a program, absent for the real runner.
   */
  readonly run?: CommandRunner;
  /**
   Receives progress lines, absent for standard output.
   */
  readonly log?: (line: string,) => void;
  /**
   Wait settings of a fresh directory record, absent for the defaults.
   */
  readonly recordWait?: DirectoryRecordWait;
  /**
   Node binary to install, absent for the running Node.
   */
  readonly nodePath?: string;
  /**
   Folder holding the removal scripts to install, absent for this file's
   folder.
   */
  readonly scriptDir?: string;
};

//endregion Types

//region Constants

/**
 Root's user and group ids as one owner argument.
 */
const ROOT_IDS = '0:0';

/**
 Mode of the marker folder, which others may pass through without listing.
 */
const MARKER_DIR_MODE = 0o711;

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
 Mode of the job user's base folder on the big disk.
 */
const BASE_FOLDER_MODE = 0o755;

/**
 Mode of the job user's home, work and SSH folders.
 */
const PRIVATE_FOLDER_MODE = 0o700;

/**
 Mode of the job user's internal folder below the marker folder.
 */
const INTERNAL_FOLDER_MODE = 0o711;

/**
 Mode of the job user's sandbox profile.
 */
const PROFILE_MODE = 0o644;

/**
 Mode of the job user's private key, authorized keys file and marker.
 */
const PRIVATE_FILE_MODE = 0o600;

/**
 Staging name of the new tools folder beside the marker folder's contents.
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

/**
 Name of the installed remove script inside the tools folder.
 */
const INSTALLED_REMOVE_SCRIPT = 'remove-the-job-user.ts';

//endregion Constants

//region Helpers

/**
 Writes one progress line to standard output.

 @param line - progress line to write

 @example
 ```ts
 writeStdoutLine('ok: user jobuser');
 ```
 */
function writeStdoutLine(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Whether a path stands on the filesystem.

 @param path - path to test

 @returns whether the path can be reached

 @example
 ```ts
 await pathStands('/var/db/macos-job-users');
 ```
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
 Whether a path is a directory with the given permission bits.

 @param path - path to test

 @param mode - expected permission bits

 @returns whether the directory stands with those bits

 @example
 ```ts
 await directoryHasMode('/var/db/macos-job-users', 0o711);
 ```
 */
async function directoryHasMode(
  path: string,
  mode: number,
): Promise<boolean> {
  try {
    const info = await stat(path,);
    return info.isDirectory() && ((info.mode & 0o777) === mode);
  }
  catch (error: unknown) {
    return false;
  }
}

/**
 Removes any staging tools folder and command a failed setup left.

 @param markerDir - folder holding the marker folder's contents

 @example
 ```ts
 await removeStaging('/var/db/macos-job-users');
 ```
 */
async function removeStaging(markerDir: string,): Promise<void> {
  await rm(
    join(
      markerDir,
      STAGING_TOOLS_NAME,
    ),
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    join(
      markerDir,
      STAGING_COMMAND_NAME,
    ),
    { force: true, },
  );
}

/**
 Stages the installed Node, removal scripts and remove command with root
 ownership beside the final paths without touching an earlier attempt's files.

 @param markerDir - folder holding the marker folder's contents

 @param name - user name the installed remove command removes

 @param nodePath - Node binary to install

 @param run - stand-in for running a program

 @param scriptDir - folder holding the removal scripts

 @throws Error when a copy or ownership step fails

 @example
 ```ts
 await stageRemovalTools({ markerDir, name: 'jobuser', nodePath, run, scriptDir });
 ```
 */
async function stageRemovalTools({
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
  const stagingTools = join(
    markerDir,
    STAGING_TOOLS_NAME,
  );
  const stagingCommand = join(
    markerDir,
    STAGING_COMMAND_NAME,
  );
  await mkdir(
    stagingTools,
    { recursive: true, },
  );
  const stagedNode = join(
    stagingTools,
    'node',
  );
  await copyFile(
    nodePath,
    stagedNode,
  );
  for (const script of JOB_USER_REMOVAL_SCRIPT_NAMES) {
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
  }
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
  for (const script of JOB_USER_REMOVAL_SCRIPT_NAMES) {
    await chmod(
      join(
        stagingTools,
        script,
      ),
      TOOLS_SCRIPT_MODE,
    );
  }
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

/**
 Replaces earlier tools and remove command with the staged ones, putting the
 earlier files back when the replacement fails.

 @param markerDir - folder holding the marker folder's contents

 @throws Error when a rename fails

 @example
 ```ts
 await installStagedTools('/var/db/macos-job-users');
 ```
 */
async function installStagedTools(markerDir: string,): Promise<void> {
  const toolsFolder = jobUserToolsFolder(markerDir,);
  const commandPath = jobUserRemoveCommandPath(markerDir,);
  const stagingTools = join(
    markerDir,
    STAGING_TOOLS_NAME,
  );
  const stagingCommand = join(
    markerDir,
    STAGING_COMMAND_NAME,
  );
  const oldTools = join(
    markerDir,
    OLD_TOOLS_NAME,
  );
  const oldCommand = join(
    markerDir,
    OLD_COMMAND_NAME,
  );
  await rm(
    oldTools,
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    oldCommand,
    { force: true, },
  );
  const hadTools = await pathStands(toolsFolder,);
  const hadCommand = await pathStands(commandPath,);
  if (hadTools)
    await rename(toolsFolder, oldTools,);
  if (hadCommand)
    await rename(commandPath, oldCommand,);
  try {
    await rename(stagingTools, toolsFolder,);
    await rename(stagingCommand, commandPath,);
  }
  catch (error: unknown) {
    await rm(
      toolsFolder,
      {
        force: true,
        recursive: true,
      },
    );
    await rm(
      commandPath,
      { force: true, },
    );
    if (hadTools)
      await rename(oldTools, toolsFolder,);
    if (hadCommand)
      await rename(oldCommand, commandPath,);
    throw error;
  }
  await rm(
    oldTools,
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    oldCommand,
    { force: true, },
  );
}

/**
 Throws when an installed Node, removal script or remove command is not at its
 final path.

 @param markerDir - folder holding the marker folder's contents

 @throws Error naming the missing path

 @example
 ```ts
 await assertInstalledTools('/var/db/macos-job-users');
 ```
 */
async function assertInstalledTools(markerDir: string,): Promise<void> {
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
  for (const path of paths) {
    if (!(await pathStands(path,)))
      throw new Error(`installed file ${path} is missing`,);
  }
}

/**
 Takes back the user, group, folders and marker of a setup whose check failed.

 @param log - receives progress lines

 @param markerDir - folder holding the marker folder's contents

 @param name - user name

 @param root - root folder the job user's folder lies under

 @param run - stand-in for running a program

 @example
 ```ts
 await takeBackJobUser({ log, markerDir, name, root, run });
 ```
 */
async function takeBackJobUser({
  log,
  markerDir,
  name,
  root,
  run,
}: {
  readonly log: (line: string,) => void;
  readonly markerDir: string;
  readonly name: string;
  readonly root: string;
  readonly run: CommandRunner;
},): Promise<void> {
  const existing = await readJobUserMarker({
    markerDir,
    name,
  },);
  const usedRoot = (existing.kind === 'found') ? existing.marker.root : root;
  const folders = jobUserFolders({
    markerDir,
    name,
    root: usedRoot,
  },);
  await removeSshSignInGroup({
    name,
    run,
  },);
  await deleteJobUserRecord({
    name,
    run,
  },);
  await deleteJobUserGroup({
    name,
    run,
  },);
  await rm(
    folders.base,
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    folders.internalFolder,
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    jobUserMarkerPath({
      markerDir,
      name,
    },),
    { force: true, },
  );
  log(`take back: user ${name}, group ${name}, folders and marker`,);
}

//endregion Helpers

//region Setting up the job user

/**
 Installs the removal tools, creates the job user and checks every part.

 @param options - what to set up and the stand-ins

 @throws Error when the name is invalid, a step fails, or a check finds a
 part missing

 @example
 ```ts
 await setUpMacosJobUser({ name: 'jobuser' });
 ```
 */
export async function setUpMacosJobUser({
  log = writeStdoutLine,
  markerDir = DEFAULT_MARKER_DIR,
  name,
  nodePath = process.execPath,
  recordWait,
  root = DEFAULT_JOB_USER_ROOT,
  run = defaultRunner,
  scriptDir = import.meta.dirname,
}: SetUpJobUserOptions,): Promise<void> {
  assertJobUserName(name,);
  const markerDirStood = await pathStands(markerDir,);
  await mkdir(
    markerDir,
    { recursive: true, },
  );
  await chmod(
    markerDir,
    MARKER_DIR_MODE,
  );
  requireOk({
    answer: await run({
      args: [
        ROOT_IDS,
        markerDir,
      ],
      command: 'chown',
    },),
    what: 'own marker folder',
  },);
  let created = false;
  let toolsInstalled = false;
  try {
    await stageRemovalTools({
      markerDir,
      name,
      nodePath,
      run,
      scriptDir,
    },);
    await createMacosJobUser({
      log,
      markerDir,
      name,
      ...(recordWait === undefined ? {} : { recordWait, }),
      root,
      run,
    },);
    created = true;
    await verifyMacosJobUser({
      log,
      markerDir,
      name,
      root,
      run,
    },);
    await installStagedTools(markerDir,);
    toolsInstalled = true;
    await assertInstalledTools(markerDir,);
  }
  catch (error: unknown) {
    if (created) {
      await takeBackJobUser({
        log,
        markerDir,
        name,
        root,
        run,
      },);
    }
    if (toolsInstalled) {
      await rm(
        jobUserToolsFolder(markerDir,),
        {
          force: true,
          recursive: true,
        },
      );
      await rm(
        jobUserRemoveCommandPath(markerDir,),
        { force: true, },
      );
    }
    await removeStaging(markerDir,);
    if (!markerDirStood)
      await rm(
        markerDir,
        {
          force: true,
          recursive: true,
        },
      );
    throw error;
  }
}

//endregion Setting up the job user

//region Checking the job user

/**
 Checks the job user, group, folders, profile, key and marker and logs one
 line for each.

 @param options - what to check and the stand-ins

 @throws Error when a check finds a part missing

 @example
 ```ts
 await verifyMacosJobUser({ name: 'jobuser' });
 ```
 */
export async function verifyMacosJobUser({
  log = writeStdoutLine,
  markerDir = DEFAULT_MARKER_DIR,
  name,
  root = DEFAULT_JOB_USER_ROOT,
  run = defaultRunner,
}: {
  readonly name: string;
  readonly root?: string;
  readonly markerDir?: string;
  readonly run?: CommandRunner;
  readonly log?: (line: string,) => void;
},): Promise<void> {
  assertJobUserName(name,);
  const markerPath = jobUserMarkerPath({
    markerDir,
    name,
  },);
  const existing = await readJobUserMarker({
    markerDir,
    name,
  },);
  const marker = (existing.kind === 'found') ? existing.marker : undefined;
  const folders = jobUserFolders({
    markerDir,
    name,
    root: (marker === undefined) ? root : marker.root,
  },);
  /**
   Parts of the setup the checks found missing.
   */
  const missing: string[] = [];
  /**
   Records one check's line and remembers a missing part.
   */
  function recordCheck({
    label,
    ok,
  }: {
    readonly label: string;
    readonly ok: boolean;
  },): void {
    log(`${ok ? 'ok' : 'missing'}: ${label}`,);
    if (!ok)
      missing.push(label,);
  }
  const userRead = await run({
    args: [
      '/Local/Default',
      '-read',
      `/Users/${name}`,
    ],
    command: 'dscl',
  },);
  const userId = attributeNumber({
    key: 'UniqueID',
    output: userRead.stdout,
  },);
  recordCheck({
    label: `user ${name}`,
    ok: (userRead.code === 0) && userId.found
      && ((marker === undefined) || (userId.value === marker.uid)),
  },);
  const groupRead = await run({
    args: [
      '/Local/Default',
      '-read',
      `/Groups/${name}`,
    ],
    command: 'dscl',
  },);
  const groupId = attributeNumber({
    key: 'PrimaryGroupID',
    output: groupRead.stdout,
  },);
  recordCheck({
    label: `group ${name}`,
    ok: (groupRead.code === 0) && groupId.found
      && ((marker === undefined) || (groupId.value === marker.gid)),
  },);
  /**
   Folders that must stand as directories with their modes.
   */
  const folderChecks: readonly (readonly [string, number])[] = [
    [
      markerDir,
      MARKER_DIR_MODE,
    ],
    [
      folders.base,
      BASE_FOLDER_MODE,
    ],
    [
      folders.home,
      PRIVATE_FOLDER_MODE,
    ],
    [
      folders.work,
      PRIVATE_FOLDER_MODE,
    ],
    [
      folders.internalFolder,
      INTERNAL_FOLDER_MODE,
    ],
    [
      folders.sshFolder,
      PRIVATE_FOLDER_MODE,
    ],
  ];
  let foldersOk = true;
  for (const [
    path,
    mode,
  ] of folderChecks) {
    if (!(await directoryHasMode(
      path,
      mode,
    )))
      foldersOk = false;
  }
  recordCheck({
    label: `folders ${folders.base} and ${folders.internalFolder}`,
    ok: foldersOk,
  },);
  let profileOk = false;
  try {
    const profileInfo = await stat(folders.profilePath,);
    const profileText = await readFile(folders.profilePath, 'utf8',);
    profileOk = profileInfo.isFile()
      && ((profileInfo.mode & 0o777) === PROFILE_MODE)
      && (profileText === jobUserSandboxProfile({
        base: folders.base,
        internalFolder: folders.internalFolder,
        sshFolder: folders.sshFolder,
      },));
  }
  catch (error: unknown) {
    profileOk = false;
  }
  recordCheck({
    label: `profile ${folders.profilePath}`,
    ok: profileOk,
  },);
  let keyOk = false;
  try {
    const keyInfo = await stat(folders.keyPath,);
    const publicKey = (await readFile(`${folders.keyPath}.pub`, 'utf8',))
      .trim();
    const authorizedInfo = await stat(folders.authorizedKeys,);
    const authorizedText = await readFile(folders.authorizedKeys, 'utf8',);
    keyOk = keyInfo.isFile()
      && ((keyInfo.mode & 0o777) === PRIVATE_FILE_MODE)
      && (publicKey !== '')
      && authorizedInfo.isFile()
      && ((authorizedInfo.mode & 0o777) === PRIVATE_FILE_MODE)
      && (authorizedText.trim() === publicKey);
  }
  catch (error: unknown) {
    keyOk = false;
  }
  recordCheck({
    label: `key ${folders.keyPath}`,
    ok: keyOk,
  },);
  let markerOk = false;
  if (marker !== undefined) {
    try {
      const markerInfo = await stat(markerPath,);
      markerOk = markerInfo.isFile()
        && ((markerInfo.mode & 0o777) === PRIVATE_FILE_MODE)
        && (marker.name === name)
        && (marker.base === folders.base)
        && (marker.root === root);
    }
    catch (error: unknown) {
      markerOk = false;
    }
  }
  recordCheck({
    label: `marker ${markerPath}`,
    ok: markerOk,
  },);
  if (missing.length > 0) {
    throw new Error(`verification of ${name} failed: missing ${missing.join(
      '; ',
    )}`,);
  }
}

//endregion Checking the job user

//region Command line

/**
 Runs the script from its command line: `<name>`.

 @param args - command-line words after the program name

 @throws Error when the user name is missing

 @example
 ```ts
 await main(['jobuser']);
 ```
 */
async function main(args: readonly string[],): Promise<void> {
  const [name,] = args;
  if (name === undefined) {
    throw new Error('usage: set-up-macos-job-user.ts <name>',);
  }
  await setUpMacosJobUser({ name, },);
}

if (import.meta.main) {
  try {
    await main(process.argv
      .slice(2,),);
  }
  catch (error: unknown) {
    if (Error.isError(error,)) {
      process.stderr
        .write(`${error.message}\n`,);
    }
    else {
      process.stderr
        .write(`${String(error,)}\n`,);
    }
    process.exitCode = 1;
  }
}

//endregion Command line
