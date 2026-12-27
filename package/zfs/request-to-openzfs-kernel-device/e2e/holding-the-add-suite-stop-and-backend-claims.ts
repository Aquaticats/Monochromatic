// Holding the claims that a suite makes no guest before its archive machine stands, asks Google Cloud for the
// delegated account share under `auto`, and names the suite's process in every create.
//
// What:  runs the suite's own commands against the stand-in `mvm`, reads its calls and its machines, checks the
//        backend the account share is given, and runs the stop-signal claims.
// Why a stand-in: a real rented machine bills and takes minutes; no claim about real `mvm` rests on this file.

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  backendForShareOf,
} from './the-add-suite-guest-share-helpers.ts';
import {
  GUEST_BACKENDS,
} from './guest-backend.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';
import {
  runAOneGuestShareWithStandIn,
} from './running-a-guest-share-against-the-mvm-stand-in.ts';
import {
  holdTheAddSuiteStopSignalClaims,
} from './holding-the-add-suite-stop-signal-claims.ts';

//region Constants

/**
 The stand-in `mvm` the child commands reach.
 */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

/**
 The recipe entry point the child commands run.
 */
const RUN_FIXTURE = join(
  import.meta.dirname,
  'run-fixture.ts',
);

/**
 Milliseconds a child command may take before the check ends it.
 */
const CHILD_BOUND_MS = 30_000;

/**
 A made-up process number the suite hands its child step in the end-with-process check.
 */
const SUITE_PROCESS_NUMBER = '777777';

//endregion Constants

//region World and child helpers

/**
 Copies the string-valued variables of this process's environment into a plain record.

 @returns the record to start a child with
 */
function environmentRecord(): Record<string, string> {
  /**
   The variables collected so far.
   */
  const record: Record<string, string> = {};
  for (const [name, value,] of Object.entries(process.env,)) {
    if ((typeof value) === 'string')
      record[name] = value;
  }
  return record;
}

/**
 Make a stand-in world with the given control files and an empty machine store and call log.

 @param world - folder to make the world in

 @param controls - control file name to text

 @returns the state folder and the environment a child command runs with
 */
async function makeWorld({
  world,
  controls,
}: {
  readonly world: string;
  readonly controls: Readonly<Record<string, string>>;
},): Promise<{
  readonly state: string;
  readonly env: Record<string, string>;
}> {
  /**
   The stand-in's state folder.
   */
  const state = join(
    world,
    'state',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await mkdir(
    join(
      world,
      'logs',
    ),
    { recursive: true, },
  );
  await symlink(
    STAND_IN,
    join(
      world,
      'mvm',
    ),
  );
  await symlink(
    process.execPath,
    join(
      world,
      'node',
    ),
  );
  await writeFile(
    join(
      state,
      'machines.txt',
    ),
    '',
  );
  await writeFile(
    join(
      state,
      'calls.txt',
    ),
    '',
  );
  await Promise.all(
    Object.entries(controls,)
      .map(async function writeOne(entry: readonly [string, string,],): Promise<void> {
        await writeFile(
          join(
            state,
            entry[0],
          ),
          entry[1],
        );
      },),
  );
  /**
   The environment the child learns the stand-in from.
   */
  const env = environmentRecord();
  env.MVM_STAND_IN_ROOT = state;
  env.PATH = world;
  delete env.MVM_BACKEND;
  return {
    state,
    env,
  };
}

/**
 Run a recipe command as a child and wait for it to end, reading the stand-in's calls.

 @param input - environment, words after the recipe file and the state folder

 @returns the child's error text and every stand-in call
 */
async function runRecipeChild({
  env,
  args,
  state,
}: {
  readonly env: Record<string, string>;
  readonly args: readonly string[];
  readonly state: string;
},): Promise<{
  readonly said: string;
  readonly calls: readonly string[];
}> {
  /**
   The child command.
   */
  const child = spawn(
    process.execPath,
    [
      RUN_FIXTURE,
      ...args,
    ],
    {
      env,
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },
  );
  /**
   The child's standard error read to its end.
   */
  /**
   Every chunk of standard error.
   */
  const errorText = (async function readError(): Promise<string> {
    /**
     Chunks read so far.
     */
    const chunks: Buffer[] = [];
    for await (const chunk of child.stderr)
      chunks.push((Buffer.isBuffer(chunk,)) ? chunk : Buffer.from(String(chunk,),),);
    return Buffer.concat(chunks,)
      .toString('utf8',);
  })();
  await Promise.race([
    once(
      child,
      'close',
    ),
    new Promise<void>(function giveUp(resolve) {
      setTimeout(
        function late() {
          child.kill('SIGKILL',);
          resolve();
        },
        CHILD_BOUND_MS,
      );
    },),
  ],);
  return {
    said: await errorText,
    calls: (await readFile(
      join(
        state,
        'calls.txt',
      ),
      'utf8',
    ))
      .split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line.length > 0;
      },),
  };
}

