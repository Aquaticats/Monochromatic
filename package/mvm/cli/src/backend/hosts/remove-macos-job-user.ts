/**
 Removes a macOS job user this script made: its group, its key folder, its
 home and work folder and its creation marker, and nothing else. A name with no
 matching marker is refused.

 Runs on the Mac as root (`sudo node remove-macos-job-user.ts <name>`).

 @module
 */

import {
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  DEFAULT_MARKER_DIR,
  defaultRunner,
  JOB_USER_NAME_PATTERN,
  type CommandRunner,
  type JobUserMarker,
} from './create-macos-job-user.ts';

//region Types

/**
 What removing a job user needs; tests replace the runner and marker folder.
 */
export type RemoveJobUserOptions = {
  readonly name: string;
  readonly markerDir?: string;
  readonly run?: CommandRunner;
  readonly log?: (line: string) => void;
};

//endregion Types

//region Ending processes

/**
 Ends every process of the job user: `pkill -U <uid>` also reaches daemons
 and processes that left their session, where `launchctl bootout user/<uid>`
 did not.

 @param options - user's numeric id and optional stand-in runner

 @returns nothing

 @throws Error when `pkill` exits with a status other than 0 or 1
 */
export async function endMacosJobUserProcesses({
  run = defaultRunner,
  uid,
}: {
  readonly uid: number;
  readonly run?: CommandRunner;
},): Promise<void> {
  const answer = await run('pkill', ['-U', String(uid,),],);
  if ((answer.code !== 0) && (answer.code !== 1)) {
    throw new Error(`pkill -U ${String(uid,)} failed with status ${String(answer.code,)}: ${answer.stderr.trim()}`,);
  }
}

//endregion Ending processes

//region Removing

/**
 Ends a job's processes and removes the job's folder, leaving sibling folders
 alone.

 @param options - the job user's numeric id, the job's folder and a stand-in runner

 @returns nothing

 @throws Error when ending the user's processes fails
 */
export async function endMacosJobAndRemoveFolder({
  folder,
  run = defaultRunner,
  uid,
}: {
  readonly folder: string;
  readonly uid: number;
  readonly run?: CommandRunner;
},): Promise<void> {
  await endMacosJobUserProcesses({ run, uid, },);
  await rm(folder, { force: true, recursive: true, },);
}

/**
 Removes the job user only when a creation marker of this script proves it made
 that user.

 @param options - user name, marker folder and stand-ins

 @returns nothing

 @throws Error when the name is invalid, no marker stands, the marker does not
 match the user, or a step fails
 */
export async function removeMacosJobUser({
  log = (line: string,) => {
    process.stdout.write(`${line}\n`,);
  },
  markerDir = DEFAULT_MARKER_DIR,
  name,
  run = defaultRunner,
}: RemoveJobUserOptions,): Promise<void> {
  if (!JOB_USER_NAME_PATTERN.test(name,)) {
    throw new Error(`refusing user name ${JSON.stringify(name,)}: use a lower-case letter then lower-case letters or digits`,);
  }
  const markerPath = join(markerDir, `${name}.json`,);
  let marker: JobUserMarker;
  try {
    marker = JSON.parse(await readFile(markerPath, 'utf8',),) as JobUserMarker;
  }
  catch {
    throw new Error(`refusing ${name}: no creation marker stands at ${markerPath}, so this script did not make that user; if an earlier create was interrupted, delete the leftover user with sysadminctl -deleteUser ${name} and any leftover group with dseditgroup -o delete ${name}, then run the create again`,);
  }
  const userRead = await run('dscl', ['/Local/Default', '-read', `/Users/${name}`,],);
  const uidMatch = /UniqueID:\s*(\d+)/u.exec(userRead.stdout,);
  if ((marker.name !== name) || (userRead.code !== 0) || (uidMatch === null)
    || (Number(uidMatch[1],) !== marker.uid)) {
    throw new Error(`refusing ${name}: the creation marker does not match the user record`,);
  }

  const accessSsh = await run('dscl', ['/Local/Default', '-read', '/Groups/com.apple.access_ssh',],);
  if (accessSsh.code === 0) {
    const member = await run('dseditgroup', ['-o', 'checkmember', '-m', name, 'com.apple.access_ssh',],);
    if (member.code === 0) {
      const answer = await run('dseditgroup', ['-o', 'edit', '-d', name, '-t', 'user', 'com.apple.access_ssh',],);
      if (answer.code !== 0) {
        throw new Error(`remove ${name} from com.apple.access_ssh failed with status ${String(answer.code,)}: ${answer.stderr.trim()}`,);
      }
      log(`step: remove ${name} from com.apple.access_ssh`,);
    }
  }

  log(`step: delete user ${name}`,);
  const deleted = await run('sysadminctl', ['-deleteUser', name,],);
  if (deleted.code !== 0) {
    throw new Error(`delete user ${name} failed with status ${String(deleted.code,)}: ${deleted.stderr.trim()}`,);
  }

  const groupRead = await run('dscl', ['/Local/Default', '-read', `/Groups/${name}`,],);
  if (groupRead.code === 0) {
    log(`step: delete group ${name}`,);
    const deletedGroup = await run('dseditgroup', ['-o', 'delete', name,],);
    if (deletedGroup.code !== 0) {
      throw new Error(`delete group ${name} failed with status ${String(deletedGroup.code,)}: ${deletedGroup.stderr.trim()}`,);
    }
  }
  else {
    log(`step: group ${name} is already absent`,);
  }

  log(`step: remove folder ${marker.base}`,);
  await endMacosJobAndRemoveFolder({ folder: marker.base, run, uid: marker.uid, },);

  log(`step: remove creation marker ${markerPath}`,);
  await rm(markerPath, { force: true, },);
}

//endregion Removing

//region Command line

/**
 Runs the script from its command line: `<name>`.

 @param args - command-line words after the program name
 */
async function main(args: readonly string[],): Promise<void> {
  const [name,] = args;
  if (name === undefined) {
    throw new Error('usage: remove-macos-job-user.ts <name>',);
  }
  await removeMacosJobUser({ name, },);
}

if (import.meta.url === `file://${process.argv[1] ?? ''}`) {
  main(process.argv.slice(2,),).catch((error: unknown,) => {
    const message = (error instanceof Error) ? error.message : String(error,);
    process.stderr.write(`${message}\n`,);
    process.exitCode = 1;
  },);
}

//endregion Command line
