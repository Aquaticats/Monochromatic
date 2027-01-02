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
import { dirname, join, } from 'node:path';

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
 Whether a path is the folder or lies below it.

 @param folder - folder to test against

 @param path - path from `lsof`

 @returns whether the path is inside the folder

 @example
 ```ts
 isBelowFolder({ folder: '/a/b', path: '/a/b/c' }); // true
 ```
 */
function isBelowFolder({
  folder,
  path,
}: {
  readonly folder: string;
  readonly path: string;
},): boolean {
  /**
   Prefix every path below the folder starts with.
   */
  const prefix = folder.endsWith('/',) ? folder : `${folder}/`;
  return (path === folder) || path.startsWith(prefix,);
}

/**
 Finds the processes of one job in its folder: any process of the user with
 its working folder or an open file below the folder, and their descendants.
 Also says whether another job of the user stands, any process with its
 working folder or an open file under a sibling folder.

 @param folder - the job's folder

 @param run - stand-in for running a program

 @param uid - the job user's numeric id

 @returns the job's process numbers and whether another job stands

 @throws Error when `ps` or `lsof` fails
 */
async function readJobProcesses({
  folder,
  run,
  uid,
}: {
  readonly folder: string;
  readonly run: CommandRunner;
  readonly uid: number;
},): Promise<{
  readonly otherJobStands: boolean;
  readonly pids: ReadonlySet<number>;
}> {
  /**
   Process table of the Mac.
   */
  const ps = await run(
    'ps',
    [
      '-axo',
      'pid=,ppid=,uid=',
    ],
  );
  if (ps.code !== 0) {
    /**
     Error text from `ps`.
     */
    const stderrText = ps.stderr.trim();
    throw new Error(`ps failed with status ${String(ps.code,)}: ${stderrText}`,);
  }
  /**
   Open files and working folders of the job user's processes.
   */
  const lsof = await run(
    'lsof',
    [
      '-a',
      '-u',
      String(uid,),
      '-Fn',
    ],
  );
  if ((lsof.code !== 0) && (lsof.code !== 1)) {
    /**
     Error text from `lsof`.
     */
    const stderrText = lsof.stderr.trim();
    throw new Error(`lsof failed with status ${String(lsof.code,)}: ${stderrText}`,);
  }
  /**
   Process numbers of the user by their parent's process number.
   */
  const children = new Map<number, number[]>();
  for (const line of ps.stdout.split('\n',)) {
    /**
     Non-empty fields of one `ps` row.
     */
    const fields = line.trim()
      .split(' ',)
      .filter(function nonEmpty(field: string,): boolean {
        return field !== '';
      },);
    /**
     Process number, parent process number and user id of the row.
     */
    const [pidField, ppidField, uidField,] = fields;
    if ((uidField === undefined) || (Number(uidField,) !== uid)) {
      continue;
    }
    /**
     Process number of the row.
     */
    const pid = Number(pidField,);
    /**
     Parent process number of the row.
     */
    const ppid = Number(ppidField,);
    if ((!Number.isInteger(pid,)) || (!Number.isInteger(ppid,))) {
      continue;
    }
    /**
     Children already listed for this parent.
     */
    const siblings = children.get(ppid,) ?? [];
    siblings.push(pid,);
    children.set(ppid, siblings,);
  }
  /**
   File and folder names of the user's processes by process number.
   */
  const namesByPid = new Map<number, string[]>();
  /**
   Lines of the `lsof` answer.
   */
  const lsofLines = lsof.stdout.split('\n',);
  for (let index = 0; index < lsofLines.length; index += 1) {
    /**
     Line read at this position.
     */
    const line = lsofLines[index] ?? '';
    if (!line.startsWith('p',)) {
      continue;
    }
    /**
     Process number the `p` line names.
     */
    const pid = Number(line.slice(1,),);
    if (!Number.isInteger(pid,)) {
      continue;
    }
    /**
     Names of this process's working folder and open files.
     */
    const names: string[] = [];
    while ((index + 1) < lsofLines.length) {
      /**
       Line after the one just read.
       */
      const nextLine = lsofLines[index + 1] ?? '';
      if (nextLine.startsWith('p',)) {
        break;
      }
      if (nextLine.startsWith('n',)) {
        names.push(nextLine.slice(1,),);
      }
      index += 1;
    }
    namesByPid.set(pid, names,);
  }
  /**
   Process numbers that work in the job folder or descend from one that does.
   */
  const pids = new Set<number>();
  for (const [pid, names,] of namesByPid) {
    if (names.some(function inJobFolder(name: string,): boolean {
      return isBelowFolder({
        folder,
        path: name,
      },);
    },)) {
      pids.add(pid,);
    }
  }
  /**
   Process numbers whose children are added next.
   */
  const pending = [...pids,];
  for (
    let index = 0;
    index < pending.length;
    index += 1
  ) {
    /**
     Process whose children are added now.
     */
    const parent = pending[index] ?? 0;
    for (const child of children.get(parent,) ?? []) {
      if (!pids.has(child,)) {
        pids.add(child,);
        pending.push(child,);
      }
    }
  }
  /**
   Folder holding the sibling job folders.
   */
  const parentFolder = dirname(folder,);
  /**
   Whether another job of the user has a process under a sibling folder.
   */
  const otherJobStands = [...namesByPid,].some(function entryIsAnotherJob(
    [pid, names,]: readonly [number, string[]],
  ): boolean {
    if (pids.has(pid,)) {
      return false;
    }
    return names.some(function nameIsSiblingJob(name: string,): boolean {
      return isBelowFolder({
        folder: parentFolder,
        path: name,
      },) && (!isBelowFolder({
        folder,
        path: name,
      },));
    },);
  },);
  return {
    otherJobStands,
    pids,
  };
}

/**
 Ends a job's processes and removes the job's folder, leaving sibling folders
 and another job of the same user running alone.

 @param folder - the job's folder

 @param run - stand-in for running a program

 @param uid - the job user's numeric id

 @throws Error when ending the job's processes fails

 @example
 ```ts
 await endMacosJobAndRemoveFolder({ folder: '/Volumes/MacData/job-users/ghjob/work/runner-one', uid: 502 });
 ```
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
  /**
   The job's process numbers and whether another job of the user stands.
   */
  const {
    otherJobStands,
    pids,
  } = await readJobProcesses({
    folder,
    run,
    uid,
  },);
  if (otherJobStands) {
    if (pids.size > 0) {
      /**
       The job's process numbers as text, sorted.
       */
      const numbers = [...pids,]
        .toSorted(function byNumber(
          left: number,
          right: number,
        ): number {
          return left - right;
        },)
        .map(String,);
      /**
       Answer of `kill`.
       */
      const answer = await run(
        'kill',
        [
          '-TERM',
          ...numbers,
        ],
      );
      if ((answer.code !== 0) && (answer.code !== 1)) {
        /**
         Error text from `kill`.
         */
        const stderrText = answer.stderr.trim();
        throw new Error(`kill -TERM ${numbers.join(' ',)} failed with status ${String(answer.code,)}: ${stderrText}`,);
      }
    }
  }
  else {
    await endMacosJobUserProcesses({
      run,
      uid,
    },);
  }
  await rm(
    folder,
    {
      force: true,
      recursive: true,
    },
  );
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

  await endMacosJobUserProcesses({
    run,
    uid: marker.uid,
  },);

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
  await rm(marker.base, { force: true, recursive: true, },);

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