//endregion World and child helpers

//region Claims

/**
 Hold the suite's stand-in claims and the stop-signal claims.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteStopAndBackendClaims({ folder });
 ```
 */
export async function holdTheAddSuiteStopAndBackendClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The backend an `auto` run gives its delegated account share.
   */
  const autoAccount = backendForShareOf({
    options: {
      backend: GUEST_BACKENDS.auto,
      name: 'suite-account',
    },
  },);
  /**
   The backend an `auto` run gives an ordinary share.
   */
  const autoPart = backendForShareOf({
    options: {
      backend: GUEST_BACKENDS.auto,
      name: 'suite-part-1',
    },
  },);
  /**
   The backend a named Beam run gives its delegated account share.
   */
  const beamAccount = backendForShareOf({
    options: {
      backend: GUEST_BACKENDS.beam,
      name: 'suite-account',
    },
  },);
  hold({
    claim: 'under auto the delegated account share is made at Google Cloud and every other share keeps auto; a named backend stays as it is',
    holds: (autoAccount.kind === 'gcloud')
      && (autoPart.kind === 'auto')
      && (beamAccount.kind === 'beam'),
  },);
  /**
   The stand-in share of an `auto` run that names itself as the delegated account share.
   */
  const accountShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'suite-auto-account',
    ending: 'prepare-fails',
    backendKind: 'auto',
  },);
  hold({
    claim: 'the delegated account share under auto asks Google Cloud through mvm, never auto or Beam',
    holds: accountShare.calls.some(function asksGoogle(call: string,): boolean {
      return call.startsWith('--backend gcloud create ',);
    },),
  },);
  /**
   The world of the archive-first run.
   */
  const archiveWorld = join(
    folder,
    'archive-first',
  );
  await mkdir(
    archiveWorld,
    { recursive: true, },
  );
  /**
   The stand-in world that refuses any guest asked for before the archive machine stands.
   */
  const archiveSetup = await makeWorld({
    world: archiveWorld,
    controls: {
      'archive-name': 'archive-suite-archive',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'require-archive-listed': 'yes',
      'run-commit-sleep-ms': '400',
    },
  },);
  /**
   What the suite command said and asked from the stand-in.
   */
  const suiteRun = await runRecipeChild({
    env: archiveSetup.env,
    state: archiveSetup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'archive-suite',
      '--log-dir',
      join(
        archiveWorld,
        'logs',
      ),
      '--suite-guests',
      '1',
    ],
  },);
  /**
   Position of the archive run-commit call in the stand-in's log, or -1 when none.
   */
  const runCommitAt = suiteRun.calls.findIndex(function isRunCommit(call: string,): boolean {
    return call.includes(' run-commit ');
  },);
  /**
   Position of the first guest create call, or -1 when none.
   */
  const firstCreateAt = suiteRun.calls.findIndex(function isCreate(call: string,): boolean {
    return call.includes(' create ') && (!call.includes(' run-commit '));
  },);
  hold({
    claim: 'the suite asks for the archive first and asks for no guest before the archive machine is listed',
    holds: (runCommitAt !== (-1))
      && (firstCreateAt > runCommitAt)
      && (!suiteRun.said.includes('asked for before the archive machine',)),
  },);
  /**
   The world of the child create step.
   */
  const childWorld = join(
    folder,
    'child-create',
  );
  await mkdir(
    childWorld,
    { recursive: true, },
  );
  /**
   The stand-in world the child create step asks.
   */
  const childSetup = await makeWorld({
    world: childWorld,
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
    },
  },);
  childSetup.env.ZFS_SUITE_OWNER_PID = SUITE_PROCESS_NUMBER;
  /**
   The create step run as a child program of the suite.
   */
  const childRun = await runRecipeChild({
    env: childSetup.env,
    state: childSetup.state,
    args: [
      'create',
      '--backend',
      'gcloud',
      '--name',
      'child-pid-guest',
      '--log-dir',
      join(
        childWorld,
        'logs',
      ),
    ],
  },);
  hold({
    claim: 'a create run as a child step carries the suite\'s process number in --end-with-process',
    holds: childRun.calls.some(function namesSuite(call: string,): boolean {
      return call.includes(`--end-with-process ${SUITE_PROCESS_NUMBER} `,);
    },),
  },);
  await holdTheAddSuiteStopSignalClaims({ folder, },);
}

//endregion Claims
