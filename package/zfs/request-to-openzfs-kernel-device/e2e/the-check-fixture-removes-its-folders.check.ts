// Holds that the check-folder fixture removes the folders of green runs and keeps the folders a reader needs.
//
// What:  runs the fixture in child processes against a temporary target of this check's own, green and red, with a
//        folder named in `CHECK_HOME`, with old folders of dead and living processes, a young folder, another name, a
//        link, a read-only folder inside the tree, and a removal that cannot finish.
// Why:   every check that hands its subject a home makes a folder under `target/`; without removal the folders of
//        earlier runs accumulate and every worktree walks and copies them. A red run must keep its folder because
//        somebody reads it, and a folder a run named in `CHECK_HOME` belongs to that run.
//
// Usage: node e2e/the-check-fixture-removes-its-folders.check.ts

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  lstat,
  lutimes,
  mkdir,
  mkdtemp,
  readdir,
  symlink,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';

//region Constants

/**
 The subject named by a claim failure.
 */
const SUBJECT = 'the check-folder fixture';

/**
 The age one day has in milliseconds.
 */
const ONE_DAY_MILLISECONDS = 24 * 60 * 60 * 1_000;

/**
 The age a stale control folder is given, well past one day.
 */
const STALE_AGE_MILLISECONDS = 2 * ONE_DAY_MILLISECONDS;

/**
 The mode a sealed folder has, without its owner's write permission.
 */
const SEALED_FOLDER_MODE = 0o555;

/**
 The mode a folder is given back to remove the check's own scratch tree.
 */
const WRITABLE_FOLDER_MODE = 0o755;

/**
 The fixture module a child probe imports, by its absolute URL.
 */
const FIXTURE_URL = new URL('./fixture.the-home-a-check-writes-under.ts', import.meta.url,).href;

/**
 The child probe that calls the fixture, writes one marker, and ends with the status its run names.
 */
const PROBE_PROGRAM = `
import { chmod, mkdir, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { useTheHomeACheckWritesUnder } from ${JSON.stringify(FIXTURE_URL,)};

const name = process.env['PROBE_NAME'] ?? 'probe';
const target = process.env['PROBE_TARGET'] ?? '';
const folders = await useTheHomeACheckWritesUnder({
  name,
  ...(target === '' ? {} : { targetFolder: target }),
});
await writeFile(join(folders.folder, 'marker.txt'), 'written by the probe');
if (process.env['PROBE_SEALED'] === 'yes') {
  const sealed = join(folders.folder, 'nest', 'sealed');
  await mkdir(sealed, { recursive: true });
  await writeFile(join(sealed, 'inside.txt'), 'sealed');
  await chmod(sealed, 0o555);
}
if (process.env['PROBE_SEAL_PARENT'] === 'yes') {
  await chmod(dirname(folders.folder), 0o555);
}
console.log(folders.folder);
process.exitCode = Number(process.env['PROBE_EXIT'] ?? '0');
`;

//endregion Constants

//region Reading paths and process answers

/**
 Whether a path is there, without following a link.

 @param path - the path to look at

 @returns whether an entry holds that path

 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await lstat(path,);
    return true;
  }
  catch (caught) {
    if (Error.isError(caught,) && ('code' in caught) && (caught.code === 'ENOENT'))
      return false;
    throw caught;
  }
}

/**
 The names a folder holds, sorted, and none when the folder is not there.

 @param path - the folder to read

 @returns the entry names the folder holds

 */
async function namesIn(path: string,): Promise<readonly string[]> {
  try {
    return (await readdir(path,)).toSorted();
  }
  catch (caught) {
    if (Error.isError(caught,) && ('code' in caught) && (caught.code === 'ENOENT'))
      return [];
    throw caught;
  }
}

/**
 A process number whose process has already ended.

 @returns the process number of a child this check waited to close

 */
