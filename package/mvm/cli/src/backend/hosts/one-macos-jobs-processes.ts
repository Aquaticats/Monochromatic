/**
 Finds the processes of one macOS job: every process of the job user whose
 working folder or open files lie below that job's folder, and their
 descendants, and says whether a sibling job of the same user stands.

 @module
 */

import { dirname, } from 'node:path';

import {
  commandFailure,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Types

/**
 What reading one job's processes answered.
 */
export type JobFolderProcesses = {
  /**
   Whether another job of the user has a process under a sibling folder.
   */
  readonly otherJobStands: boolean;
  /**
   Process numbers of the job's processes.
   */
  readonly pids: ReadonlySet<number>;
};

//endregion Types

//region Path membership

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

//endregion Path membership

//region Reading the process table

/**
 Groups the user's processes by their parent's process number.

 @param output - `ps -axo pid=,ppid=,uid=` text

 @param uid - the job user's numeric id

 @returns process numbers by their parent's process number

 @example
 ```ts
 childrenByParent({ output: '100 1 502\n101 100 502\n', uid: 502 });
 ```
 */
function childrenByParent({
  output,
  uid,
}: {
  readonly output: string;
  readonly uid: number;
},): Map<number, number[]> {
  /**
   Process numbers of the user by their parent's process number.
   */
  const children = new Map<number, number[]>();
  /**
   Lines of the `ps` answer.
   */
  const lines = output.split('\n',);
  for (const line of lines) {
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
    const [
      pidField,
      ppidField,
      uidField,
    ] = fields;
    if ((uidField === undefined) || (Number(uidField,) !== uid))
      continue;
    /**
     Process number of the row.
     */
    const pid = Number(pidField,);
    /**
     Parent process number of the row.
     */
    const ppid = Number(ppidField,);
    if ((!Number.isInteger(pid,)) || (!Number.isInteger(ppid,)))
      continue;
    /**
     Children already listed for this parent.
     */
    const siblings = children.get(ppid,) ?? [];
    siblings.push(pid,);
    children.set(
      ppid,
      siblings,
    );
  }
  return children;
}

/**
 Groups the working folders and open files `lsof` printed by process number.

 @param output - `lsof -a -u <uid> -Fn` text

 @returns names of each process's working folder and open files

 @example
 ```ts
 namesByProcess('p100\nfcwd\nn/a/b\n');
 ```
 */
function namesByProcess(output: string,): Map<number, string[]> {
  /**
   Lines of the `lsof` answer.
   */
  const lines = output.split('\n',);
  /**
   File and folder names of the user's processes by process number.
   */
  const namesByPid = new Map<number, string[]>();
  for (
    let index = 0;
    index < lines.length;
    index += 1
  ) {
    /**
     Line read at this position.
     */
    const line = lines[index] ?? '';
    if (!line.startsWith('p',))
      continue;
    /**
     Process number the `p` line names.
     */
    const pid = Number(line.slice(1,),);
    if (!Number.isInteger(pid,))
      continue;
    /**
     Names of this process's working folder and open files.
     */
    const names: string[] = [];
    for (
      let inner = index + 1;
      inner < lines.length;
      inner += 1
    ) {
      /**
       Line after the one just read.
       */
      const nextLine = lines[inner] ?? '';
      if (nextLine.startsWith('p',))
        break;
      if (nextLine.startsWith('n',))
        names.push(nextLine.slice(1,),);
      index = inner;
    }
    namesByPid.set(
      pid,
      names,
    );
  }
  return namesByPid;
}

//endregion Reading the process table

//region Reading one job's processes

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

 @example
 ```ts
 await readJobProcesses({ folder: '/Volumes/MacData/job-users/ghjob/work/runner-one', run, uid: 502 });
 ```
 */
export async function readJobProcesses({
  folder,
  run,
  uid,
}: {
  readonly folder: string;
  readonly run: CommandRunner;
  readonly uid: number;
},): Promise<JobFolderProcesses> {
  /**
   Process table of the Mac.
   */
  const ps = await run({
    args: [
      '-axo',
      'pid=,ppid=,uid=',
    ],
    command: 'ps',
  },);
  if (ps.code !== 0) {
    throw commandFailure({
      answer: ps,
      what: 'ps',
    },);
  }
  /**
   Open files and working folders of the job user's processes.
   */
  const lsof = await run({
    args: [
      '-a',
      '-u',
      String(uid,),
      '-Fn',
    ],
    command: 'lsof',
  },);
  if ((lsof.code !== 0) && (lsof.code !== 1)) {
    throw commandFailure({
      answer: lsof,
      what: 'lsof',
    },);
  }
  /**
   Process numbers of the user by their parent's process number.
   */
  const children = childrenByParent({
    output: ps.stdout,
    uid,
  },);
  /**
   File and folder names of the user's processes by process number.
   */
  const namesByPid = namesByProcess(lsof.stdout,);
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
  for (const parent of pending) {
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
    [
      pid,
      names,
    ]: readonly [
      number,
      readonly string[],
    ],
  ): boolean {
    if (pids.has(pid,))
      return false;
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

//endregion Reading one job's processes
