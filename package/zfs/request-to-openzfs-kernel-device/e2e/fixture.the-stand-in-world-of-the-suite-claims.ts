// The stand-in `mvm` worlds the add-suite claims run in, and the child commands that use them.
//
// What:  makes a folder holding the stand-in on a private path, an empty machine store and call log, and the control
//        files a scenario sets; runs a recipe command as a child there and reads the stand-in's calls.
// Why apart: two check files build the same world, and one file's own checks must sit under the line limit.

import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Constants

/**
 The stand-in `mvm` every world reaches through its private path.
 */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

/**
 The recipe entry point child commands run.
 */
const RUN_FIXTURE = join(
  import.meta.dirname,
  'run-fixture.ts',
);

/**
 Milliseconds a child command may take before the check ends it.
 The held-archive stand-in suite path measured 13.7 s here on 2027-01-01, and the old 30 s bound cut a busy run of it;
 180 s is about thirteen times that measurement and stays below the Pants step's 900 s timeout.
 */
const CHILD_BOUND_MS = 180_000;

//endregion Constants

//region Environment

/**
 Copies the string-valued variables of this process's environment into a plain record.

 @returns the record to start a child with

 @example
 ```ts
 const env = environmentRecord();
 ```
 */
export function environmentRecord(): Record<string, string> {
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
 A stand-in world: its state folder and the environment a child command runs with.
 */
export type StandInWorld = {
  readonly state: string;
  readonly env: Record<string, string>;
};

/**
 Make a stand-in world with the given control files and an empty machine store and call log.

 @param world - folder to make the world in

 @param controls - control file name to text

 @returns the state folder and the environment a child command runs with

 @example
 ```ts
 await makeWorld({ world, controls: { 'create-exit': '1' } });
 ```
 */
export async function makeWorld({
  world,
  controls,
}: {
  readonly world: string;
  readonly controls: Readonly<Record<string, string>>;
},): Promise<StandInWorld> {
  /**
   The stand-in's state folder, after clearing whatever an earlier run of this world left on a kept disk.
   */
  const state = join(
    world,
    'state',
  );
  await rm(
    world,
    {
      recursive: true,
      force: true,
    },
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
      .map(async function writeOne(entry: readonly [
        string,
        string,
      ],): Promise<void> {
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
  delete env.ZFS_MODULE_CACHE_DIR;
  return {
    state,
    env,
  };
}

//endregion Environment

//region Running a recipe child

/**
 Start a recipe command as a child and hand back its process, standard error and close promise.

 @param env - environment for the child

 @param args - words after the recipe file

 @returns the running child, its standard error promise and its close promise

 @example
 ```ts
 const running = startRecipeChild({ env, args: ['zfs-add-suite'], });
 ```
 */
export function startRecipeChild({
  env,
  args,
}: {
  readonly env: Record<string, string>;
  readonly args: readonly string[];
},): {
  readonly child: ChildProcess;
  readonly said: Promise<string>;
  readonly closed: Promise<readonly unknown[]>;
} {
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
  const said = (async function readError(): Promise<string> {
    /**
     Chunks of standard error read so far.
     */
    const chunks: Buffer[] = [];
    for await (const chunk of child.stderr)
      chunks.push((Buffer.isBuffer(chunk,)) ? chunk : Buffer.from(String(chunk,),),);
    return Buffer.concat(chunks,)
      .toString('utf8',);
  })();
  return {
    child,
    said,
    closed: once(
      child,
      'close',
    ),
  };
}

/**
 Run one stand-in mvm command and answer what it wrote on standard error and its status word.

 @param env - environment naming the stand-in world

 @param args - words after mvm

 @returns its standard error and its status as text

 @example
 ```ts
 await runStandInMvm({ env, args: ['--backend', 'gcloud', 'list'] });
 ```
 */
export async function runStandInMvm({
  env,
  args,
}: {
  readonly env: Record<string, string>;
  readonly args: readonly string[];
},): Promise<{
  readonly said: string;
  readonly status: string;
}> {
  /**
   The stand-in mvm process.
   */
  const child = spawn(
    'mvm',
    args,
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
   Chunks of standard error read so far.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of child.stderr)
    chunks.push((Buffer.isBuffer(chunk,)) ? chunk : Buffer.from(String(chunk,),),);
  /**
   What the close event carried: the status first.
   */
  const closed = await once(
    child,
    'close',
  );
  return {
    said: Buffer.concat(chunks,)
      .toString('utf8',),
    status: (typeof closed[0]) === 'number' ? String(closed[0],) : 'signal',
  };
}

/**
 Run a recipe command as a child and wait for it to end, reading the stand-in's calls.

 @param env - environment for the child

 @param args - words after the recipe file

 @param state - the stand-in's state folder

 @returns the child's error text, its exit status word and every stand-in call

 @example
 ```ts
 await runRecipeChild({ env, args: ['create', '--backend', 'gcloud'], state });
 ```
 */
export async function runRecipeChild({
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
  readonly status: string;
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
  const errorText = (async function readError(): Promise<string> {
    /**
     Chunks of standard error read so far.
     */
    const chunks: Buffer[] = [];
    for await (const chunk of child.stderr)
      chunks.push((Buffer.isBuffer(chunk,)) ? chunk : Buffer.from(String(chunk,),),);
    return Buffer.concat(chunks,)
      .toString('utf8',);
  })();
  /**
   The timer that ends the child at its bound, cleared when the child ends first.
   */
  let boundTimer: ReturnType<typeof setTimeout> | undefined;
  /**
   What the child's close event carried: exit status first.
   */
  const closed = await Promise.race([
    once(
      child,
      'close',
    ),
    // oxlint-disable-next-line promise/avoid-new -- bridges a timer without a promise API
    new Promise<readonly unknown[]>(function giveUp(resolve) {
      boundTimer = setTimeout(
        function late() {
          child.kill('SIGKILL',);
          resolve(['timed out',],);
        },
        CHILD_BOUND_MS,
      );
    },),
  ],);
  clearTimeout(boundTimer,);
  return {
    said: await errorText,
    status: String(closed[0] ?? 'signal',),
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

//endregion Running a recipe child