async function aPidThatHasEnded(): Promise<number> {
  const child = spawn(
    process.execPath,
    ['--eval', 'process.exitCode = 0',],
    { stdio: 'ignore', },
  );
  const pid = child.pid;
  await once(
    child,
    'close',
  );
  if (pid === undefined)
    throw new Error('a child probe had no process number',);
  return pid;
}

/**
 Make one folder holding a marker, with an old time when the control asks for one.

 @param path - the folder to make

 @param old - whether its modification time is past one day

 */
async function makeControlFolder({
  path,
  old,
}: {
  readonly path: string;
  readonly old: boolean;
},): Promise<void> {
  await mkdir(
    path,
    { recursive: true, },
  );
  await writeFile(
    join(
      path,
      'marker.txt',
    ),
    'kept',
  );
  if (old) {
    const when = new Date(Date.now() - STALE_AGE_MILLISECONDS,);
    await utimes(
      path,
      when,
      when,
    );
  }
}

//endregion Reading paths and process answers

//region Running one probe

/**
 What one child probe answered.

 */
type ProbeRun = {
  /**
   The status the child ended with, or -1 when no number came.
   */
  readonly status: number;
  /**
   The folder the fixture made or adopted, as the child printed it.
   */
  readonly folder: string;
  /**
   What the child printed on its error stream.
   */
  readonly stderr: string;
};

/**
 Run the fixture once in a child process against one temporary target.

 @param target - the temporary target this probe is given

 @param name - the name the fixture names its folder with

 @param checkHome - the folder `CHECK_HOME` names, or empty text for none

 @param exitStatus - the status the child ends with

 @param sealed - whether the child leaves a read-only folder inside its tree

 @param sealParent - whether the child removes its parent's write permission before it ends

 @returns the status, the printed folder and the error stream

 */
async function runProbe({
  target,
  name = 'probe',
  checkHome = '',
  exitStatus = 0,
  sealed = false,
  sealParent = false,
}: {
  readonly target: string;
  readonly name?: string;
  readonly checkHome?: string;
  readonly exitStatus?: number;
  readonly sealed?: boolean;
  readonly sealParent?: boolean;
},): Promise<ProbeRun> {
  const child = spawn(
    process.execPath,
    [
      '--input-type=module-typescript',
      '--eval',
      PROBE_PROGRAM,
    ],
    {
      env: {
        ...process.env,
        CHECK_HOME: checkHome,
        PROBE_EXIT: String(exitStatus,),
        PROBE_NAME: name,
        PROBE_SEAL_PARENT: sealParent ? 'yes' : 'no',
        PROBE_SEALED: sealed ? 'yes' : 'no',
        PROBE_TARGET: target,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  const [
    closed,
    stdout,
    stderr,
  ] = await Promise.all([
    once(
      child,
      'close',
    ),
    text(child.stdout,),
    text(child.stderr,),
  ],);
  const status = (typeof closed[0]) === 'number'
    ? closed[0]
    : -1;
  return {
    status,
    folder: stdout.trim()
      .split('\n',)
      .at(-1,)
      ?? '',
    stderr,
  };
}

//endregion Running one probe

//region The controls

/**
 The check's own home and temporary target, made before any control runs.
 */
const home = await useTheHomeACheckWritesUnder({ name: 'the-check-fixture-removes-its-folders', },);

/**
 The root of the temporary targets this check gives its probes.
 */
const TEMPORARY_TARGETS = join(
  home.temporary,
  'temporary-targets',
);
await mkdir(
  TEMPORARY_TARGETS,
  { recursive: true, },
);

/**
 Make one temporary target of this check's own for one control.

 @returns the temporary target's path

 */
async function makeTemporaryTarget(): Promise<string> {
  return await mkdtemp(join(
    TEMPORARY_TARGETS,
    'target-',
  ),);
}

{
  const target = await makeTemporaryTarget();
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'a green run leaves no folder behind in its temporary target',
    holds: (run.status === 0)
      && (run.folder !== '')
      && !(await pathExists(run.folder,))
      && ((await namesIn(join(
        target,
        'check-homes',
      ),)).length === 0),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const run = await runProbe({
    target,
    exitStatus: 1,
  },);
  hold({
    claim: 'a red run keeps its folder and what it wrote',
    holds: (run.status === 1)
      && (await pathExists(run.folder,))
      && (await pathExists(join(
        run.folder,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const named = join(
    target,
    'named-home',
  );
  const run = await runProbe({
    target,
    checkHome: named,
    exitStatus: 0,
  },);
  hold({
    claim: 'a folder a run named in CHECK_HOME stays after a green run',
    holds: (run.status === 0)
      && (run.folder === named)
      && (await pathExists(join(
        named,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const parent = join(
    target,
    'check-homes',
  );
  const dead = await aPidThatHasEnded();
  const old = join(
    parent,
    `probe-${String(dead,)}`,
  );
  await makeControlFolder({
    path: old,
    old: true,
  },);
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'an old folder of a dead process goes at the start of a check',
    holds: (run.status === 0)
      && !(await pathExists(old,))
      && ((await namesIn(parent,)).length === 0),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const parent = join(
    target,
    'check-homes',
  );
  const old = join(
    parent,
    `probe-${String(process.pid,)}`,
  );
  await makeControlFolder({
    path: old,
    old: true,
  },);
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'an old folder of a living process stays',
    holds: (run.status === 0)
      && (await pathExists(join(
        old,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const parent = join(
    target,
    'check-homes',
  );
  const dead = await aPidThatHasEnded();
  const young = join(
    parent,
    `probe-${String(dead,)}`,
  );
  await makeControlFolder({
    path: young,
    old: false,
  },);
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'a young folder of a dead process stays',
    holds: (run.status === 0)
      && (await pathExists(join(
        young,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const parent = join(
    target,
    'check-homes',
  );
  const another = join(
    parent,
    'not-a-check-folder',
  );
  await makeControlFolder({
    path: another,
    old: true,
  },);
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'a folder with another name stays',
    holds: (run.status === 0)
      && (await pathExists(join(
        another,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const parent = join(
    target,
    'check-homes',
  );
  const outside = join(
    target,
    'outside-folder',
  );
  await makeControlFolder({
    path: outside,
    old: true,
  },);
  const dead = await aPidThatHasEnded();
  const link = join(
    parent,
    `probe-${String(dead,)}`,
  );
  await mkdir(
    parent,
    { recursive: true, },
  );
  await symlink(
    outside,
    link,
  );
  const when = new Date(Date.now() - STALE_AGE_MILLISECONDS,);
  await lutimes(
    link,
    when,
    when,
  );
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'a link stays and its target is not removed through it',
    holds: (run.status === 0)
      && (await pathExists(link,))
      && (await pathExists(join(
        outside,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const run = await runProbe({
    target,
    sealed: true,
    exitStatus: 0,
  },);
  hold({
    claim: 'a green run removes a tree that holds a folder without write permission',
    holds: (run.status === 0)
      && (run.stderr === '')
      && (run.folder !== '')
      && !(await pathExists(run.folder,)),
    subject: SUBJECT,
  },);
}

{
  const target = await makeTemporaryTarget();
  const run = await runProbe({
    target,
    sealParent: true,
    exitStatus: 0,
  },);
  const parent = join(
    target,
    'check-homes',
  );
  const failureLines = run.stderr.split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  hold({
    claim: 'a removal that fails prints one line and leaves a green run green',
    holds: (run.status === 0)
      && (failureLines.length === 1)
      && failureLines[0]?.startsWith('could not remove ',)
      && (await pathExists(run.folder,)),
    subject: SUBJECT,
  },);
  await chmod(
    parent,
    WRITABLE_FOLDER_MODE,
  );
}

//endregion The controls

console.log(`the check-folder fixture holds ${String(claimsHeld.length,)} claims`,);
